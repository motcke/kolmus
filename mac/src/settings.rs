//! The settings window, of the Mac's own controls. Every change is saved as it is made. What the user still has to allow
//! is at its top, with a button to the right place.

use crate::app::{every, launch, way, with};
use crate::mic::{self, Access};
use crate::{chord, keys, rows, startup};
use kolmus_core::curl;
use kolmus_core::download::{Shelf, View};
use kolmus_core::mic::{Check, Choices, choices};
use kolmus_core::ui::{self, fill, t};
use kolmus_core::{lang, prefs};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::*;
use objc2_foundation::*;
use std::cell::{Cell, RefCell};

const WIDE: f64 = 720.0;
const BAND: f64 = 84.0;
const STEP: f64 = 92.0;

// controls: a language's are LANGUAGE + its place. It is dragged by rows.rs
const LANGUAGE: isize = 100;
const SHORTCUT: isize = 201;
const STARTUP: isize = 202;
const FILLERS: isize = 203;
const COMMANDS: isize = 204;
const HISTORY: isize = 205;
const UPDATES: isize = 208;
const LICENSES: isize = 209;
const MICROPHONE: isize = 206;
const CHECK: isize = 207;
const ALLOW_KEYS: isize = 210;
const ALLOW_MIC: isize = 211;
const INTERFACE: isize = 212;
const MORE: isize = 213;
const MORE_DO: isize = 214;

/// Where things are below the steps, which depends on how many languages there are.
struct Places {
    /// The height of a language.
    row: f64,
    /// The top and the height of what the choice means.
    means: [f64; 2],
    more: f64,
    microphone: f64,
    high: f64,
}

fn places() -> Places {
    let n = with(|a| a.prefs.order.len());
    let row = if n > 6 { 28.0 } else { 32.0 };
    let means = [44.0 + n as f64 * row, if n > lang::ALL.len() { 52.0 } else { 72.0 }];
    let more = means[0] + means[1] + 6.0;
    let microphone = more + 88.0;
    Places { row, means, more, microphone, high: microphone + 158.0 }
}

thread_local! {
    /// The language that was moved has the keyboard, when the window is filled anew.
    static MOVED: Cell<Option<usize>> = const { Cell::new(None) };
    static WINDOW: RefCell<Option<(Retained<NSWindow>, Retained<Controls>)>> = const { RefCell::new(None) };
    /// What was missing when the window was last built.
    static MISSING: Cell<[bool; 3]> = const { Cell::new([false; 3]) };
    /// What the list of microphones says.
    static MICROPHONES: RefCell<Choices> = RefCell::default();
    static TICKING: Cell<bool> = const { Cell::new(false) };
    static CHECKING: RefCell<Option<Check>> = const { RefCell::new(None) };
    static LEVEL: Cell<f64> = const { Cell::new(0.0) };
    /// Shows how loud it is, and what there is to tell.
    static HEARD: RefCell<Option<(Retained<Meter>, Retained<NSTextField>)>> = const { RefCell::new(None) };
    static SHELF: RefCell<Shelf> = RefCell::new(Shelf::new(curl::fetch));
    /// What it says, and its button.
    static MORE_SAYS: RefCell<Option<(Retained<NSTextField>, Retained<NSButton>)>> = const { RefCell::new(None) };
}

define_class!(
    /// Counts from the top, and paints the yellow band there.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "KolmusSheet"]
    struct Sheet;

    impl Sheet {
        #[unsafe(method(isFlipped))]
        fn flipped(&self) -> bool {
            true
        }
        #[unsafe(method(drawRect:))]
        fn draw(&self, _: NSRect) {
            NSColor::colorWithSRGBRed_green_blue_alpha(1.0, 207.0 / 255.0, 0.2, 1.0).setFill();
            NSRectFill(rect([0.0, 0.0, WIDE, BAND]));
        }
    }
);

