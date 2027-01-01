//! X11: seeing keys and clicks, and typing. Every program there may do both.

use crate::chord::{self, CHOICES, Chord, Say};
use crate::hands::{Hands, Talk};
use crate::keys::{self, SHORTCUT, TYPED};
use std::collections::HashSet;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use x11rb::connection::Connection;
use x11rb::errors::ReplyError;
use x11rb::protocol::Event;
use x11rb::protocol::xinput::{self, ConnectionExt as _, XIEventMask};
use x11rb::protocol::xproto::*;
use x11rb::protocol::xtest::ConnectionExt as _;
use x11rb::rust_connection::RustConnection;

type Result<T> = std::result::Result<T, ReplyError>;

const SHIFT: u32 = 0xFFE1;
/// X11's numbers of keys are the kernel's and 8.
const EVENT: u8 = 8;

/// A key that the keyboard does not have, and what it types now.
struct Spare {
    code: u8,
    says: Option<char>,
    used: Instant,
}

struct Typist {
    x: RustConnection,
    root: Window,
    active: Atom,
    spare: Mutex<Vec<Spare>>,
}

/// Shared with the thread that listens: what it grabbed comes to it.
static LISTENER: OnceLock<(RustConnection, Window)> = OnceLock::new();

pub fn hands() -> Option<Box<dyn Hands>> {
    let (x, screen) = x11rb::connect(None).ok()?;
    let root = x.setup().roots[screen].root;
    let active = x.intern_atom(false, b"_NET_ACTIVE_WINDOW").ok()?.reply().ok()?.atom;
    x.xtest_get_version(2, 2).ok()?.reply().ok()?;
    Some(Box::new(Typist { x, root, active, spare: Mutex::default() }))
}

/// The window in front, as the window manager tells it, and if there is none, the one with the keyboard.
pub fn front(x: &impl Connection, root: Window, active: Atom) -> Option<Window> {
    let told = x.get_property(false, root, active, AtomEnum::WINDOW, 0, 1).ok()?.reply().ok()?.value32().and_then(|mut v| v.next());
    told.filter(|w| *w != 0).or_else(|| x.get_input_focus().ok()?.reply().ok().map(|f| f.focus).filter(|w| *w > 1 && *w != root))
}

/// Deleting and a new line are keys of our own too: the user's are taken while he talks without holding.
const BACK: char = '\u{8}';
const ENTER: char = '\n';

fn symbol(c: char) -> u32 {
    match c as u32 {
        8 => 0xFF08,
        10 => 0xFF0D,
        u @ (0x20..=0x7E | 0xA0..=0xFF) => u,
        u => 0x0100_0000 | u,
    }
}

/// What the keyboard says now: for each key from the first, its symbols.
fn map(x: &RustConnection) -> Result<(u8, usize, Vec<u32>)> {
    let (first, last) = (x.setup().min_keycode, x.setup().max_keycode);
    let m = x.get_keyboard_mapping(first, last - first + 1)?.reply()?;
    Ok((first, m.keysyms_per_keycode as usize, m.keysyms))
}

impl Typist {
    fn press(&self, code: u8, down: bool) -> Result<()> {
        self.x.xtest_fake_input(if down { KEY_PRESS_EVENT } else { KEY_RELEASE_EVENT }, code, 0, self.root, 0, 0, 0)?;
        Ok(())
    }
    fn tap(&self, code: u8) -> Result<()> {
        self.press(code, true)?;
        self.press(code, false)?;
        self.x.flush()?;
        std::thread::sleep(Duration::from_micros(600)); // some programs lose keys that come all at once
        Ok(())
    }

    /// Takes the shortcut, and whatever else is held, off the keys that are about to be typed. When the user lets go, that
    /// changes nothing more.
    fn lift(&self, nothing: Option<u8>) -> Result<()> {
        let held = self.x.query_keymap()?.reply()?.keys;
        let mods = self.x.get_modifier_mapping()?.reply()?;
        let per = mods.keycodes_per_modifier() as usize;
        // not Caps Lock and Num Lock, which are the second and usually the fifth: those are not held
        let all = mods.keycodes.iter().enumerate().filter(|(i, k)| i / per != 1 && **k != 0 && held[**k as usize / 8] >> (**k % 8) & 1 == 1);
        let all: HashSet<u8> = all.map(|(_, k)| *k).collect();
        if let (false, Some(n)) = (all.is_empty(), nothing) {
            self.tap(n)?; // Super or Alt that goes up right after it opens no menu
        }
        for k in all {
            self.press(k, false)?;
        }
        Ok(())
    }

