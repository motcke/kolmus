//! The shortcut. On X11 any program can see the keys; on Wayland the small program kolmus-keys does (bin/kolmus-keys.rs).

use crate::chord::{self, Say};
use crate::{app, hands, x11};
use kolmus_core::dictation::Over;
use std::io::{Read, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering::Relaxed};
use std::time::Duration;

/// Text of the current dictation is already in the field.
pub static TYPED: AtomicBool = AtomicBool::new(false);
/// A dictation that ended by itself.
pub static OVER: Over = Over::new();
/// How many dictations kolmus-keys started since it runs: only whether that is odd matters.
static STARTS: AtomicU8 = AtomicU8::new(0);
static CLICKED: AtomicBool = AtomicBool::new(false);
pub static SHORTCUT: AtomicUsize = AtomicUsize::new(0);
/// There is a keyboard, and it can be read.
static HEARS: AtomicBool = AtomicBool::new(false);
static EAR: Mutex<Option<(Child, ChildStdin)>> = Mutex::new(None);

pub fn hears() -> bool {
    HEARS.load(Relaxed)
}

/// From whoever watches the keys, on a thread of its own.
pub fn say(s: Say) {
    if s == Say::Touched {
        CLICKED.store(true, Relaxed);
    }
    if s == Say::Start {
        OVER.start();
        STARTS.fetch_add(1, Relaxed);
    }
    app::say(s);
}

pub fn listen() {
    std::thread::spawn(|| {
        if !hands::on_wayland() {
            x11::listen(|| HEARS.store(true, Relaxed));
            HEARS.store(false, Relaxed);
            return;
        }
        loop {
            let which = SHORTCUT.load(Relaxed);
            if let Some(mut out) = start(which) {
                let mut b = [0];
                let mut talking = false;
                while out.read(&mut b).is_ok_and(|n| n == 1) {
                    let s = match b[0] {
                        b'K' => {
                            HEARS.store(true, Relaxed);
                            continue;
                        }
                        b'S' => Say::Start,
                        b'F' => Say::Free,
                        b'E' => Say::Finish,
                        b'L' => Say::FinishLetter,
                        b'O' => Say::FinishOther,
                        b'C' => Say::Cancel,
                        _ => Say::Touched,
                    };
                    talking = matches!(s, Say::Start | Say::Free) || talking && s == Say::Touched;
                    say(s);
                }
                if talking {
                    say(Say::Finish);
                }
                if let Some((mut c, _)) = EAR.lock().unwrap().take() {
                    let _ = c.wait();
                }
            }
            HEARS.store(false, Relaxed);
            if which == SHORTCUT.load(Relaxed) {
                std::thread::sleep(Duration::from_secs(2)); // it was not stopped for another shortcut
            }
        }
    });
}

fn start(which: usize) -> Option<impl Read> {
    let program = std::env::current_exe().ok()?;
    // beside this program, or where the packages put it
    let places = [program.with_file_name("kolmus-keys"), "/usr/lib/kolmus/kolmus-keys".into()];
    let mut c = places.iter().filter(|p| p.exists()).find_map(|p| Command::new(p).arg(which.to_string()).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().ok())?;
    let (input, out) = (c.stdin.take()?, c.stdout.take()?);
    STARTS.store(0, Relaxed);
    *EAR.lock().unwrap() = Some((c, input));
    Some(out)
}

pub fn typed(yes: bool) {
    if TYPED.swap(yes, Relaxed) != yes
        && let Some((_, input)) = &mut *EAR.lock().unwrap()
    {
        let _ = input.write_all(if yes { b"1" } else { b"0" });
    }
}

/// This dictation ended by itself. False when the user is already in the next one.
pub fn over(id: u32) -> bool {
    OVER.end(id);
    if !hands::on_wayland() {
        return OVER.last(id); // x11.rs asks OVER
    }
    let now = OVER.take();
    if now && let Some((_, input)) = &mut *EAR.lock().unwrap() {
        let _ = input.write_all(&[b'2' + STARTS.load(Relaxed) % 2]);
    }
    now
}

/// Whether there was a click, or a key, since the last time this was asked.
pub fn clicked() -> bool {
    CLICKED.swap(false, Relaxed)
}

pub fn shortcut(index: usize) {
    if SHORTCUT.swap(index.min(chord::CHOICES.len() - 1), Relaxed) != index {
        // the end of its input ends it, and then it starts again with the new one
        if let Some((c, _)) = &mut *EAR.lock().unwrap() {
            let _ = c.kill();
        }
    }
}

/// Nothing is heard any more.
pub fn stop() {
    if let Some((c, _)) = &mut *EAR.lock().unwrap() {
        let _ = c.kill();
    }
}