define_class!(
    /// How loud the microphone is, from where the lines start.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "KolmusMeter"]
    struct Meter;

    impl Meter {
        #[unsafe(method(drawRect:))]
        fn draw(&self, _: NSRect) {
            let NSSize { width: w, height: h } = self.bounds().size;
            let loud = w * LEVEL.get().sqrt();
            for (color, x, w) in [(NSColor::separatorColor(), 0.0, w), (NSColor::colorWithSRGBRed_green_blue_alpha(1.0, 207.0 / 255.0, 0.2, 1.0), if ui::rtl() { w - loud } else { 0.0 }, loud)] {
                color.setFill();
                NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(rect([x, 0.0, w, h]), h / 2.0, h / 2.0).fill();
            }
        }
    }
);

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "KolmusControls"]
    pub struct Controls;

    impl Controls {
        #[unsafe(method(changed:))]
        fn changed(&self, sender: &NSControl) {
            changed(sender);
        }
    }

    unsafe impl NSObjectProtocol for Controls {}
    unsafe impl NSTextDelegate for Controls {
        #[unsafe(method(textDidChange:))]
        fn text(&self, n: &NSNotification) {
            if let Some(t) = n.object().and_then(|o| o.downcast::<NSText>().ok()) {
                let words = t.string().to_string();
                with(|a| {
                    a.prefs.dictionary = words;
                    a.prefs.save_dictionary();
                });
            }
        }
    }
    unsafe impl NSTextViewDelegate for Controls {}
);

fn rect([x, y, w, h]: [f64; 4]) -> NSRect {
    NSRect::new(NSPoint::new(x, y), NSSize::new(w, h))
}

/// Not in Applications, keys not allowed, microphone not allowed. The first comes alone: until then the others are lost.
fn missing() -> [bool; 3] {
    if startup::misplaced() { [true, false, false] } else { [false, !keys::allowed(), mic::access() != Access::Yes] }
}

pub fn ready() -> bool {
    missing() == [false; 3]
}

pub fn is_open() -> bool {
    WINDOW.with_borrow(|w| w.as_ref().is_some_and(|w| w.0.isVisible()))
}

pub fn open(mtm: MainThreadMarker) {
    let window = WINDOW.with_borrow_mut(|w| {
        w.get_or_insert_with(|| {
            let style = NSWindowStyleMask::Titled | NSWindowStyleMask::Closable | NSWindowStyleMask::Miniaturizable;
            let frame = rect([0.0, 0.0, WIDE, BAND + places().high]);
            let window = unsafe { NSWindow::initWithContentRect_styleMask_backing_defer(NSWindow::alloc(mtm), frame, style, NSBackingStoreType::Buffered, false) };
            unsafe { window.setReleasedWhenClosed(false) };
            (window, unsafe { msg_send![Controls::alloc(mtm), init] })
        })
        .0
        .clone()
    });
    let was = window.isVisible();
    refresh();
    if !was {
        window.center();
    }
    NSApplication::sharedApplication(mtm).activate();
    window.makeKeyAndOrderFront(None);
    window.orderFrontRegardless();
}

/// Called once a second while the window is open: what the user allows elsewhere shows here.
pub fn tick() {
    if !is_open() {
        stop_check();
        return;
    }
    // a microphone may have been connected since
    let now = choices(mic::SYSTEM, with(|a| a.prefs.microphone.clone()).as_ref());
    if missing() != MISSING.get() || MICROPHONES.with_borrow(|m| (&m.names, &m.list) != (&now.names, &now.list)) {
        refresh();
    }
}

/// Listens to the chosen microphone for a few seconds, and shows how loud it is.
fn check() {
    let chosen = with(|a| a.prefs.microphone.clone());
    CHECKING.set(None); // first closes the last one
    if CHECKING.replace(Some(Check::start(mic::SYSTEM, chosen))).is_none() && !TICKING.replace(true) {
        every(0.05, || {
            let on = tell();
            TICKING.set(on);
            on
        });
    }
}

/// A dictation needs the microphone.
pub fn stop_check() {
    CHECKING.set(None);
}