    /// The keys for these characters. None of what is there is changed while it may still be read, if that can be helped.
    fn keys(&self, spare: &mut [Spare], text: &[char]) -> Result<Vec<u8>> {
        let (mut out, mut changed, mut reused) = (Vec::new(), false, false);
        for c in text {
            let at = spare.iter().position(|s| s.says == Some(*c));
            let i = at.or_else(|| {
                let free = |s: &Spare| s.says.is_none_or(|c| !text.contains(&c));
                (0..spare.len()).filter(|i| free(&spare[*i])).min_by_key(|i| (spare[*i].says.is_some(), spare[*i].used))
            });
            let Some(i) = i else { break };
            let s = &mut spare[i];
            if at.is_none() {
                reused |= s.says.is_some();
                changed = true;
                // twice, or Caps Lock would make another letter of it
                self.x.change_keyboard_mapping(1, s.code, 2, &[symbol(*c); 2])?;
                s.says = Some(*c);
            }
            s.used = Instant::now();
            out.push(s.code);
        }
        if changed {
            self.x.get_input_focus()?.reply()?;
            std::thread::sleep(Duration::from_millis(if reused { 60 } else { 15 }));
        }
        Ok(out)
    }

    fn type_all(&self, delete: usize, text: &str) -> Result<()> {
        let mut spare = self.spare.lock().unwrap();
        let (first, per, all) = map(&self.x)?;
        let of = |code: u8| &all[(code - first) as usize * per..][..per];
        let code = |symbol: u32| (0..all.len() / per).map(|i| first + i as u8).find(|c| of(*c)[0] == symbol);
        // the layout may have been changed, and with it all of ours
        if spare.is_empty() || spare.iter().any(|s| of(s.code)[0] != s.says.map_or(0, symbol)) {
            let empty = (0..all.len() / per).map(|i| first + i as u8).filter(|c| of(*c).iter().all(|s| *s == 0));
            *spare = empty.map(|code| Spare { code, says: None, used: Instant::now() }).collect();
            if spare.len() > 8 {
                spare.pop(); // this one stays empty: see lift
            }
        }
        let nothing = (0..all.len() / per).rev().map(|i| first + i as u8).find(|c| of(*c).iter().all(|s| *s == 0) && !spare.iter().any(|s| s.code == *c));
        self.lift(nothing)?;
        if delete > 0
            && let Some(back) = self.keys(&mut spare, &[BACK])?.first()
        {
            for _ in 0..delete {
                self.tap(*back)?;
            }
        }
        for (i, line) in text.split('\n').enumerate() {
            if i > 0
                && let (Some(shift), Some(enter)) = (code(SHIFT), self.keys(&mut spare, &[ENTER])?.first())
            {
                // with Shift: a new line also where Enter alone would send the message
                self.press(shift, true)?;
                self.tap(*enter)?;
                self.press(shift, false)?;
            }
            let mut rest: &[char] = &line.chars().collect::<Vec<_>>();
            while !rest.is_empty() {
                let keys = self.keys(&mut spare, rest)?;
                if keys.is_empty() {
                    break; // a keyboard with no room at all
                }
                for k in &keys {
                    self.tap(*k)?;
                }
                rest = &rest[keys.len()..];
            }
        }
        self.x.get_input_focus()?.reply()?;
        Ok(())
    }
}

impl Drop for Typist {
    fn drop(&mut self) {
        for s in self.spare.lock().unwrap().iter().filter(|s| s.says.is_some()) {
            let _ = self.x.change_keyboard_mapping(1, s.code, 1, &[0]);
        }
        let _ = self.x.get_input_focus().map(|c| c.reply());
    }
}

