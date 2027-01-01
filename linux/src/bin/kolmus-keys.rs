//! Listens to the keyboards for the shortcut, and tells Kolmus when to start and when to stop. Wayland lets no program see
//! keys that are not for it, and Linux lets only the group `input` read the keyboards, so the packages give this program,
//! and nothing else, that group (setgid). Hence it is small, needs no library, and tells only what a dictation needs:
//! never which key it was.
//!
//!   kolmus-keys <shortcut, by its place in chord::CHOICES>
//! Out, a letter for each: S start, F from now on without holding, E end, L the same by a key that types something, O the
//! same by another key, C cancel, T a key or a click that may have moved
//! the cursor; K first, once there is a keyboard. T comes only during a dictation and a little after it, and once more: with
//! no dictation it would tell how the user types.
//! In: 1 and 0, whether text of this dictation is already in the field; 2 and 3, that the dictation ended by itself, when so
//! far there was an even or an odd number of them, or else it is not about the last one. The end of the input ends the
//! program.
#![cfg_attr(not(target_os = "linux"), allow(dead_code))]

#[path = "../chord.rs"]
mod chord;

#[cfg(target_os = "linux")]
fn main() {
    listen::main();
}
#[cfg(not(target_os = "linux"))]
fn main() {}

#[cfg(target_os = "linux")]
mod listen {
    use crate::chord::{CHOICES, Chord, Say};
    use std::collections::HashMap;
    use std::fs::File;
    use std::io::{ErrorKind, Read, Write};
    use std::os::fd::{AsRawFd, FromRawFd};
    use std::os::unix::fs::OpenOptionsExt;
    use std::path::{Path, PathBuf};
    use std::time::{Duration, Instant};

    const EVENT: usize = size_of::<libc::input_event>();
    const EV_KEY: u16 = 1;
    const CLICKS: std::ops::RangeInclusive<u16> = 0x110..=0x117;
    const TOUCH: u16 = 0x14A;
    /// A finger that is on the pad for less than this clicked.
    const TAP: Duration = Duration::from_millis(200);
    /// How long after a dictation its last words may still be on their way.
    const AFTER: Duration = Duration::from_secs(10);

    struct Device {
        file: File,
        keys: bool,
        touched: Option<Instant>,
    }

    /// Whether it has this key or button.
    fn has(bits: &[u8], key: u16) -> bool {
        bits[key as usize / 8] >> (key % 8) & 1 == 1
    }

    fn open(path: &Path) -> Option<Device> {
        let file = File::options().read(true).custom_flags(libc::O_NONBLOCK | libc::O_CLOEXEC).open(path).ok()?;
        if cfg!(feature = "tape") && std::env::var_os("KOLMUS_KEYBOARD").is_some() {
            return Some(Device { file, keys: true, touched: None });
        }
        let mut bits = [0u8; 96];
        // EVIOCGBIT(EV_KEY, 96)
        let ask = 2 << 30 | (bits.len() as libc::c_ulong) << 16 | (b'E' as libc::c_ulong) << 8 | 0x21;
        // SAFETY: the kernel writes up to the 96 bytes that the number says
        if unsafe { libc::ioctl(file.as_raw_fd(), ask as _, bits.as_mut_ptr()) } < 0 {
            return None;
        }
        let keys = has(&bits, 29) && has(&bits, 57);
        (keys || has(&bits, *CLICKS.start()) || has(&bits, TOUCH)).then_some(Device { file, keys, touched: None })
    }

    /// What there is now: new ones are added, and those that are gone fall off when they are read.
    fn find(all: &mut HashMap<PathBuf, Device>) {
        #[cfg(feature = "tape")]
        if let Some(f) = std::env::var_os("KOLMUS_KEYBOARD").map(PathBuf::from) {
            if let Some(d) = open(&f).filter(|_| !all.contains_key(&f)) {
                all.insert(f, d);
            }
            return;
        }
        for f in std::fs::read_dir("/dev/input").into_iter().flatten().flatten().map(|f| f.path()) {
            if f.file_name().is_some_and(|n| n.as_encoded_bytes().starts_with(b"event"))
                && !all.contains_key(&f)
                && let Some(d) = open(&f)
            {
                all.insert(f, d);
            }
        }
    }

    /// Tells when something in /dev/input comes, or is allowed to be read.
    fn watch() -> Option<File> {
        // SAFETY: plain calls; the new number is ours to close
        unsafe {
            let fd = libc::inotify_init1(libc::IN_NONBLOCK | libc::IN_CLOEXEC);
            if fd < 0 {
                return None;
            }
            libc::inotify_add_watch(fd, c"/dev/input".as_ptr(), libc::IN_CREATE | libc::IN_ATTRIB);
            Some(File::from_raw_fd(fd))
        }
    }

