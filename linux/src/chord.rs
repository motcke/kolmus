//! What the shortcut does, key by key. No keyboard here, so it is tested anywhere; x11.rs and bin/kolmus-keys.rs feed it.
//!
//! Keys are only watched on Linux, and not taken. Some of the ways that the text goes in (hands.rs) also keep the key that
//! ends a dictation from the program in front; the others take back what it typed.

use std::mem::replace;

// keys are by their numbers in the kernel, and those of X11 are 8 more
pub const CTRL: &[u16] = &[29, 97];
pub const ALT: &[u16] = &[56, 100];
pub const SUPER: &[u16] = &[125, 126];
const SHIFT: &[u16] = &[42, 54];
pub const SPACE: u16 = 57;
pub const ESC: u16 = 1;
/// Caps Lock, Num Lock, Scroll Lock, Fn, and the keys for the sound and the light: they change nothing by themselves.
const NOTHING: &[u16] = &[58, 69, 70, 113, 114, 115, 224, 225, 248, 464];

/// The shortcuts to choose from: a name for the settings file, one for people, and the keys.
pub const CHOICES: [(&str, &str, &[&[u16]]); 3] = [("ctrl+super", "Ctrl+Super", &[CTRL, SUPER]), ("alt+super", "Alt+Super", &[ALT, SUPER]), ("ctrl+alt", "Ctrl+Alt", &[CTRL, ALT])];
#[allow(dead_code)] // not in kolmus-keys
pub const NAMES: [&str; 3] = [CHOICES[0].0, CHOICES[1].0, CHOICES[2].0];

/// The same as in core/src/dictation.rs, which kolmus-keys does without.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Say {
    Start,
    Free,
    Finish,
    /// The same, by a key that types something.
    FinishLetter,
    /// The same, by a key that does something else, such as Enter or an arrow.
    FinishOther,
    Cancel,
    Touched,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Mode {
    Idle,
    /// Held, and talking.
    Hold,
    /// Talking without holding.
    Free,
    /// Talked, or it was another shortcut; the keys are still on their way up.
    Rest,
}

pub struct Chord {
    want: &'static [&'static [u16]],
    /// Of Ctrl, Alt, Super and Shift, those that are down.
    down: Vec<u16>,
    mode: Mode,
}

/// Keys that other keys are held with.
pub fn holds(key: u16) -> bool {
    [CTRL, ALT, SUPER, SHIFT].iter().any(|g| g.contains(&key))
}

/// Keys that type one character. 55 and 71 to 83 are on the number pad.
fn letter(key: u16) -> bool {
    matches!(key, 2..=13 | 16..=27 | 30..=41 | 43..=53 | 55 | SPACE | 71..=83 | 86)
}

pub fn nothing(key: u16) -> bool {
    NOTHING.contains(&key)
}