impl Hands for Typist {
    fn front(&self) -> Option<isize> {
        front(&self.x, self.root, self.active).map(|w| w as isize)
    }
    fn type_text(&self, delete: usize, text: &str) {
        let _ = self.type_all(delete, text);
    }
    /// It did not get there.
    fn undo(&self, _: bool) -> bool {
        true
    }
    /// Space and Esc are taken while the shortcut is held, and without holding every key that can end it.
    fn talk(&self, t: Talk) {
        let Some((x, root)) = LISTENER.get() else { return };
        let Ok((first, per, all)) = map(x) else { return };
        let ours: Vec<u8> = self.spare.lock().unwrap().iter().map(|s| s.code).collect();
        let _ = x.ungrab_key(Grab::ANY, *root, ModMask::ANY);
        let grab = |code: u8, m: ModMask| drop(x.grab_key(false, *root, m, code, GrabMode::ASYNC, GrabMode::ASYNC).map(|c| c.ignore_error()));
        for (i, s) in all.chunks_exact(per).enumerate() {
            let code = first + i as u8;
            if ours.contains(&code) {
                continue;
            }
            let order = [chord::SPACE, chord::ESC].contains(&(code as u16 - EVENT as u16));
            match t {
                Talk::Hold if order => grab(code, ModMask::ANY),
                Talk::Free if order || !chord::holds(code as u16 - EVENT as u16) && !chord::nothing(code as u16 - EVENT as u16) => {
                    if s.iter().any(|s| *s != 0) {
                        for lock in [ModMask::default(), ModMask::LOCK, ModMask::M2, ModMask::LOCK | ModMask::M2] {
                            grab(code, lock);
                            grab(code, lock | ModMask::SHIFT);
                        }
                    }
                }
                _ => {}
            }
        }
        let _ = x.flush();
    }
}

/// Watches the keys and the clicks, until X11 is gone.
pub fn listen(ready: impl FnOnce()) {
    let _ = watch(ready);
}

fn watch(ready: impl FnOnce()) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let (x, screen) = x11rb::connect(None)?;
    let root = x.setup().roots[screen].root;
    let (x, _) = LISTENER.get_or_init(|| (x, root));
    x.xinput_xi_query_version(2, 2)?.reply()?;
    // what programs type, and Kolmus among them, comes from a keyboard of its own
    let devices = x.xinput_xi_query_device(xinput::Device::ALL)?.reply()?.infos;
    let typed: Vec<u16> = devices.iter().filter(|d| String::from_utf8_lossy(&d.name).contains("XTEST")).map(|d| d.deviceid).collect();
    let mask = XIEventMask::RAW_KEY_PRESS | XIEventMask::RAW_KEY_RELEASE | XIEventMask::RAW_BUTTON_PRESS;
    x.xinput_xi_select_events(root, &[xinput::EventMask { deviceid: xinput::Device::ALL_MASTER.into(), mask: vec![mask] }])?.check()?;
    ready();
    let mut chord = (0, Chord::new(CHOICES[0].2));
    loop {
        let (key, down) = match x.wait_for_event()? {
            Event::XinputRawKeyPress(e) if !typed.contains(&e.sourceid) && !e.flags.contains(xinput::KeyEventFlags::KEY_REPEAT) => (e.detail, true),
            Event::XinputRawKeyRelease(e) if !typed.contains(&e.sourceid) => (e.detail, false),
            Event::XinputRawButtonPress(e) => {
                // 4 to 7 are the wheel
                if !(4..=7).contains(&e.detail) {
                    keys::say(Say::Touched);
                }
                continue;
            }
            // one that was taken: and now the keyboard goes back to the program in front
            Event::KeyPress(e) => {
                x.ungrab_keyboard(e.time)?;
                x.flush()?;
                continue;
            }
            _ => continue,
        };
        let which = SHORTCUT.load(Relaxed);
        if chord.0 != which {
            chord = (which, Chord::new(CHOICES[which].2));
        }
        if keys::OVER.take() {
            chord.1.over();
        }
        if let Some(s) = chord.1.key((key as u16).saturating_sub(EVENT as u16), down, TYPED.load(Relaxed)) {
            keys::say(s);
        }
    }
}
