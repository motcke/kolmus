//! The languages in the settings are put in order by dragging. Each is a row, with its mark and a handle; the row follows
//! the mouse, and the others make room. With the keyboard: up and down. VoiceOver: as a control that goes up and down.

use crate::settings;
use block2::RcBlock;
use kolmus_core::drag::{place, shift};
use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::*;
use objc2_foundation::*;
use std::cell::Cell;
use std::ptr::NonNull;

const ESC: u16 = 53;
const DOWN: u16 = 125;
const UP: u16 = 126;

pub struct Place {
    at: usize,
    lifted: Cell<bool>,
}

define_class!(
    /// A language.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "KolmusRow"]
    #[ivars = Place]
    pub struct Row;

    impl Row {
        #[unsafe(method(drawRect:))]
        fn draw(&self, _: NSRect) {
            if self.ivars().lifted.get() {
                // nothing shows through: it passes over the others
                NSColor::windowBackgroundColor().setFill();
                NSRectFill(self.bounds());
                NSColor::colorWithSRGBRed_green_blue_alpha(1.0, 207.0 / 255.0, 0.2, 0.45).setFill();
                NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(self.bounds(), 6.0, 6.0).fill();
            }
        }
    }
);

define_class!(
    /// Three lines: what a language is dragged by.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "KolmusHandle"]
    #[ivars = usize]
    pub struct Handle;

    impl Handle {
        #[unsafe(method(drawRect:))]
        fn draw(&self, _: NSRect) {
            let NSSize { width: w, height: h } = self.bounds().size;
            NSColor::secondaryLabelColor().setFill();
            for i in [-1.0, 0.0, 1.0] {
                let line = NSRect::new(NSPoint::new((w - 16.0) / 2.0, h / 2.0 + i * 5.0 - 1.0), NSSize::new(16.0, 2.0));
                NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(line, 1.0, 1.0).fill();
            }
        }
        #[unsafe(method(resetCursorRects))]
        fn cursor(&self) {
            self.addCursorRect_cursor(self.bounds(), &NSCursor::openHandCursor());
        }
        #[unsafe(method(acceptsFirstMouse:))]
        fn first_mouse(&self, _: Option<&NSEvent>) -> bool {
            true
        }
        #[unsafe(method(mouseDown:))]
        fn down(&self, e: &NSEvent) {
            drag(self, e);
        }

        #[unsafe(method(acceptsFirstResponder))]
        fn accepts(&self) -> bool {
            true
        }
        /// By Tab, only when the system is set to go over all the controls.
        #[unsafe(method(canBecomeKeyView))]
        fn by_tab(&self) -> bool {
            NSApplication::sharedApplication(self.mtm()).isFullKeyboardAccessEnabled()
        }
        #[unsafe(method(keyDown:))]
        fn key(&self, e: &NSEvent) {
            match e.keyCode() {
                UP => drop(self.go(-1)),
                DOWN => drop(self.go(1)),
                _ => unsafe { msg_send![super(self), keyDown: e] },
            }
        }
        #[unsafe(method(drawFocusRingMask))]
        fn ring(&self) {
            NSRectFill(self.bounds());
        }
        #[unsafe(method(focusRingMaskBounds))]
        fn ring_bounds(&self) -> NSRect {
            self.bounds()
        }

        #[unsafe(method(accessibilityPerformIncrement))]
        fn increment(&self) -> bool {
            self.go(-1)
        }
        #[unsafe(method(accessibilityPerformDecrement))]
        fn decrement(&self) -> bool {
            self.go(1)
        }
    }
);

impl Handle {
    /// One place up or down.
    fn go(&self, by: isize) -> bool {
        let at = *self.ivars();
        let to = at.checked_add_signed(by).filter(|t| *t < rows(self).len());
        if let Some(to) = to {
            settings::moved(at, to);
            dispatch2::DispatchQueue::main().exec_async(settings::refresh);
        }
        to.is_some()
    }
}

/// A language at the place `at`, which `frame` is the whole of.
pub fn row(at: usize, frame: NSRect, mtm: MainThreadMarker) -> Retained<Row> {
    let this = Row::alloc(mtm).set_ivars(Place { at, lifted: Cell::new(false) });
    unsafe { msg_send![super(this), initWithFrame: frame] }
}