/// Shows what is heard. False when there will be no more.
fn tell() -> bool {
    let (level, note, over) = CHECKING.with_borrow_mut(|c| {
        c.as_mut().map_or((0.0, String::new(), true), |c| {
            c.tick();
            (c.level, c.note.clone(), c.over)
        })
    });
    if over {
        CHECKING.set(None);
    }
    LEVEL.set(level as f64);
    HEARD.with_borrow(|h| {
        if let Some((meter, text)) = h {
            text.setStringValue(&NSString::from_str(&note));
            meter.setNeedsDisplay(true);
        }
    });
    !over
}

/// The languages that can be added.
fn more() -> View {
    SHELF.with_borrow(|s| with(|a| s.view(&a.prefs)))
}

fn tell_more() {
    let View { says, button, .. } = more();
    MORE_SAYS.with_borrow(|m| {
        if let Some((text, b)) = m {
            text.setStringValue(&NSString::from_str(&says));
            b.setHidden(button.is_none());
            if let Some(s) = button {
                b.setTitle(&NSString::from_str(s));
            }
        }
    });
}

/// Adds, takes off, downloads or stops, as the button says. A download goes on when the window is closed.
fn press_more() {
    let was = SHELF.with_borrow(Shelf::busy);
    if SHELF.with_borrow_mut(|s| with(|a| s.press(&mut a.prefs))) {
        languages_changed();
    }
    if !was && SHELF.with_borrow(Shelf::busy) {
        every(0.25, downloading);
    }
    tell_more();
}

/// False when it is over.
fn downloading() -> bool {
    if let Some(name) = SHELF.with_borrow_mut(|s| with(|a| s.tick(&mut a.prefs))) {
        languages_changed();
        if !is_open() {
            with(|a| a.note(&fill("more.done", &[("language", name)])));
        }
    }
    tell_more();
    SHELF.with_borrow(Shelf::busy)
}

fn languages_changed() {
    with(|a| a.settings_changed());
    // after the click is over: the button that was clicked is replaced
    dispatch2::DispatchQueue::main().exec_async(refresh);
}

/// A language was dragged to another place. The window does not show it yet.
pub fn moved(from: usize, to: usize) {
    with(|a| {
        let l = a.prefs.order[from];
        a.prefs.move_language(l, to as isize - from as isize);
        a.settings_changed();
    });
    MOVED.set(Some(to));
}

/// Builds the controls anew, with what is so now.
pub fn refresh() {
    let Some((window, controls)) = WINDOW.with_borrow(|w| w.clone()) else { return };
    let mtm = window.mtm();
    window.setTitle(&NSString::from_str(t("app")));
    let lack = missing();
    MISSING.set(lack);
    let steps = lack.iter().filter(|m| **m).count() as f64;
    let high = BAND + steps * STEP + places().high;
    let sheet: Retained<Sheet> = unsafe { msg_send![Sheet::alloc(mtm), initWithFrame: rect([0.0, 0.0, WIDE, high])] };
    build(&sheet, &controls, lack, mtm);
    // grows down: the title stays in its place
    let old = window.frame();
    let new = window.frameRectForContentRect(rect([0.0, 0.0, WIDE, high])).size;
    window.setFrame_display(NSRect::new(NSPoint::new(old.origin.x, old.origin.y + old.size.height - new.height), new), true);
    window.setContentView(Some(&sheet));
    if let Some(at) = MOVED.take() {
        rows::focus(&sheet, at);
    }
}

