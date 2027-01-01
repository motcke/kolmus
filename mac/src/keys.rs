//! Keys in and keys out: the shortcut, and typing into whatever program is in front.
//!
//! macOS lets a program do both only after the user allowed it under Accessibility. The keys are listened to on a thread
//! that does nothing else: every key on the computer waits for it, and macOS turns off a listener that is slow.

use crate::app;
use crate::chord::{self, Chord};
use kolmus_core::dictation::{Over, Say};
use objc2_application_services::{AXIsProcessTrusted, AXIsProcessTrustedWithOptions, kAXTrustedCheckOptionPrompt};
use objc2_core_foundation::{CFBoolean, CFDictionary, CFMachPort, CFRetained, CFRunLoop, CFType, kCFRunLoopCommonModes};
use objc2_core_graphics::*;
use std::cell::RefCell;
use std::ffi::c_void;
use std::ptr::{NonNull, null_mut};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::time::Duration;

/// Marks the keys this program sends, so that it does not take them for the user's.
const OURS: i64 = 0x6b6f_6c6d;
const DELETE: u16 = 51;
const RETURN: u16 = 36;
/// What one event may hold.
const PIECE: usize = 20;

/// Text of the current dictation is already in the field.
pub static TYPED: AtomicBool = AtomicBool::new(false);
/// A dictation that ended by itself.
pub static OVER: Over = Over::new();
static CLICKED: AtomicBool = AtomicBool::new(false);
static WATCH: AtomicBool = AtomicBool::new(false);
static SHORTCUT: AtomicUsize = AtomicUsize::new(0);

thread_local! {
    static CHORD: RefCell<(usize, Chord)> = RefCell::new((0, Chord::new(chord::CHOICES[0].2)));
    static TAP: RefCell<Option<CFRetained<CFMachPort>>> = const { RefCell::new(None) };
}

/// Whether the user allowed it under Accessibility.
pub fn allowed() -> bool {
    unsafe { AXIsProcessTrusted() }
}

/// Makes macOS put Kolmus in its list, and point the user there.
pub fn ask() {
    let yes: &CFType = CFBoolean::new(true);
    let options = CFDictionary::<CFType, CFType>::from_slices(&[unsafe { kAXTrustedCheckOptionPrompt }], &[yes]);
    unsafe { AXIsProcessTrustedWithOptions(Some(options.as_opaque())) };
}

unsafe extern "C-unwind" fn event(_: CGEventTapProxy, kind: CGEventType, event: NonNull<CGEvent>, _: *mut c_void) -> *mut CGEvent {
    // SAFETY: macOS hands a living event
    let e = unsafe { event.as_ref() };
    let pass = event.as_ptr();
    if matches!(kind, CGEventType::TapDisabledByTimeout | CGEventType::TapDisabledByUserInput) {
        TAP.with_borrow(|t| t.iter().for_each(|t| CGEvent::tap_enable(t, true)));
        if CHORD.with_borrow_mut(|c| c.1.reset()) {
            app::say(Say::Finish);
        }
        return pass;
    }
    if CGEvent::integer_value_field(Some(e), CGEventField::EventSourceUserData) == OURS {
        return pass;
    }
    if matches!(kind, CGEventType::LeftMouseDown | CGEventType::RightMouseDown | CGEventType::OtherMouseDown) {
        CLICKED.store(true, Relaxed);
        if WATCH.load(Relaxed) {
            app::say(Say::Touched);
        }
        return pass;
    }
    let (swallow, say) = CHORD.with_borrow_mut(|(which, c)| {
        let want = SHORTCUT.load(Relaxed);
        if *which != want {
            (*which, *c) = (want, Chord::new(chord::CHOICES[want].2));
        }
        if OVER.take() {
            c.over();
        }
        if kind == CGEventType::FlagsChanged { (false, c.held(held(e))) } else { c.key(code(e), kind == CGEventType::KeyDown, TYPED.load(Relaxed)) }
    });
    if let Some(s) = say {
        if s == Say::Start {
            OVER.start();
        }
        app::say(s);
    }
    if swallow { null_mut() } else { pass }
}

