//! The small dark strip at the bottom of the screen: that it listens, how loud, and what there is to say. It never takes
//! the focus, and clicks go through it.

use kolmus_core::ui::{rtl, t};
use kolmus_core::{dictation::Show, mic};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{AnyThread, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::*;
use objc2_foundation::*;
use std::cell::RefCell;

type Color = [f64; 3];
const INK: Color = [29.0, 26.0, 19.0];
const SUN: Color = [255.0, 207.0, 51.0];
const RED: Color = [255.0, 90.0, 77.0];
const WHITE: Color = [255.0, 255.0, 255.0];
const BARS: usize = 36;
/// From one line of the wave to the next.
const STEP: f64 = 3.2;
const HIGH: f64 = 30.0;
/// Seconds between ticks.
pub const TICK: f64 = 0.033;

fn color(c: Color, a: f64) -> Retained<NSColor> {
    NSColor::colorWithSRGBRed_green_blue_alpha(c[0] / 255.0, c[1] / 255.0, c[2] / 255.0, a)
}

/// What the strip looks like now.
struct Look {
    show: Show,
    wave: [f64; BARS],
    ticks: u32,
}
thread_local!(static LOOK: RefCell<Look> = const { RefCell::new(Look { show: Show::Nothing, wave: [0.0; BARS], ticks: 0 }) });

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "KolmusStrip"]
    struct Strip;

    impl Strip {
        #[unsafe(method(drawRect:))]
        fn draw(&self, _: NSRect) {
            LOOK.with_borrow(|l| l.draw(self.bounds().size));
        }
    }
);

fn words(text: &str) -> Retained<NSAttributedString> {
    let style = NSMutableParagraphStyle::new();
    style.setBaseWritingDirection(if rtl() { NSWritingDirection::RightToLeft } else { NSWritingDirection::LeftToRight });
    let font = NSFont::systemFontOfSize_weight(13.5, unsafe { NSFontWeightSemibold });
    let white = color(WHITE, 1.0);
    let keys: [&NSString; 3] = unsafe { [NSFontAttributeName, NSForegroundColorAttributeName, NSParagraphStyleAttributeName] };
    let values: [&AnyObject; 3] = [&font, &white, &style];
    let all = NSDictionary::from_slices(&keys, &values);
    unsafe { NSAttributedString::initWithString_attributes(NSAttributedString::alloc(), &NSString::from_str(text), Some(&all)) }
}

/// The end of a long text, from the start of a word.
fn tail(t: &str, most: usize) -> String {
    let t = t.replace('\n', " ");
    let skip = t.chars().count().saturating_sub(most);
    if skip == 0 {
        return t;
    }
    let end: String = t.chars().skip(skip).collect();
    format!("…{}", end.split_once(' ').map_or(end.as_str(), |(_, e)| e))
}

fn bar(x0: f64, y0: f64, x1: f64, y1: f64, r: f64, c: Color, a: f64) {
    color(c, a).setFill();
    NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(NSRect::new(NSPoint::new(x0, y0), NSSize::new(x1 - x0, y1 - y0)), r, r).fill();
}

impl Look {
    fn text(&self) -> String {
        match &self.show {
            Show::Listen { text, .. } if !text.is_empty() => tail(text, 64),
            Show::Listen { free: true, .. } => t("strip.free").into(),
            Show::Listen { tell: true, .. } => t("strip.space").into(),
            Show::Note(t) => t.clone(),
            _ => String::new(),
        }
    }

    fn width(&self) -> f64 {
        let t = self.text();
        let text = if t.is_empty() { 0.0 } else { words(&t).size().width.ceil() + 16.0 };
        text + if matches!(self.show, Show::Listen { .. }) { BARS as f64 * STEP + 48.0 } else if t.is_empty() { 80.0 } else { 24.0 }
    }

