//! What the shortcut does, key by key. No Windows here, so it is tested anywhere; keys.rs feeds it.
//!
//! Text is typed while the shortcut is still held, and Ctrl+Backspace or Win+a letter would be a disaster. So once the
//! shortcut is down, the keys of it are taken back from Windows: it is told they are up, and hears no more of them
//! until they really are.

use kolmus_core::dictation::Say;

pub const CTRL: &[u16] = &[0xA2, 0xA3, 0x11];
pub const WIN: &[u16] = &[0x5B, 0x5C];
pub const ALT: &[u16] = &[0xA4, 0xA5, 0x12];
pub const F9: &[u16] = &[0x78];
const SPACE: u16 = 0x20;
const ESC: u16 = 0x1B;
/// A key nobody has. Win or Alt that goes up right after it opens no menu.
const NOTHING: u16 = 0xE8;

/// The shortcuts to choose from: a name for the settings file, one for people, and the keys.
pub const CHOICES: [(&str, &str, &[&[u16]]); 3] = [("ctrl+win", "Ctrl+Win", &[CTRL, WIN]), ("alt+win", "Alt+Win", &[ALT, WIN]), ("f9", "F9", &[F9])];
pub const NAMES: [&str; 3] = [CHOICES[0].0, CHOICES[1].0, CHOICES[2].0];

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Idle,
    /// Held, and talking.
    Hold,
    /// Talking without holding.
    Free,
    /// Talked; the keys are still on their way up.
    Rest,
}

#[derive(Default)]
pub struct Answer {
    /// Keep this event from everyone else.
    pub swallow: bool,
    /// Keys to send: (key, down).
    pub send: Vec<(u16, bool)>,
    pub say: Option<Say>,
}

pub struct Chord {
    keys: &'static [&'static [u16]],
    mode: Mode,
    /// Keys of the shortcut that are down, and whether Windows knows.
    down: Vec<(u16, bool)>,
    /// A key that was an order to us. Held down, the keyboard repeats it, and that is not another order.
    order: Option<u16>,
}

