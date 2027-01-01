//! What the shortcut does, key by key. No Mac here, so it is tested anywhere; keys.rs feeds it.
//!
//! Simpler than on Windows: here every key that is sent says by itself which keys are held with it, so text can go in
//! while the shortcut is down.

use kolmus_core::dictation::Say;

pub const CTRL: u8 = 1;
pub const OPTION: u8 = 2;
pub const COMMAND: u8 = 4;
pub const FN: u8 = 8;
pub const SHIFT: u8 = 16;

const SPACE: u16 = 49;
const ESC: u16 = 53;

/// The shortcuts to choose from: a name for the settings file, one for people, and what is held.
pub const CHOICES: [(&str, &str, u8); 3] = [("ctrl+command", "Control+Command", CTRL | COMMAND), ("ctrl+option", "Control+Option", CTRL | OPTION), ("fn", "fn", FN)];
pub const NAMES: [&str; 3] = [CHOICES[0].0, CHOICES[1].0, CHOICES[2].0];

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
    want: u8,
    now: u8,
    mode: Mode,
    /// A key that was an order to us. Held down, the keyboard repeats it, and that is not another order.
    order: Option<u16>,
}

impl Chord {
    pub fn new(want: u8) -> Chord {
        Chord { want, now: 0, mode: Mode::Idle, order: None }
    }

    /// The keys that are held changed.
    pub fn held(&mut self, now: u8) -> Option<Say> {
        let before = std::mem::replace(&mut self.now, now);
        let (was, is) = (before & self.want == self.want, now & self.want == self.want);
        match self.mode {
            // only when the last key of it goes down, with nothing else held
            Mode::Idle if is && !was && now == self.want => {
                self.mode = Mode::Hold;
                Some(Say::Start)
            }
            Mode::Hold if !is => {
                self.mode = Mode::Idle;
                Some(Say::Finish)
            }
            Mode::Free if is && !was => {
                self.mode = Mode::Rest;
                Some(Say::Finish)
            }
            Mode::Rest if !is => {
                self.mode = Mode::Idle;
                None
            }
            _ => None,
        }
    }

    /// Another key. `typed`: text already went into the field. Tells whether to keep it from everyone else.
    pub fn key(&mut self, key: u16, down: bool, typed: bool) -> (bool, Option<Say>) {
        if self.order == Some(key) {
            if !down {
                self.order = None;
            }
            return (true, None);
        }
        if !down {
            return (false, None);
        }
        let rest = if self.now & self.want == self.want { Mode::Rest } else { Mode::Idle };
        let (mode, answer) = match (self.mode, key) {
            (Mode::Hold, SPACE) => (Mode::Free, (true, Some(Say::Free))),
            (Mode::Hold | Mode::Free, ESC) => (rest, (true, Some(Say::Cancel))),
            // any key ends it, and is not typed. With other keys held it is a shortcut of another program
            (Mode::Free, _) if self.now & !SHIFT == 0 || rest == Mode::Rest => (rest, (true, Some(Say::Finish))),
            (Mode::Hold, _) if typed => (Mode::Hold, (true, None)), // a slip of the hand
            (Mode::Hold, _) => (Mode::Rest, (false, Some(Say::Cancel))), // another shortcut after all
            (m, _) => (m, (false, Some(Say::Touched))),
        };
        self.mode = mode;
        if answer.0 {
            self.order = Some(key);
        }
        answer
    }

    /// The dictation ended by itself, and the keys may still be down.
    pub fn over(&mut self) {
        if matches!(self.mode, Mode::Hold | Mode::Free) {
            self.mode = if self.now & self.want == self.want { Mode::Rest } else { Mode::Idle };
        }
    }