    fn draw(&self, size: NSSize) {
        let (w, h) = (size.width, size.height);
        // places are counted from the right, and are turned over when the interface runs from the left
        let bar = |x0, y0, x1, y1, r, c, a| if rtl() { bar(x0, y0, x1, y1, r, c, a) } else { bar(w - x1, y0, w - x0, y1, r, c, a) };
        bar(0.0, 0.0, w, h, h / 2.0, INK, 0.95);
        let mut right = w - 16.0;
        if let Show::Listen { free, .. } = self.show {
            let r = 4.5;
            bar(right - 2.0 * r, h / 2.0 - r, right, h / 2.0 + r, r, if free { SUN } else { RED }, 1.0);
            right -= 2.0 * r + 9.0;
            for v in self.wave.iter().rev() {
                let tall = 1.3 + v * 8.7;
                bar(right - 1.6, h / 2.0 - tall, right, h / 2.0 + tall, 0.8, WHITE, 1.0);
                right -= STEP;
            }
            right -= 6.0;
        }
        if self.show == Show::Busy {
            for i in 0..3 {
                let t = (self.ticks as f64 * 0.25 - i as f64 * 0.8).sin() * 0.5 + 0.5;
                let (x, r) = (w / 2.0 + (1 - i) as f64 * 14.0, 4.0);
                bar(x - r, h / 2.0 - r, x + r, h / 2.0 + r, r, SUN, 0.35 + 0.65 * t);
            }
        }
        let t = self.text();
        if !t.is_empty() {
            let t = words(&t);
            let s = t.size();
            t.drawAtPoint(NSPoint::new(if rtl() { right - s.width } else { w - right }, (h - s.height) / 2.0));
        }
    }
}

pub struct Pill {
    panel: Retained<NSPanel>,
    left: u32, // ticks until a note goes away
}

impl Pill {
    pub fn new(mtm: MainThreadMarker) -> Pill {
        let zero = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(80.0, HIGH));
        let style = NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel;
        let panel = NSPanel::initWithContentRect_styleMask_backing_defer(NSPanel::alloc(mtm), zero, style, NSBackingStoreType::Buffered, false);
        panel.setLevel(NSStatusWindowLevel);
        panel.setOpaque(false);
        panel.setBackgroundColor(Some(&NSColor::clearColor()));
        panel.setIgnoresMouseEvents(true);
        panel.setHidesOnDeactivate(false);
        // over every desktop, and over a program that fills the screen
        panel.setCollectionBehavior(NSWindowCollectionBehavior::CanJoinAllSpaces | NSWindowCollectionBehavior::FullScreenAuxiliary | NSWindowCollectionBehavior::Stationary);
        unsafe { panel.setReleasedWhenClosed(false) };
        let view: Retained<Strip> = unsafe { msg_send![Strip::alloc(mtm), initWithFrame: zero] };
        panel.setContentView(Some(&view));
        Pill { panel, left: 0 }
    }

    /// True while tick() is needed.
    pub fn show(&mut self, s: Show) -> bool {
        if let Show::Note(t) = &s {
            self.left = 60 + t.chars().count() as u32 * 2;
        }
        let nothing = s == Show::Nothing;
        LOOK.with_borrow_mut(|l| {
            if matches!(s, Show::Listen { .. }) && !matches!(l.show, Show::Listen { .. }) {
                l.wave = [0.0; BARS];
            }
            l.show = s;
        });
        if nothing {
            self.panel.orderOut(None);
        } else {
            self.place();
            self.panel.orderFrontRegardless();
        }
        !nothing
    }

    pub fn tick(&mut self) -> bool {
        let over = LOOK.with_borrow_mut(|l| {
            l.ticks = l.ticks.wrapping_add(1);
            match &l.show {
                Show::Nothing => true,
                Show::Note(_) => {
                    self.left = self.left.saturating_sub(1);
                    self.left == 0
                }
                Show::Listen { .. } if l.ticks % 2 == 0 => {
                    l.wave.rotate_left(1);
                    l.wave[BARS - 1] = mic::level() as f64;
                    false
                }
                _ => false,
            }
        });
        if over {
            return self.show(Show::Nothing);
        }
        if let Some(v) = self.panel.contentView() {
            v.setNeedsDisplay(true);
        }
        true
    }

    /// At the bottom of the screen that has the keyboard.
    fn place(&self) {
        let mtm = self.panel.mtm();
        let Some(screen) = NSScreen::mainScreen(mtm) else { return };
        let all = screen.visibleFrame();
        let w = LOOK.with_borrow(|l| l.width()).min(all.size.width - 40.0);
        let at = NSPoint::new((all.origin.x + (all.size.width - w) / 2.0).round(), all.origin.y + 24.0);
        self.panel.setFrame_display(NSRect::new(at, NSSize::new(w, HIGH)), true);
        self.panel.invalidateShadow();
        if let Some(v) = self.panel.contentView() {
            v.setNeedsDisplay(true);
        }
    }
}