fn build(sheet: &NSView, controls: &Controls, lack: [bool; 3], mtm: MainThreadMarker) {
    let (order, on, checks, shortcut, interface, dictionary) = with(|a| {
        let p = &a.prefs;
        let checks = [(t("mac.startup"), STARTUP, startup::is_on()), (t("settings.fillers"), FILLERS, p.fillers), (t("settings.commands"), COMMANDS, p.commands), (t("settings.history"), HISTORY, p.history), (t("settings.updates"), UPDATES, p.updates == Some(true))];
        (p.order.clone(), p.on.clone(), checks, p.shortcut, p.interface.clone(), p.dictionary.clone())
    });
    let target: &AnyObject = controls;
    let ink = NSColor::labelColor();
    let gray = NSColor::secondaryLabelColor();
    let black = NSColor::colorWithSRGBRed_green_blue_alpha(29.0 / 255.0, 26.0 / 255.0, 19.0 / 255.0, 1.0);
    let (plain, bold, big) = unsafe { (NSFont::systemFontOfSize(13.0), NSFont::systemFontOfSize_weight(13.0, NSFontWeightSemibold), NSFont::systemFontOfSize_weight(26.0, NSFontWeightBold)) };
    let (side, writing, image) = if ui::rtl() {
        (NSTextAlignment::Right, NSWritingDirection::RightToLeft, NSCellImagePosition::ImageRight)
    } else {
        (NSTextAlignment::Left, NSWritingDirection::LeftToRight, NSCellImagePosition::ImageLeft)
    };
    // x is counted from the edge where the lines start
    let place = |v: &NSView, [x, y, w, h]: [f64; 4]| {
        v.setFrame(rect([if ui::rtl() { WIDE - x - w } else { x }, y, w, h]));
        sheet.addSubview(v);
    };
    let text = |s: &str, font: &NSFont, color: &NSColor, at: [f64; 4]| {
        let t = NSTextField::wrappingLabelWithString(&NSString::from_str(s), mtm);
        t.setFont(Some(font));
        t.setTextColor(Some(color));
        t.setAlignment(side);
        t.setBaseWritingDirection(writing);
        t.setSelectable(false);
        place(&t, at);
        t
    };
    let button = |s: &str, tag: isize, at: [f64; 4]| {
        let b = unsafe { NSButton::buttonWithTitle_target_action(&NSString::from_str(s), Some(target), Some(sel!(changed:)), mtm) };
        b.setTag(tag);
        place(&b, at);
        b
    };
    let check = |s: &str, tag: isize, on: bool, at: [f64; 4]| {
        let b = unsafe { NSButton::checkboxWithTitle_target_action(&NSString::from_str(s), Some(target), Some(sel!(changed:)), mtm) };
        b.setUserInterfaceLayoutDirection(way());
        b.setImagePosition(image);
        b.setAlignment(side);
        b.setTag(tag);
        b.setState(if on { NSControlStateValueOn } else { NSControlStateValueOff });
        place(&b, at);
        b
    };

    let name = chord::CHOICES[shortcut].1;
    text(t("app"), &big, &black, [24.0, 24.0, 120.0, 36.0]);
    let how = fill("settings.how", &[("keys", name)]);
    text(&how, &plain, &black, [150.0, 25.0, WIDE - 174.0, 40.0]);

    let mut top = BAND;
    let mut step = |title: &str, more: &str, action: Option<(&str, isize)>| {
        text(title, &bold, &ink, [24.0, top + 14.0, WIDE - 48.0, 18.0]);
        text(more, &plain, &gray, [24.0, top + 34.0, WIDE - 210.0, 52.0]);
        if let Some((s, tag)) = action {
            button(s, tag, [WIDE - 170.0, top + 36.0, 150.0, 30.0]);
        }
        top += STEP;
    };
    if lack[0] {
        step(t("mac.move"), t("mac.move.how"), None);
    }
    if lack[1] {
        step(t("mac.keys"), t("mac.keys.how"), Some((t("mac.keys.button"), ALLOW_KEYS)));
    }
    if lack[2] {
        step(t("mac.microphone"), t("mac.microphone.how"), Some((t("mac.microphone.button"), ALLOW_MIC)));
    }

    let choose = |names: &[String], at: usize, tag: isize, place_at: [f64; 4]| {
        let list = NSPopUpButton::initWithFrame_pullsDown(NSPopUpButton::alloc(mtm), rect([0.0, 0.0, 100.0, 26.0]), false);
        for n in names {
            // through the menu: addItemWithTitle would drop another of the same name
            let item = NSMenuItem::new(mtm);
            item.setTitle(&NSString::from_str(n));
            if let Some(m) = list.menu() {
                m.addItem(&item);
            }
        }
        list.selectItemAtIndex(at as isize);
        list.setTag(tag);
        list.setUserInterfaceLayoutDirection(way());
        unsafe {
            list.setTarget(Some(target));
            list.setAction(Some(sel!(changed:)));
        }
        place(&list, place_at);
    };

    let (right, left, half) = (24.0, 384.0, 312.0);
    let Places { row, means, more: at_more, microphone, high } = places();
    let mut y = top + 14.0;
    text(t("settings.languages"), &bold, &ink, [right, y, half, 18.0]);
    y += 26.0;
    for (i, l) in order.iter().enumerate() {
        // wider than the lines around it, for the color that it has while it is dragged
        let (wide, high) = (half + 16.0, row - 2.0);
        let line = rows::row(i, rect([0.0; 4]), mtm);
        place(&line, [right - 8.0, y + 11.0 - high / 2.0, wide, high]);
        let inside = |v: &NSView, x: f64, w: f64, h: f64| {
            v.setFrame(rect([if ui::rtl() { wide - x - w } else { x }, (high - h) / 2.0, w, h]));
            line.addSubview(v);
        };
        inside(&check(lang::name(l), LANGUAGE + i as isize, on.contains(l), [0.0; 4]), 8.0, half - 40.0, 22.0);
        inside(&rows::handle(i, &fill("settings.drag", &[("language", lang::name(l))]), rect([0.0; 4]), mtm), wide - 44.0, 40.0, high);
        y += row;
    }
    text(&with(|a| a.prefs.means(t("mac.choices"), t("mac.choices.many"))), &plain, &gray, [right, top + means[0], half, means[1]]);
    let View { names, at, .. } = more();
    let y = top + at_more;
    choose(&names, at, MORE, [right, y, half - 96.0, 26.0]);
    let b = button("", MORE_DO, [right + half - 90.0, y - 1.0, 90.0, 28.0]);
    MORE_SAYS.set(Some((text("", &plain, &gray, [right, y + 30.0, half, 50.0]), b)));
    tell_more();
    let y = top + microphone;
    text(t("settings.microphone"), &bold, &ink, [right, y, half, 18.0]);
    let mics = choices(mic::SYSTEM, with(|a| a.prefs.microphone.clone()).as_ref());
    choose(&mics.names, mics.at, MICROPHONE, [right, y + 22.0, half, 26.0]);
    button(t("settings.try"), CHECK, [right, y + 52.0, 84.0, 28.0]);
    let meter: Retained<Meter> = unsafe { msg_send![Meter::alloc(mtm), initWithFrame: rect([0.0; 4])] };
    place(&meter, [right + 96.0, y + 62.0, half - 100.0, 8.0]);
    let heard = text(&mics.note, &plain, &gray, [right, y + 84.0, half, 34.0]);
    HEARD.set(Some((meter, heard)));
    MICROPHONES.set(mics);

    let mut y = top + 14.0;
    text(t("settings.shortcut"), &bold, &ink, [left, y, 166.0, 18.0]);
    choose(&chord::CHOICES.map(|c| c.1.to_string()), shortcut, SHORTCUT, [left, y + 24.0, 166.0, 26.0]);
    text(t("settings.interface"), &bold, &ink, [left + half - 138.0, y, 138.0, 18.0]);
    let names: Vec<String> = [t("settings.system")].into_iter().chain(ui::languages().map(|l| l.1)).map(String::from).collect();
    let at = ui::languages().position(|l| l.0 == interface).map_or(0, |i| i + 1);
    choose(&names, at, INTERFACE, [left + half - 138.0, y + 24.0, 138.0, 26.0]);
    y += 62.0;
    for (s, tag, on) in checks {
        check(s, tag, on, [left, y, half, 22.0]);
        y += 26.0;
    }
    y += 10.0;
    text(t("settings.dictionary"), &bold, &ink, [left, y, half, 18.0]);
    let scroll = NSTextView::scrollableTextView(mtm);
    if let Some(t) = scroll.documentView().and_then(|v| v.downcast::<NSTextView>().ok()) {
        t.setRichText(false);
        t.setFont(Some(&plain));
        t.setString(&NSString::from_str(&dictionary));
        t.setBaseWritingDirection(writing);
        t.setAlignment(side);
        t.setAutomaticQuoteSubstitutionEnabled(false);
        t.setAutomaticSpellingCorrectionEnabled(false);
        t.setDelegate(Some(ProtocolObject::from_ref(controls)));
    }
    scroll.setBorderType(NSBorderType::BezelBorder);
    place(&scroll, [left, y + 24.0, half, top + high - 158.0 - y]);
    text(t("settings.dictionary.note"), &plain, &gray, [left, top + high - 128.0, half, 70.0]);
    let about = fill("settings.about", &[("version", env!("CARGO_PKG_VERSION"))]);
    let foot = top + high - 34.0;
    text(&about, &plain, &gray, [right, foot + 4.0, WIDE - 160.0, 18.0]);
    button(t("settings.licenses"), LICENSES, [WIDE - 120.0, foot - 2.0, 100.0, 28.0]);
}