    /// The keyboard went elsewhere, as when the screen is locked. True if it was in the middle of a dictation.
    pub fn reset(&mut self) -> bool {
        let talking = matches!(self.mode, Mode::Hold | Mode::Free);
        *self = Chord::new(self.want);
        talking
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOTH: u8 = CTRL | COMMAND;
    const A: u16 = 0;

    fn new() -> Chord {
        Chord::new(CHOICES[0].2)
    }

    #[test]
    fn hold_and_talk() {
        for first in [CTRL, COMMAND] {
            let mut c = new();
            assert_eq!(c.held(first), None);
            assert_eq!(c.held(BOTH), Some(Say::Start));
            assert_eq!(c.held(first), Some(Say::Finish));
            assert_eq!(c.held(BOTH), Some(Say::Start), "again, without letting go of both");
            assert_eq!(c.held(0), Some(Say::Finish));
        }
    }

    #[test]
    fn not_with_other_keys() {
        let mut c = new();
        assert_eq!((c.held(BOTH | SHIFT), c.held(BOTH), c.held(0)), (None, None, None));
        assert_eq!((c.held(CTRL), c.held(CTRL | OPTION), c.held(CTRL)), (None, None, None));
    }

    #[test]
    fn free() {
        let mut c = new();
        c.held(BOTH);
        assert_eq!(c.key(SPACE, true, false), (true, Some(Say::Free)));
        assert_eq!(c.key(SPACE, true, false), (true, None), "held a moment too long");
        assert_eq!(c.key(SPACE, false, false), (true, None));
        assert_eq!((c.held(CTRL), c.held(0)), (None, None));
        // a shortcut of another program
        c.held(COMMAND);
        assert_eq!(c.key(A, true, true), (false, Some(Say::Touched)));
        c.key(A, false, true);
        c.held(0);
        // any key ends it, and is not typed
        assert_eq!(c.key(A, true, true), (true, Some(Say::Finish)));
        assert_eq!((c.key(A, true, true), c.key(A, false, true)), ((true, None), (true, None)));
        assert_eq!(c.key(A, true, true), (false, Some(Say::Touched)));
        // or the shortcut again
        c.held(BOTH);
        c.key(SPACE, true, false);
        c.key(SPACE, false, false);
        c.held(0);
        assert_eq!((c.held(COMMAND), c.held(BOTH), c.held(CTRL), c.held(0)), (None, Some(Say::Finish), None, None));
        assert_eq!((c.held(CTRL), c.held(BOTH)), (None, Some(Say::Start)));
    }

    #[test]
    fn cancel_and_other_shortcuts() {
        let mut c = new();
        c.held(BOTH);
        assert_eq!(c.key(ESC, true, true), (true, Some(Say::Cancel)));
        assert_eq!((c.key(ESC, false, true), c.held(CTRL), c.held(0)), ((true, None), None, None));
        assert_eq!(c.key(ESC, true, false), (false, Some(Say::Touched)), "Esc is only taken while talking");
        c.key(ESC, false, false);
        // Control+Command+F, before anything was written
        c.held(BOTH);
        assert_eq!(c.key(3, true, false), (false, Some(Say::Cancel)));
        assert_eq!((c.key(3, false, false), c.held(0)), ((false, None), None));
        // and in the middle of a dictation
        c.held(BOTH);
        assert_eq!(c.key(3, true, true), (true, None));
        assert_eq!(c.held(0), Some(Say::Finish));
    }

    #[test]
    fn over() {
        let mut c = new();
        // while talking without holding: the next key is the user's, and the shortcut starts again
        c.held(BOTH);
        c.key(SPACE, true, false);
        c.key(SPACE, false, false);
        c.held(0);
        c.over();
        assert_eq!(c.key(A, true, false), (false, Some(Say::Touched)));
        c.key(A, false, false);
        assert_eq!(c.held(BOTH), Some(Say::Start));
        // and while holding
        c.over();
        assert_eq!((c.held(CTRL), c.held(0), c.held(BOTH)), (None, None, Some(Say::Start)));
    }

    #[test]
    fn reset() {
        let mut c = new();
        c.held(BOTH);
        assert!(c.reset() && !c.reset());
        assert_eq!(c.held(0), None);
    }
}
