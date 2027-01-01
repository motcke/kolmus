//! The main thread: the icon at the top of the screen, and what connects the Mac to the dictations in
//! core/src/dictation.rs.

use crate::pill::{self, Pill};
use crate::{chord, field, keys, mic, settings, startup};
use block2::RcBlock;
use dispatch2::DispatchQueue;
use kolmus_core::dictation::{self, Dictations, Field, Say, Show};
use kolmus_core::prefs::{self, Prefs};
use kolmus_core::ui::{self, fill as with_text, t};
use kolmus_core::{lang, update};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool, ProtocolObject};
use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::*;
use objc2_foundation::*;
use std::cell::{Cell, RefCell};
use std::process::Command;
use std::ptr::NonNull;
use std::sync::mpsc::Receiver;

const VERSION: &str = env!("CARGO_PKG_VERSION");
const PAGE: &str = "https://github.com/motcke/kolmus/releases?q=mac&expanded=true";

const OPEN_SETTINGS: isize = 1;
const EXIT: isize = 2;
const DOWNLOAD: isize = 3;
const LANGUAGES: isize = 100;
const RECENT: isize = 200;

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
    /// The strip moves only while there is something in it.
    static TICKING: Cell<bool> = const { Cell::new(false) };
}

/// The state of the main thread. Not to be held over a call that can bring another event in.
pub fn with<R>(f: impl FnOnce(&mut App) -> R) -> R {
    APP.with_borrow_mut(|a| f(a.as_mut().unwrap()))
}

/// What a dictation needs of the Mac.
struct Desktop;

impl dictation::Desktop for Desktop {
    const PASTE: &'static str = "Command+V";
    fn front() -> Option<isize> {
        NSWorkspace::sharedWorkspace().frontmostApplication().map(|a| a.processIdentifier() as isize)
    }
    fn look() -> Receiver<Field> {
        field::look()
    }
    fn type_text(delete: usize, text: &str) {
        keys::type_text(delete, text);
    }
    fn clicked() -> bool {
        keys::clicked()
    }
    fn watch_clicks(on: bool) {
        keys::watch_clicks(on);
    }
    fn typed(yes: bool) {
        keys::TYPED.store(yes, std::sync::atomic::Ordering::Relaxed);
    }
    fn over(id: u32) {
        keys::OVER.end(id);
    }
    fn copy(text: &str) -> bool {
        copy(text)
    }
}

pub struct App {
    pub prefs: Prefs,
    icon: Retained<NSStatusItem>,
    pill: Pill,
    dictations: Dictations<Desktop>,
}

impl App {
    pub fn settings_changed(&mut self) {
        self.prefs.save();
        keys::shortcut(self.prefs.shortcut);
        self.dictations.warm(&self.prefs);
        let system = NSLocale::preferredLanguages().firstObject().map_or(String::new(), |l| l.to_string());
        ui::set(&self.prefs.interface, &system);
        let mtm = MainThreadMarker::new().unwrap();
        if let Some(b) = self.icon.button(mtm) {
            b.setToolTip(Some(&NSString::from_str(t("app"))));
        }
        if let Some(m) = self.icon.menu(mtm) {
            m.setUserInterfaceLayoutDirection(way());
        }
    }

    /// Once a day, if the user wants it.
    pub fn look_for_updates(&mut self) {
        if !update::due(&self.prefs) {
            return;
        }
        std::thread::spawn(|| {
            let answer = Command::new("/usr/bin/curl").args(["-sfL", "--max-time", "30", "-A", "kolmus", update::RELEASES]).output();
            if let Some(v) = answer.ok().and_then(|o| update::newest(&String::from_utf8_lossy(&o.stdout), "mac")) {
                DispatchQueue::main().exec_async(move || with(|a| a.found(v)));
            }
        });
    }

    fn found(&mut self, newest: String) {
        if let Some(v) = update::found(&mut self.prefs, newest, VERSION) {
            self.note(&with_text("mac.update", &[("version", &v)]));
        }
    }

    fn show(&mut self, s: Option<Show>) {
        if s.is_some_and(|s| self.pill.show(s)) && !TICKING.replace(true) {
            every(pill::TICK, || {
                let on = with(|a| a.pill.tick());
                TICKING.set(on);
                on
            });
        }
    }

    /// Unless there is something more urgent to show.
    pub fn note(&mut self, s: &str) {
        if self.dictations.idle() {
            self.show(Some(Show::Note(s.into())));
        }
    }
}