fn changed(sender: &NSControl) {
    let tag = sender.tag();
    let on = sender.downcast_ref::<NSButton>().is_some_and(|b| b.state() == NSControlStateValueOn);
    match tag {
        LANGUAGE..=199 => with(|a| {
            let l = a.prefs.order[(tag - LANGUAGE) as usize];
            if a.prefs.on.contains(&l) { a.prefs.on.retain(|x| *x != l) } else { a.prefs.on.push(l) }
            a.settings_changed();
        }),
        SHORTCUT => with(|a| {
            let i = sender.downcast_ref::<NSPopUpButton>().map_or(0, |p| p.indexOfSelectedItem()).max(0) as usize;
            a.prefs.shortcut = i.min(chord::CHOICES.len() - 1);
            a.settings_changed();
        }),
        INTERFACE => with(|a| {
            let i = sender.downcast_ref::<NSPopUpButton>().map_or(0, |p| p.indexOfSelectedItem()).max(0) as usize;
            a.prefs.interface = i.checked_sub(1).and_then(|i| ui::languages().nth(i)).map_or(String::new(), |l| l.0.into());
            a.settings_changed();
        }),
        MICROPHONE => {
            let i = sender.downcast_ref::<NSPopUpButton>().map_or(0, |p| p.indexOfSelectedItem()).max(0) as usize;
            let chosen = MICROPHONES.with_borrow(|m| i.checked_sub(1).and_then(|i| m.list.get(i).cloned()));
            with(|a| {
                a.prefs.microphone = chosen;
                a.prefs.save();
            });
            check();
        }
        CHECK => check(),
        MORE => {
            let i = sender.downcast_ref::<NSPopUpButton>().map_or(0, |p| p.indexOfSelectedItem()).max(0) as usize;
            SHELF.with_borrow_mut(|s| s.choose(i));
            tell_more();
        }
        MORE_DO => press_more(),
        STARTUP => startup::set(on),
        UPDATES => with(|a| {
            a.prefs.updates = Some(on);
            a.prefs.save();
            a.look_for_updates();
        }),
        FILLERS | COMMANDS | HISTORY => with(|a| {
            match tag {
                FILLERS => a.prefs.fillers = on,
                COMMANDS => a.prefs.commands = on,
                _ => {
                    a.prefs.history = on;
                    a.prefs.save_recent();
                }
            }
            a.settings_changed();
        }),
        LICENSES => {
            let f = prefs::folder().join("licenses.txt");
            if std::fs::write(&f, include_str!("../../THIRD-PARTY.txt")).is_ok() {
                launch(&f.display().to_string());
            }
        }
        ALLOW_KEYS => {
            keys::ask();
            launch("x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility");
        }
        ALLOW_MIC if mic::access() == Access::Unasked => mic::request(),
        ALLOW_MIC => launch("x-apple.systempreferences:com.apple.preference.security?Privacy_Microphone"),
        _ => {}
    }
    if matches!(tag, LANGUAGE..=SHORTCUT | INTERFACE) {
        // after the click is over: the control that was clicked is replaced
        dispatch2::DispatchQueue::main().exec_async(refresh);
    }
}
