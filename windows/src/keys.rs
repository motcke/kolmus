//! Keys in and keys out: the shortcut, and typing into whatever program is in front.
//!
//! The hook runs on a thread that does nothing else. Every key on the computer waits for it, and Windows drops a hook
//! that is slow.

use crate::chord::{self, Chord};
use crate::{WM_KEY, main_window};
use kolmus_core::dictation::{Over, Say};
use std::cell::RefCell;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::{GetCurrentThread, GetCurrentThreadId, SetThreadPriority, THREAD_PRIORITY_TIME_CRITICAL};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Marks the keys this program sends, so that it does not take them for the user's.
const OURS: usize = 0x6b6f_6c6d;
const WATCH: u32 = WM_APP;
const SHORTCUT: u32 = WM_APP + 1;

/// Text of the current dictation is already in the field.
pub static TYPED: AtomicBool = AtomicBool::new(false);
/// A dictation that ended by itself.
pub static OVER: Over = Over::new();
static THREAD: OnceLock<u32> = OnceLock::new();
static MOUSE: AtomicUsize = AtomicUsize::new(0);

thread_local!(static CHORD: RefCell<Chord> = RefCell::new(Chord::new(chord::CHOICES[0].2)));

fn say(s: Say) {
    if s == Say::Start {
        OVER.start();
    }
    let _ = unsafe { PostMessageW(Some(main_window()), WM_KEY, WPARAM(s as usize), LPARAM(0)) };
}

extern "system" fn key(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        // SAFETY: Windows hands a low-level keyboard hook this struct
        let k = unsafe { &*(l.0 as *const KBDLLHOOKSTRUCT) };
        let down = matches!(w.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
        // Shift, Caps Lock, the volume and the like, and a laptop's Fn change nothing by themselves
        if k.dwExtraInfo != OURS && !matches!(k.vkCode, 0x10 | 0xA0 | 0xA1 | 0x14 | 0xA6..=0xB7 | 0xFF) {
            let held = |k: u16| unsafe { GetAsyncKeyState(k as i32) } < 0;
            let a = CHORD.with_borrow_mut(|c| {
                if OVER.take() {
                    c.over();
                }
                c.key(k.vkCode as u16, down, TYPED.load(Relaxed), held)
            });
            if !a.send.is_empty() {
                send(&a.send.iter().map(|(k, down)| press(*k, *down)).collect::<Vec<_>>());
            }
            if let Some(s) = a.say {
                say(s);
            }
            if a.swallow {
                return LRESULT(1);
            }
        }
    }
    unsafe { CallNextHookEx(None, code, w, l) }
}

extern "system" fn mouse(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 && matches!(w.0 as u32, WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_XBUTTONDOWN) {
        say(Say::Touched);
    }
    unsafe { CallNextHookEx(None, code, w, l) }
}

/// The screen was locked, or Windows asks for an administrator: keys go up unseen there.
extern "system" fn elsewhere(_: HWINEVENTHOOK, _: u32, _: HWND, _: i32, _: i32, _: u32, _: u32) {
    if CHORD.with_borrow_mut(Chord::reset) {
        say(Say::Finish);
    }
}

pub fn listen() {
    let (tell, ready) = std::sync::mpsc::channel();
    std::thread::spawn(move || unsafe {
        let mut m = MSG::default();
        let _ = PeekMessageW(&mut m, None, WM_USER, WM_USER, PM_NOREMOVE); // makes the queue
        let _ = THREAD.set(GetCurrentThreadId());
        let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL);
        let _ = tell.send(());
        let _hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(key), None, 0).expect("no keyboard hook");
        SetWinEventHook(EVENT_SYSTEM_DESKTOPSWITCH, EVENT_SYSTEM_DESKTOPSWITCH, None, Some(elsewhere), 0, 0, WINEVENT_OUTOFCONTEXT);
        let mut clicks: Option<HHOOK> = None;
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            match m.message {
                WATCH if m.wParam.0 == 1 && clicks.is_none() => clicks = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse), None, 0).ok(),
                WATCH if m.wParam.0 == 0 => {
                    if let Some(h) = clicks.take() {
                        let _ = UnhookWindowsHookEx(h);
                    }
                }
                SHORTCUT => CHORD.set(Chord::new(chord::CHOICES[m.wParam.0].2)),
                _ => {
                    DispatchMessageW(&m);
                }
            }
        }
    });
    let _ = ready.recv();
}

fn tell(message: u32, value: usize) {
    if let Some(t) = THREAD.get() {
        let _ = unsafe { PostThreadMessageW(*t, message, WPARAM(value), LPARAM(0)) };
    }
}

/// Clicks are only listened to while they matter: from the first word until the cursor may have moved.
pub fn watch_clicks(on: bool) {
    if MOUSE.swap(on as usize, Relaxed) != on as usize {
        tell(WATCH, on as usize);
    }
}

/// Whether a mouse button is down, or went down since the last time this was asked. A second look, in case Windows
/// skipped the hook on a busy computer.
pub fn clicked() -> bool {
    [VK_LBUTTON, VK_RBUTTON, VK_MBUTTON].iter().fold(false, |any, b| unsafe { GetAsyncKeyState(b.0 as i32) } != 0 || any)
}

pub fn shortcut(index: usize) {
    tell(SHORTCUT, index);
}

fn input(vk: u16, scan: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    let ki = KEYBDINPUT { wVk: VIRTUAL_KEY(vk), wScan: scan, dwFlags: flags, time: 0, dwExtraInfo: OURS };
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki } }
}

fn press(vk: u16, down: bool) -> INPUT {
    let mut flags = if down { KEYBD_EVENT_FLAGS(0) } else { KEYEVENTF_KEYUP };
    // the right Ctrl and Alt, the Windows keys, and the keys between the letters and the number pad
    if matches!(vk, 0xA3 | 0xA5 | 0x5B | 0x5C | 0x21..=0x28 | 0x2C..=0x2E) {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    input(vk, unsafe { MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC) } as u16, flags)
}

fn send(keys: &[INPUT]) {
    unsafe { SendInput(keys, size_of::<INPUT>() as i32) };
}

/// Deletes so many characters before the cursor, and types.
pub fn type_text(delete: usize, text: &str) {
    let back = VK_BACK.0;
    let mut k = Vec::new();
    for _ in 0..delete {
        k.extend([press(back, true), press(back, false)]);
    }
    for u in text.encode_utf16() {
        if u == b'\n' as u16 {
            // with Shift: a new line also where Enter alone would send the message
            let (shift, enter) = (VK_LSHIFT.0, VK_RETURN.0);
            k.extend([press(shift, true), press(enter, true), press(enter, false), press(shift, false)]);
        } else {
            k.extend([input(0, u, KEYEVENTF_UNICODE), input(0, u, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP)]);
        }
    }
    if !k.is_empty() {
        send(&k);
    }
}