    struct Ear {
        chord: Chord,
        typed: bool,
        talking: bool,
        /// How many dictations there were.
        starts: u8,
        /// Until when T is told. None: not before the next dictation.
        until: Option<Instant>,
    }

    impl Ear {
        fn told(&mut self, b: u8) {
            match b {
                b'0' | b'1' => self.typed = b == b'1',
                b'2' | b'3' if self.talking && self.starts % 2 == b - b'2' => {
                    self.chord.over();
                    (self.talking, self.typed, self.until) = (false, false, Some(Instant::now() + AFTER));
                }
                _ => {}
            }
        }

        fn tell(&mut self, s: Say) {
            if s == Say::Start {
                self.starts = self.starts.wrapping_add(1);
            }
            match s {
                Say::Start | Say::Free => (self.talking, self.until) = (true, Some(Instant::now())),
                Say::Finish | Say::FinishLetter | Say::FinishOther | Say::Cancel => (self.talking, self.until) = (false, Some(Instant::now() + AFTER)),
                Say::Touched => {
                    let Some(until) = self.until else { return };
                    if !self.talking && Instant::now() > until {
                        self.until = None;
                    }
                }
            }
            out(match s {
                Say::Start => b"S",
                Say::Free => b"F",
                Say::Finish => b"E",
                Say::FinishLetter => b"L",
                Say::FinishOther => b"O",
                Say::Cancel => b"C",
                Say::Touched => b"T",
            });
        }

        fn event(&mut self, d: &mut Device, code: u16, value: i32) {
            let down = value == 1;
            if CLICKS.contains(&code) {
                if down {
                    self.tell(Say::Touched);
                }
            } else if code == TOUCH {
                if let (false, Some(t)) = (down, d.touched)
                    && t.elapsed() < TAP
                {
                    self.tell(Say::Touched);
                }
                d.touched = down.then(Instant::now);
            } else if d.keys
                && value != 2
                && code < 0x100
                && let Some(s) = self.chord.key(code, down, self.typed)
            {
                self.tell(s);
            }
        }
    }

    fn out(s: &[u8]) {
        if std::io::stdout().write_all(s).and_then(|_| std::io::stdout().flush()).is_err() {
            std::process::exit(0); // nobody listens
        }
    }

    pub fn main() {
        let Some((_, _, keys)) = std::env::args().nth(1).and_then(|a| a.parse::<usize>().ok()).and_then(|i| CHOICES.get(i)) else {
            eprintln!("This is a part of Kolmus, which runs it by itself.");
            std::process::exit(2);
        };
        let (mut all, mut news, mut input) = (HashMap::new(), watch(), std::io::stdin().lock());
        let mut ear = Ear { chord: Chord::new(keys), typed: false, talking: false, starts: 0, until: None };
        let mut told = false;
        find(&mut all);
        loop {
            if !told && all.values().any(|d: &Device| d.keys) {
                told = true;
                out(b"K");
            }
            let names: Vec<PathBuf> = all.keys().cloned().collect();
            let one = |fd| libc::pollfd { fd, events: libc::POLLIN, revents: 0 };
            let mut wait = vec![one(0), one(news.as_ref().map_or(-1, |n| n.as_raw_fd()))];
            wait.extend(names.iter().map(|n| one(all[n].file.as_raw_fd())));
            // SAFETY: a list of our own, with its length
            if unsafe { libc::poll(wait.as_mut_ptr(), wait.len() as _, -1) } < 0 {
                continue;
            }
            if wait[0].revents != 0 {
                let mut b = [0; 16];
                match input.read(&mut b) {
                    Ok(0) | Err(_) => return,
                    Ok(n) => b[..n].iter().for_each(|b| ear.told(*b)),
                }
            }
            if wait[1].revents != 0
                && let Some(n) = &mut news
            {
                while n.read(&mut [0; 4096]).is_ok_and(|n| n > 0) {}
                find(&mut all);
            }
            for (name, w) in names.iter().zip(&wait[2..]) {
                if w.revents == 0 {
                    continue;
                }
                let d = all.get_mut(name).unwrap();
                let mut b = [0u8; EVENT * 64];
                match d.file.read(&mut b) {
                    Ok(n) if n > 0 => {
                        for e in b[..n].chunks_exact(EVENT) {
                            // the time comes first, and then type, code and value
                            let e = &e[EVENT - 8..];
                            let (kind, code) = (u16::from_ne_bytes([e[0], e[1]]), u16::from_ne_bytes([e[2], e[3]]));
                            if kind == EV_KEY {
                                ear.event(d, code, i32::from_ne_bytes([e[4], e[5], e[6], e[7]]));
                            }
                        }
                    }
                    Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => {}
                    _ => {
                        // unplugged, with whatever was held on it
                        if all.remove(name).is_some_and(|d| d.keys) && ear.chord.reset() {
                            ear.tell(Say::Finish);
                        }
                    }
                }
            }
        }
    }
}