pub fn handle(at: usize, says: &str, frame: NSRect, mtm: MainThreadMarker) -> Retained<Handle> {
    let this = Handle::alloc(mtm).set_ivars(at);
    let this: Retained<Handle> = unsafe { msg_send![super(this), initWithFrame: frame] };
    this.setAccessibilityElement(true);
    this.setAccessibilityRole(Some(unsafe { NSAccessibilityIncrementorRole }));
    this.setAccessibilityLabel(Some(&NSString::from_str(says)));
    this.setToolTip(Some(&NSString::from_str(says)));
    this
}

/// All the languages, in their order.
fn rows(handle: &Handle) -> Vec<Retained<Row>> {
    let sheet = unsafe { handle.superview().and_then(|r| r.superview()) };
    let mut all: Vec<Retained<Row>> = sheet.map_or(Vec::new(), |s| s.subviews().iter().filter_map(|v| v.downcast::<Row>().ok()).collect());
    all.sort_by_key(|r| r.ivars().at);
    all
}

/// Gives the keyboard to the handle at this place.
pub fn focus(sheet: &NSView, at: usize) {
    let row = sheet.subviews().iter().filter_map(|v| v.downcast::<Row>().ok()).find(|r| r.ivars().at == at);
    let handle = row.and_then(|r| r.subviews().iter().find_map(|v| v.downcast::<Handle>().ok()));
    if let (Some(h), Some(w)) = (handle, sheet.window()) {
        w.makeFirstResponder(Some(&h));
    }
}

/// Follows the mouse until its button is up.
fn drag(handle: &Handle, began: &NSEvent) {
    let all = rows(handle);
    let at = *handle.ivars();
    let (Some(window), Some(row)) = (handle.window(), all.get(at).cloned()) else { return };
    let Some(sheet) = (unsafe { row.superview() }) else { return };
    let places: Vec<NSPoint> = all.iter().map(|r| r.frame().origin).collect();
    let high = all.get(1).map_or(1.0, |r| r.frame().origin.y - places[0].y); // the sheet counts from the top
    let spot = |i: usize, rows: f64| NSPoint::new(places[i].x, places[i].y + rows * high);
    let glide = |i: usize, rows: f64| all[i].animator().setFrameOrigin(spot(i, rows));

    row.ivars().lifted.set(true);
    row.setNeedsDisplay(true);
    sheet.addSubview_positioned_relativeTo(&row, NSWindowOrderingMode::Above, None);
    window.makeFirstResponder(Some(handle));
    let (start, mut to) = (began.locationInWindow().y, at);
    while let Some(e) = window.nextEventMatchingMask(NSEventMask::LeftMouseDragged | NSEventMask::LeftMouseUp | NSEventMask::KeyDown) {
        let kind = e.r#type();
        if kind == NSEventType::KeyDown {
            if e.keyCode() == ESC {
                to = at;
                break;
            }
            continue;
        }
        let by = ((start - e.locationInWindow().y) / high).clamp(-(at as f64), (all.len() - 1 - at) as f64);
        row.setFrameOrigin(spot(at, by));
        let now = place(at, all.len(), by);
        if now != to {
            to = now;
            for i in (0..all.len()).filter(|i| *i != at) {
                glide(i, shift(at, to, i));
            }
        }
        if kind == NSEventType::LeftMouseUp {
            break;
        }
    }
    // meanwhile the window may have been filled anew: a microphone was connected, or a language arrived
    if row.window().is_none() {
        return;
    }
    if to != at {
        settings::moved(at, to);
    }
    let settle = RcBlock::new(|c: NonNull<NSAnimationContext>| {
        // SAFETY: it is alive in the call
        unsafe { c.as_ref() }.setDuration(0.12);
        for i in 0..all.len() {
            glide(i, shift(at, to, i));
        }
    });
    let then = RcBlock::new(settings::refresh);
    NSAnimationContext::runAnimationGroup_completionHandler(&settle, Some(&then));
}