impl Chord {
    pub fn new(want: &'static [&'static [u16]]) -> Chord {
        Chord { want, down: Vec::new(), mode: Mode::Idle }
    }

    fn all(&self) -> bool {
        self.want.iter().all(|g| self.down.iter().any(|k| g.contains(k)))
    }
    fn others(&self) -> bool {
        self.down.iter().any(|k| !self.want.iter().any(|g| g.contains(k)))
    }

    /// A key went down or up; one that is held and repeats is not told of. `typed`: text already went into the field.
    pub fn key(&mut self, key: u16, down: bool, typed: bool) -> Option<Say> {
        if nothing(key) {
            return None;
        }
        if holds(key) {
            let was = self.all();
            self.down.retain(|k| *k != key);
            if down {
                self.down.push(key);
            }
            return self.held(was, self.all());
        }
        if !down {
            return None;
        }
        let rest = if self.all() { Mode::Rest } else { Mode::Idle };
        let (mode, say) = match (self.mode, key) {
            (Mode::Hold, SPACE) => (Mode::Free, Some(Say::Free)),
            (Mode::Hold | Mode::Free, ESC) => (rest, Some(Say::Cancel)),
            // any key ends it. With other keys held it is a shortcut of another program
            (Mode::Free, _) if rest == Mode::Rest || self.down.iter().all(|k| SHIFT.contains(k)) => (rest, Some(if letter(key) { Say::FinishLetter } else { Say::FinishOther })),
            (Mode::Hold, _) if typed => (Mode::Hold, None), // a slip of the hand
            (Mode::Hold, _) => (Mode::Rest, Some(Say::Cancel)), // another shortcut after all
            (m, _) => (m, Some(Say::Touched)),
        };
        self.mode = mode;
        say
    }

    fn held(&mut self, was: bool, is: bool) -> Option<Say> {
        let (mode, say) = match self.mode {
            // only when the last key of it goes down, with nothing else held
            Mode::Idle if is && !was && !self.others() => (Mode::Hold, Some(Say::Start)),
            Mode::Hold if !is => (Mode::Idle, Some(Say::Finish)),
            Mode::Free if is && !was => (Mode::Rest, Some(Say::Finish)),
            Mode::Rest if !is => (Mode::Idle, None),
            m => (m, None),
        };
        self.mode = mode;
        say
    }

    /// The dictation ended by itself, and the keys may still be down.
    pub fn over(&mut self) {
        if matches!(self.mode, Mode::Hold | Mode::Free) {
            self.mode = if self.all() { Mode::Rest } else { Mode::Idle };
        }
    }

    /// A keyboard is gone, with whatever was held on it. True if it was in the middle of a dictation.
    #[allow(dead_code)] // only in kolmus-keys
    pub fn reset(&mut self) -> bool {
        self.down.clear();
        matches!(replace(&mut self.mode, Mode::Idle), Mode::Hold | Mode::Free)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: u16 = 30;

    /// +key goes down, -key goes up.
    fn say(c: &mut Chord, keys: &[i32], typed: bool) -> Vec<Say> {
        keys.iter().filter_map(|k| c.key(k.unsigned_abs() as u16, *k > 0, typed)).collect()
    }
    fn new() -> Chord {
        Chord::new(CHOICES[0].2)
    }

    #[test]
    fn hold_and_talk() {
        for (a, b) in [(29, 125), (125, 29), (97, 126)] {
            let mut c = new();
            assert_eq!(say(&mut c, &[a, b, -b], false), [Say::Start, Say::Finish]);
            assert_eq!(say(&mut c, &[b, -a, -b], false), [Say::Start, Say::Finish], "again, without letting go of both");
        }
    }

    #[test]
    fn not_with_other_keys() {
        assert_eq!(say(&mut new(), &[42, 29, 125, -42, -125, -29], false), []);
        assert_eq!(say(&mut new(), &[29, 56, -56, -29, 125, -125], false), []);
        assert_eq!(say(&mut new(), &[58, -58, 115, -115], false), [], "Caps Lock and the volume");
    }

    #[test]
    fn free() {
        let mut c = new();
        assert_eq!(say(&mut c, &[29, 125, 57, -57, -125, -29], false), [Say::Start, Say::Free]);
        assert_eq!(say(&mut c, &[56, 15, -15, -56], true), [Say::Touched], "Alt+Tab");
        assert_eq!(say(&mut c, &[A as i32, -(A as i32)], true), [Say::FinishLetter]);
        assert_eq!(say(&mut c, &[A as i32], true), [Say::Touched]);
        // or the shortcut again
        say(&mut c, &[29, 125, 57, -57, -125, -29], false);
        assert_eq!(say(&mut c, &[125, 29, -29, -125], false), [Say::Finish]);
        assert_eq!(say(&mut c, &[125, 29], false), [Say::Start]);
        assert_eq!(say(&mut c, &[57, -57, -125, -29, 28], false), [Say::Free, Say::FinishOther], "Enter");
    }

    #[test]
    fn cancel_and_other_shortcuts() {
        let mut c = new();
        assert_eq!(say(&mut c, &[29, 125, 1, -1, -125, -29], true), [Say::Start, Say::Cancel]);
        assert_eq!(say(&mut c, &[1, -1], false), [Say::Touched], "Esc means something only while talking");
        // Ctrl+Super+Left, before anything was written, and in the middle of a dictation
        assert_eq!(say(&mut c, &[29, 125, 105, -105, -125, -29], false), [Say::Start, Say::Cancel]);
        assert_eq!(say(&mut c, &[29, 125, 105, -105, -125, -29], true), [Say::Start, Say::Finish]);
    }

    #[test]
    fn over() {
        let mut c = new();
        say(&mut c, &[29, 125, 57, -57, -125, -29], false);
        c.over();
        assert_eq!(say(&mut c, &[A as i32, -(A as i32), 29, 125], false), [Say::Touched, Say::Start], "without holding");
        c.over();
        assert_eq!(say(&mut c, &[-125, -29, 29, 125], false), [Say::Start], "and while holding");
    }

    #[test]
    fn reset() {
        let mut c = new();
        say(&mut c, &[29, 125], false);
        assert!(c.reset() && !c.reset());
        assert_eq!(say(&mut c, &[-125, -29, 29, 125], false), [Say::Start]);
    }
}