/// The direction of the interface.
pub fn way() -> NSUserInterfaceLayoutDirection {
    if ui::rtl() { NSUserInterfaceLayoutDirection::RightToLeft } else { NSUserInterfaceLayoutDirection::LeftToRight }
}

/// Calls it again and again on the main thread, until it says no.
pub fn every(seconds: f64, f: impl Fn() -> bool + 'static) {
    let block = RcBlock::new(move |t: NonNull<NSTimer>| {
        if !f() {
            // SAFETY: a timer is alive while it fires
            unsafe { t.as_ref() }.invalidate();
        }
    });
    let timer = unsafe { NSTimer::timerWithTimeInterval_repeats_block(seconds, true, &block) };
    unsafe { NSRunLoop::mainRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes) };
}

/// The shortcut said something. Called from the thread that listens to the keys.
pub fn say(s: Say) {
    DispatchQueue::main().exec_async(move || {
        if s == Say::Start {
            settings::stop_check();
        }
        with(|a| {
            let show = a.dictations.key(s, &a.prefs);
            a.show(show);
        });
    });
}

/// There is news of a dictation. Called from other threads.
fn wake() {
    DispatchQueue::main().exec_async(|| {
        with(|a| {
            let show = a.dictations.news(&mut a.prefs);
            a.show(show);
        });
    });
}

/// Opens a file or an address in the program that the Mac has for it.
pub fn launch(what: &str) {
    let _ = Command::new("/usr/bin/open").arg(what).spawn();
}

fn copy(text: &str) -> bool {
    let board = NSPasteboard::generalPasteboard();
    board.clearContents();
    board.setString_forType(&NSString::from_str(text), unsafe { NSPasteboardTypeString })
}

/// Asks once, in so many words, whether it may use the internet.
fn ask_about_updates(mtm: MainThreadMarker) {
    if with(|a| a.prefs.updates.is_some()) {
        return;
    }
    let alert = NSAlert::new(mtm);
    alert.setMessageText(&NSString::from_str(t("update.title")));
    alert.setInformativeText(&NSString::from_str(t("update.ask")));
    alert.addButtonWithTitle(&NSString::from_str(t("update.no")));
    alert.addButtonWithTitle(&NSString::from_str(t("update.yes")));
    NSApplication::sharedApplication(mtm).activate();
    let yes = alert.runModal() == NSAlertSecondButtonReturn;
    with(|a| {
        a.prefs.updates = Some(yes);
        a.prefs.save();
        a.look_for_updates();
    });
    settings::refresh();
}

fn open_settings(mtm: MainThreadMarker) {
    settings::open(mtm);
    // after what brought us here is over: the question waits for an answer
    DispatchQueue::main().exec_async(move || ask_about_updates(MainThreadMarker::new().unwrap()));
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "KolmusDelegate"]
    struct Delegate;

    impl Delegate {
        #[unsafe(method(chosen:))]
        fn chosen(&self, item: &NSMenuItem) {
            chosen(item.tag(), self.mtm());
        }
    }

    unsafe impl NSObjectProtocol for Delegate {}
    unsafe impl NSApplicationDelegate for Delegate {
        /// It was opened again while it runs.
        #[unsafe(method(applicationShouldHandleReopen:hasVisibleWindows:))]
        fn again(&self, _: &NSApplication, _: bool) -> bool {
            open_settings(self.mtm());
            false
        }
    }
    unsafe impl NSMenuDelegate for Delegate {
        #[unsafe(method(menuNeedsUpdate:))]
        fn fill(&self, menu: &NSMenu) {
            fill(menu, self);
        }
    }
);