impl Chord {
    pub fn new(keys: &'static [&'static [u16]]) -> Chord {
        Chord { keys, mode: Mode::Idle, down: Vec::new(), order: None }
    }

    fn mine(&self, key: u16) -> bool {
        self.keys.iter().any(|g| g.contains(&key))
    }
    fn complete(&self) -> bool {
        self.keys.iter().all(|g| self.down.iter().any(|(k, _)| g.contains(k)))
    }

    /// `typed`: text already went into the field. `held`: whether Windows thinks a key is down.
    pub fn key(&mut self, key: u16, down: bool, typed: bool, held: impl Fn(u16) -> bool) -> Answer {
        let mut a = Answer::default();
        if !self.mine(key) {
            if self.order == Some(key) {
                a.swallow = true;
                if !down {
                    self.order = None;
                }
            } else if down {
                let shortcut = [CTRL, ALT, WIN].iter().any(|g| g.iter().any(|k| held(*k)));
                self.other(key, typed, shortcut, &mut a);
                if a.swallow && a.send.is_empty() {
                    self.order = Some(key);
                }
            }
            return a;
        }
        let known = self.down.iter().position(|(k, _)| *k == key);
        if !down {
            if let Some(i) = known {
                a.swallow = !self.down.remove(i).1;
            }
            match self.mode {
                Mode::Hold => {
                    self.mode = Mode::Rest;
                    a.say = Some(Say::Finish);
                }
                Mode::Rest if self.down.is_empty() => self.mode = Mode::Idle,
                _ => {}
            }
            if self.down.is_empty() && self.mode == Mode::Rest {
                self.mode = Mode::Idle;
            }
            return a;
        }
        if let Some(i) = known {
            a.swallow = !self.down[i].1; // held: the keyboard repeats it
            return a;
        }
        // a key whose way up went unseen (a locked screen, an administrator's window) is not down any more
        self.down.retain(|(k, seen)| !seen || held(*k));
        self.down.push((key, true));
        if !self.complete() {
            if !self.down.iter().all(|(_, seen)| *seen) {
                self.down.last_mut().unwrap().1 = false;
                a.swallow = true;
            }
            return a;
        }
        a.swallow = true;
        self.down.last_mut().unwrap().1 = false;
        let seen: Vec<u16> = self.down.iter().filter(|(_, seen)| *seen).map(|(k, _)| *k).collect();
        if !seen.is_empty() {
            a.send.extend([(NOTHING, true), (NOTHING, false)]);
            a.send.extend(seen.iter().map(|k| (*k, false)));
        }
        self.down.iter_mut().for_each(|k| k.1 = false);
        (self.mode, a.say) = if self.mode == Mode::Free { (Mode::Rest, Some(Say::Finish)) } else { (Mode::Hold, Some(Say::Start)) };
        a
    }

    /// `shortcut`: with Ctrl, Alt or Win, and so meant for another program.
    fn other(&mut self, key: u16, typed: bool, shortcut: bool, a: &mut Answer) {
        match (self.mode, key) {
            (Mode::Hold, SPACE) => {
                self.mode = Mode::Free;
                (a.swallow, a.say) = (true, Some(Say::Free));
            }
            (Mode::Hold | Mode::Free, ESC) => {
                self.mode = if self.down.is_empty() { Mode::Idle } else { Mode::Rest };
                (a.swallow, a.say) = (true, Some(Say::Cancel));
            }
            // any key ends it, and is not typed. Alt alone is the start of a shortcut, such as Alt+Tab
            (Mode::Free, _) if !shortcut && !ALT.contains(&key) && !WIN.contains(&key) && !CTRL.contains(&key) => {
                self.mode = if self.down.is_empty() { Mode::Idle } else { Mode::Rest };
                (a.swallow, a.say) = (true, Some(Say::Finish));
            }
            (Mode::Hold, _) if typed => a.swallow = true, // a slip of the hand
            (Mode::Hold, _) => {
                // another shortcut after all, such as Ctrl+Win+arrow
                a.say = Some(Say::Cancel);
                self.give_back(key, a);
            }
            (Mode::Rest, _) => {
                a.say = Some(Say::Touched);
                self.give_back(key, a);
            }
            (Mode::Idle | Mode::Free, _) => a.say = Some(Say::Touched),
        }
    }

    /// Windows hears of the keys that are down after all, and then of this one.
    fn give_back(&mut self, key: u16, a: &mut Answer) {
        self.mode = Mode::Idle;
        a.swallow = true;
        for k in self.down.iter_mut().filter(|k| !k.1) {
            k.1 = true;
            a.send.push((k.0, true));
        }
        a.send.push((key, true));
    }

    /// The dictation ended by itself, and the keys may still be down.
    pub fn over(&mut self) {
        if matches!(self.mode, Mode::Hold | Mode::Free) {
            self.mode = if self.down.is_empty() { Mode::Idle } else { Mode::Rest };
        }
    }

    /// The keyboard went elsewhere, as when the screen is locked. True if it was in the middle of a dictation.
    pub fn reset(&mut self) -> bool {
        let talking = matches!(self.mode, Mode::Hold | Mode::Free);
        self.mode = Mode::Idle;
        self.down.clear();
        self.order = None;
        talking
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    const C: u16 = 0xA2;
    const W: u16 = 0x5B;
    const A: u16 = 0x41;

    /// A keyboard in front of the shortcut, and what Windows makes of it.
    struct Pc {
        chord: Chord,
        down: BTreeSet<u16>,
        said: Vec<Say>,
        /// What programs saw, with the keys that were down for them.
        saw: Vec<(u16, Vec<u16>)>,
        typed: bool,
    }
    impl Pc {
        fn new(keys: &'static [&'static [u16]]) -> Pc {
            Pc { chord: Chord::new(keys), down: BTreeSet::new(), said: vec![], saw: vec![], typed: false }
        }
        fn reach(&mut self, k: u16, down: bool) {
            if down {
                self.saw.push((k, self.down.iter().copied().collect()));
                self.down.insert(k);
            } else {
                self.down.remove(&k);
            }
        }
        fn key(&mut self, k: u16, down: bool) -> &mut Pc {
            let held = self.down.clone();
            let a = self.chord.key(k, down, self.typed, |k| held.contains(&k));
            if !a.swallow {
                self.reach(k, down);
            }
            for (k, d) in a.send {
                self.reach(k, d);
            }
            self.said.extend(a.say);
            self
        }
    }

    #[test]
    fn hold_and_talk() {
        for (first, second) in [(C, W), (W, C)] {
            for up in [[first, second], [second, first]] {
                let mut p = Pc::new(CHOICES[0].2);
                p.key(first, true).key(first, true).key(second, true).key(second, true).key(second, true);
                assert!(p.down.is_empty(), "nothing is held while text goes in");
                assert_eq!(p.said, [Say::Start]);
                p.key(up[0], false);
                assert_eq!(p.said, [Say::Start, Say::Finish]);
                p.key(up[0], false).key(up[1], true).key(up[1], false);
                assert_eq!(p.said, [Say::Start, Say::Finish]);
                assert!(p.down.is_empty() && p.chord.down.is_empty());
                assert!(first != W || p.saw.contains(&(NOTHING, vec![W])), "or the Start menu opens");
                // and once more
                p.key(first, true).key(second, true);
                assert_eq!(p.said, [Say::Start, Say::Finish, Say::Start]);
            }
        }
    }

    #[test]
    fn again_without_letting_go_of_both() {
        let mut p = Pc::new(CHOICES[0].2);
        p.key(C, true).key(W, true).key(W, false).key(W, true);
        assert_eq!(p.said, [Say::Start, Say::Finish, Say::Start]);
        assert!(p.down.is_empty());
    }

    #[test]
    fn free() {
        let mut p = Pc::new(CHOICES[0].2);
        p.key(C, true).key(W, true).key(SPACE, true).key(SPACE, false).key(W, false).key(C, false);
        assert_eq!(p.said, [Say::Start, Say::Free]);
        assert!(!p.saw.iter().any(|s| s.0 == SPACE));
        p.key(C, true).key(W, true).key(W, false).key(C, false);
        assert_eq!(p.said, [Say::Start, Say::Free, Say::Finish]);
        p.key(C, true).key(W, true);
        assert_eq!(p.said.last(), Some(&Say::Start));
    }

    #[test]
    fn any_key_ends_the_free_mode() {
        for key in [SPACE, A, 0x0D] {
            let mut p = Pc::new(CHOICES[0].2);
            // Space held a moment too long is not the key that ends it
            p.key(C, true).key(W, true).key(SPACE, true).key(SPACE, true).key(SPACE, true).key(SPACE, false).key(W, false).key(C, false);
            assert_eq!(p.said, [Say::Start, Say::Free]);
            p.key(key, true).key(key, true).key(key, true).key(key, false);
            assert_eq!(p.said, [Say::Start, Say::Free, Say::Finish]);
            assert!(!p.saw.iter().any(|s| s.0 == key), "and it is not typed");
            p.key(key, true);
            assert_eq!(p.saw.last(), Some(&(key, vec![])), "the next one is");
        }
        // shortcuts of other programs go on, and so does the dictation
        const ALT_LEFT: u16 = 0xA4;
        const TAB: u16 = 0x09;
        let mut p = Pc::new(CHOICES[0].2);
        p.key(C, true).key(W, true).key(SPACE, true).key(SPACE, false).key(W, false).key(C, false);
        p.key(ALT_LEFT, true).key(TAB, true).key(TAB, false).key(ALT_LEFT, false).key(C, true).key(A, true).key(A, false).key(C, false);
        assert!(p.saw.contains(&(TAB, vec![ALT_LEFT])) && p.saw.contains(&(A, vec![C])) && !p.said.contains(&Say::Finish));
        p.key(ESC, true).key(ESC, true).key(ESC, false);
        assert_eq!(p.said.last(), Some(&Say::Cancel));
        assert!(!p.saw.iter().any(|s| s.0 == ESC));
    }

    #[test]
    fn cancel() {
        let mut p = Pc::new(CHOICES[0].2);
        p.key(C, true).key(W, true).key(ESC, true).key(ESC, false).key(C, false).key(W, false);
        assert_eq!(p.said, [Say::Start, Say::Cancel]);
        assert!(p.down.is_empty() && !p.saw.iter().any(|s| s.0 == ESC));
        p.key(ESC, true);
        assert_eq!(p.saw.last(), Some(&(ESC, vec![])), "Esc is only taken while talking");
    }

    #[test]
    fn other_shortcuts_still_work() {
        const RIGHT: u16 = 0x27;
        for (first, second) in [(C, W), (W, C)] {
            let mut p = Pc::new(CHOICES[0].2);
            p.key(first, true).key(second, true).key(RIGHT, true);
            assert_eq!(p.saw.last(), Some(&(RIGHT, vec![W, C])));
            assert_eq!(p.said, [Say::Start, Say::Cancel]);
            p.key(RIGHT, false).key(RIGHT, true);
            assert_eq!(p.saw.last(), Some(&(RIGHT, vec![W, C])));
            p.key(RIGHT, false).key(second, false).key(first, false);
            assert!(p.down.is_empty() && p.chord.down.is_empty());
        }
        // a slip of the hand in the middle of a dictation does nothing
        let mut p = Pc::new(CHOICES[0].2);
        p.key(C, true).key(W, true).typed = true;
        p.key(A, true).key(A, false);
        assert!(!p.saw.iter().any(|s| s.0 == A));
        // Ctrl+C with Ctrl still down from the shortcut
        p.key(W, false).key(A, true);
        assert_eq!(p.saw.last(), Some(&(A, vec![C])));
    }

    #[test]
    fn lost_keys() {
        // Win went up where nobody saw it
        let mut p = Pc::new(CHOICES[0].2);
        p.key(W, true);
        p.down.clear();
        p.key(C, true);
        assert_eq!(p.said, []);
        assert_eq!(p.down.iter().copied().collect::<Vec<_>>(), [C]);
        // the screen was locked in the middle
        p.key(W, true);
        assert!(p.chord.reset());
        p.key(W, false).key(C, false).key(C, true);
        assert_eq!(p.said, [Say::Start]);
    }

    #[test]
    fn over() {
        // without holding: the next key is the user's
        let mut p = Pc::new(CHOICES[0].2);
        p.key(C, true).key(W, true).key(SPACE, true).key(SPACE, false).key(W, false).key(C, false);
        p.chord.over();
        p.key(A, true).key(A, false);
        assert!(p.saw.iter().any(|s| *s == (A, vec![])));
        p.key(C, true).key(W, true);
        assert_eq!(p.said, [Say::Start, Say::Free, Say::Touched, Say::Start]);
        // and while holding
        p.chord.over();
        p.key(W, false).key(C, false);
        assert!(p.down.is_empty() && p.chord.down.is_empty());
        p.key(C, true).key(W, true);
        assert_eq!(p.said[4..], [Say::Start]);
    }

    #[test]
    fn one_key() {
        const K: u16 = 0x78;
        let mut p = Pc::new(CHOICES[2].2);
        p.key(K, true).key(K, true).key(K, false);
        assert_eq!(p.said, [Say::Start, Say::Finish]);
        assert!(p.saw.is_empty());
    }
}