fn code(e: &CGEvent) -> u16 {
    CGEvent::integer_value_field(Some(e), CGEventField::KeyboardEventKeycode) as u16
}

fn held(e: &CGEvent) -> u8 {
    let flags = CGEvent::flags(Some(e));
    let one = |mask, key| if flags.contains(mask) { key } else { 0 };
    one(CGEventFlags::MaskControl, chord::CTRL)
        | one(CGEventFlags::MaskAlternate, chord::OPTION)
        | one(CGEventFlags::MaskCommand, chord::COMMAND)
        | one(CGEventFlags::MaskSecondaryFn, chord::FN)
        | one(CGEventFlags::MaskShift, chord::SHIFT)
}

/// Starts listening as soon as it is allowed.
pub fn listen() {
    std::thread::spawn(|| {
        let kinds = [CGEventType::KeyDown, CGEventType::KeyUp, CGEventType::FlagsChanged, CGEventType::LeftMouseDown, CGEventType::RightMouseDown, CGEventType::OtherMouseDown];
        let mask = kinds.iter().fold(0, |m, k| m | 1u64 << k.0);
        let tap = loop {
            let tap = allowed().then(|| unsafe {
                CGEvent::tap_create(CGEventTapLocation::SessionEventTap, CGEventTapPlacement::HeadInsertEventTap, CGEventTapOptions::Default, mask, Some(event), null_mut())
            });
            match tap.flatten() {
                Some(t) => break t,
                None => std::thread::sleep(Duration::from_secs(1)),
            }
        };
        let source = CFMachPort::new_run_loop_source(None, Some(&tap), 0);
        let run = CFRunLoop::current().expect("no run loop");
        run.add_source(source.as_deref(), unsafe { kCFRunLoopCommonModes });
        CGEvent::tap_enable(&tap, true);
        TAP.set(Some(tap));
        CFRunLoop::run();
    });
}

/// Clicks are only told of while they matter.
pub fn watch_clicks(on: bool) {
    WATCH.store(on, Relaxed);
}

/// Whether there was a click since the last time this was asked.
pub fn clicked() -> bool {
    CLICKED.swap(false, Relaxed)
}

pub fn shortcut(index: usize) {
    SHORTCUT.store(index, Relaxed);
}

/// One key, down and up, with nothing held but what `flags` says.
fn press(source: Option<&CGEventSource>, key: u16, flags: CGEventFlags, text: &[u16]) {
    for down in [true, false] {
        let Some(e) = CGEvent::new_keyboard_event(source, key, down) else { return };
        if !text.is_empty() {
            unsafe { CGEvent::keyboard_set_unicode_string(Some(&e), text.len() as _, text.as_ptr()) };
        }
        CGEvent::set_flags(Some(&e), flags);
        CGEvent::set_integer_value_field(Some(&e), CGEventField::EventSourceUserData, OURS);
        CGEvent::post(CGEventTapLocation::SessionEventTap, Some(&e));
    }
    // some programs lose keys that come all at once
    std::thread::sleep(Duration::from_micros(700));
}

/// Deletes so many characters before the cursor, and types.
pub fn type_text(delete: usize, text: &str) {
    // a source of its own: it does not know that the user is holding the shortcut
    let source = CGEventSource::new(CGEventSourceStateID::Private);
    let source = source.as_deref();
    for _ in 0..delete {
        press(source, DELETE, CGEventFlags(0), &[]);
    }
    for (i, line) in text.split('\n').enumerate() {
        if i > 0 {
            // with Shift: a new line also where Return alone would send the message
            press(source, RETURN, CGEventFlags::MaskShift, &[]);
        }
        let mut piece: Vec<u16> = Vec::with_capacity(PIECE);
        for c in line.chars() {
            if piece.len() + c.len_utf16() > PIECE {
                press(source, 0, CGEventFlags(0), &piece);
                piece.clear();
            }
            piece.extend_from_slice(c.encode_utf16(&mut [0; 2]));
        }
        if !piece.is_empty() {
            press(source, 0, CGEventFlags(0), &piece);
        }
    }
}