fn fill(menu: &NSMenu, target: &Delegate) {
    let mtm = target.mtm();
    let (circle, choice, recent, newer) = with(|a| (a.prefs.circle(), a.prefs.choice(), a.prefs.recent.clone(), update::waiting(&a.prefs, VERSION).map(String::from)));
    menu.removeAllItems();
    let add = |m: &NSMenu, tag: isize, text: &str, on: bool| {
        let item = NSMenuItem::new(mtm);
        item.setTitle(&NSString::from_str(text));
        item.setTag(tag);
        item.setState(if on { NSControlStateValueOn } else { NSControlStateValueOff });
        unsafe {
            item.setTarget(Some(target as &AnyObject));
            item.setAction(Some(sel!(chosen:)));
        }
        m.addItem(&item);
    };
    if let Some(v) = newer {
        add(menu, DOWNLOAD, &with_text("menu.download", &[("version", &v)]), false);
        menu.addItem(&NSMenuItem::separatorItem(mtm));
    }
    if circle.len() > 1 {
        for (i, c) in circle.iter().enumerate() {
            add(menu, LANGUAGES + i as isize, &with_text(if i == 0 { "menu.together" } else { "menu.only" }, &[("languages", &lang::names(c))]), *c == choice);
        }
        menu.addItem(&NSMenuItem::separatorItem(mtm));
    }
    if !recent.is_empty() {
        let old = NSMenu::new(mtm);
        old.setUserInterfaceLayoutDirection(way());
        for (i, t) in recent.iter().enumerate() {
            let short: String = t.replace('\n', " ").chars().take(50).collect();
            add(&old, RECENT + i as isize, &if short.chars().count() == 50 { short + "…" } else { short }, false);
        }
        let item = NSMenuItem::new(mtm);
        item.setTitle(&NSString::from_str(t("menu.recent")));
        item.setSubmenu(Some(&old));
        menu.addItem(&item);
    }
    add(menu, OPEN_SETTINGS, t("menu.settings"), false);
    add(menu, EXIT, t("menu.exit"), false);
}

fn chosen(tag: isize, mtm: MainThreadMarker) {
    match tag {
        OPEN_SETTINGS => open_settings(mtm),
        DOWNLOAD => launch(PAGE),
        EXIT => NSApplication::sharedApplication(mtm).terminate(None),
        RECENT.. => {
            let text = with(|a| a.prefs.recent.get((tag - RECENT) as usize).cloned());
            if let Some(t) = text {
                copy(&t);
            }
        }
        LANGUAGES.. => with(|a| {
            if let Some(c) = a.prefs.circle().get((tag - LANGUAGES) as usize) {
                a.prefs.choose(c);
                a.settings_changed();
            }
        }),
        _ => {}
    }
}

/// The same five bars as on the icon, in the color that the menu bar has.
fn bars() -> Retained<NSImage> {
    let draw = RcBlock::new(|_: NSRect| {
        NSColor::blackColor().setFill();
        for (i, tall) in [5.0, 11.0, 6.0, 15.0, 5.0].into_iter().enumerate() {
            let at = NSRect::new(NSPoint::new(1.0 + i as f64 * 3.5, (18.0 - tall) / 2.0), NSSize::new(2.0, tall));
            NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(at, 1.0, 1.0).fill();
        }
        Bool::YES
    });
    let image = NSImage::imageWithSize_flipped_drawingHandler(NSSize::new(18.0, 18.0), false, &draw);
    image.setTemplate(true);
    image
}

pub fn run() {
    std::panic::set_hook(Box::new(|p| {
        let _ = std::fs::create_dir_all(prefs::folder());
        let _ = std::fs::write(prefs::folder().join("error.txt"), format!("{VERSION}\n{p}\n"));
    }));
    let mtm = MainThreadMarker::new().expect("not the main thread");
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    let delegate: Retained<Delegate> = unsafe { msg_send![Delegate::alloc(mtm), init] };
    app.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));

    let status = NSStatusBar::systemStatusBar().statusItemWithLength(NSVariableStatusItemLength);
    if let Some(b) = status.button(mtm) {
        b.setImage(Some(&bars()));
    }
    let menu = NSMenu::new(mtm);
    menu.setAutoenablesItems(false);
    menu.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    status.setMenu(Some(&menu));

    let state = App { prefs: Prefs::load(&chord::NAMES), icon: status, pill: Pill::new(mtm), dictations: Dictations::new(mic::SYSTEM, wake) };
    let first = state.prefs.first;
    APP.set(Some(state));
    with(|a| a.settings_changed());
    keys::listen();
    if startup::is_on() || startup::settled() && with(|a| a.prefs.first_login()) {
        startup::set(true); // the app may have moved
    }
    with(App::look_for_updates);
    every(3600.0, || {
        with(App::look_for_updates);
        true
    });
    every(1.0, || {
        settings::tick();
        true
    });
    let quiet = std::env::args().any(|a| a == startup::QUIET);
    DispatchQueue::main().exec_async(move || {
        let mtm = MainThreadMarker::new().unwrap();
        if first || !settings::ready() {
            open_settings(mtm);
        } else if !quiet {
            with(|a| {
                let name = chord::CHOICES[a.prefs.shortcut].1;
                a.note(&with_text("ready", &[("keys", name)]));
            });
            ask_about_updates(mtm);
        }
    });
    app.run();
}
