//! Settings, the dictionary and the last dictations: three plain text files in %APPDATA%\Kolmus.

use crate::{chord, lang};
use std::fs;
use std::path::PathBuf;

const KEEP: usize = 20;

pub struct Prefs {
    /// All languages, in the user's order.
    pub order: Vec<&'static str>,
    pub on: Vec<&'static str>,
    choice: String,
    /// Index in chord::CHOICES.
    pub shortcut: usize,
    pub fillers: bool,
    pub commands: bool,
    pub history: bool,
    pub dictionary: String,
    pub recent: Vec<String>,
    /// How many dictations there were since Space was used to go on without holding, and whether it ever was.
    count: u32,
    knows_space: bool,
    /// There were no settings yet.
    pub first: bool,
}

pub fn folder() -> PathBuf {
    let base = std::env::var_os("KOLMUS_HOME").or_else(|| std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join("Kolmus").into()));
    PathBuf::from(base.unwrap_or_else(|| "Kolmus".into()))
}

/// First to a file beside it, so that a crash in the middle loses nothing.
fn write(name: &str, text: &str) {
    let (dir, part) = (folder(), folder().join(format!("{name}.part")));
    let _ = fs::create_dir_all(&dir).and_then(|_| fs::write(&part, text)).and_then(|_| fs::rename(&part, dir.join(name)));
}

impl Prefs {
    pub fn load() -> Prefs {
        let read = |name: &str| fs::read_to_string(folder().join(name)).map(|s| s.trim_start_matches('\u{feff}').to_string());
        let settings = read("settings.txt");
        let get = |key: &str| settings.as_deref().unwrap_or("").lines().find_map(|l| l.split_once('=').filter(|(k, _)| *k == key).map(|(_, v)| v.to_string()));
        let yes = |key: &str| get(key).is_none_or(|v| v != "no");
        let mut order = lang::split(&get("order").unwrap_or_default());
        order.extend(lang::ALL.iter().filter(|l| !order.contains(l)).copied().collect::<Vec<_>>());
        let name = get("shortcut").unwrap_or_default();
        Prefs {
            order,
            on: lang::split(&get("languages").unwrap_or("he,en".into())),
            choice: get("choice").unwrap_or_default(),
            shortcut: chord::CHOICES.iter().position(|c| c.0 == name).unwrap_or(0),
            fillers: yes("fillers"),
            commands: yes("commands"),
            history: yes("history"),
            dictionary: read("dictionary.txt").unwrap_or_default().replace("\r\n", "\n"),
            recent: read("recent.txt").unwrap_or_default().lines().map(|l| l.replace('\u{b}', "\n")).collect(),
            count: get("count").and_then(|c| c.parse().ok()).unwrap_or(0),
            knows_space: get("knows_space").is_some_and(|v| v == "yes"),
            first: settings.is_err(),
        }
    }

    pub fn save(&self) {
        let yes = |b: bool| if b { "yes" } else { "no" };
        let s = [
            ("order", self.order.join(",")),
            ("languages", self.on.join(",")),
            ("choice", self.choice.clone()),
            ("shortcut", chord::CHOICES[self.shortcut].0.into()),
            ("fillers", yes(self.fillers).into()),
            ("commands", yes(self.commands).into()),
            ("history", yes(self.history).into()),
            ("count", self.count.to_string()),
            ("knows_space", yes(self.knows_space).into()),
        ];
        write("settings.txt", &s.iter().map(|(k, v)| format!("{k}={v}\n")).collect::<String>());
    }

    pub fn save_dictionary(&self) {
        write("dictionary.txt", &self.dictionary);
    }

    pub fn move_language(&mut self, code: &str, by: isize) {
        let Some(at) = self.order.iter().position(|l| *l == code) else { return };
        let Some(to) = at.checked_add_signed(by).filter(|t| *t < self.order.len()) else { return };
        self.order.swap(at, to);
    }

    /// The choices in the menu, in the user's order.
    pub fn circle(&self) -> Vec<String> {
        let on: Vec<&'static str> = self.order.iter().filter(|l| self.on.contains(l)).copied().collect();
        lang::circle(&self.order, &on)
    }
    /// The choice for the next dictation: the first of the circle, until another is chosen.
    pub fn choice(&self) -> String {
        let c = self.circle();
        c.iter().find(|x| **x == self.choice).unwrap_or(&c[0]).clone()
    }
    pub fn choose(&mut self, choice: &str) {
        self.choice = choice.into();
    }

    /// Whether to tell that Space goes on without holding: in the first dictations, and then once in 20. Who uses it
    /// remembers it, and is only told again after 20 dictations without it.
    pub fn tell_of_space(&self) -> bool {
        if self.knows_space { self.count > 0 && self.count.is_multiple_of(20) } else { self.count < 10 || self.count.is_multiple_of(20) }
    }

    /// `free`: it went on without holding.
    pub fn remember(&mut self, text: &str, free: bool) {
        self.knows_space |= free;
        self.count = if free { 0 } else { self.count.saturating_add(1) };
        self.save();
        if self.history {
            self.recent.insert(0, text.into());
            self.recent.truncate(KEEP);
        }
        self.save_recent();
    }
    pub fn save_recent(&mut self) {
        if !self.history {
            self.recent.clear();
        }
        // a dictation may hold new lines, and the file has one in each line
        write("recent.txt", &self.recent.iter().map(|t| t.replace('\n', "\u{b}") + "\n").collect::<String>());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_and_loaded() {
        let dir = std::env::temp_dir().join(format!("kolmus-{}", std::process::id()));
        // SAFETY: the only test that touches the environment
        unsafe { std::env::set_var("KOLMUS_HOME", &dir) };
        let mut p = Prefs::load();
        assert!(p.first && p.fillers && p.choice() == "he,en" && p.circle() == ["he,en", "he", "en"]);
        p.move_language("en", -1);
        p.move_language("en", -1);
        p.choose("he");
        p.shortcut = 2;
        p.commands = false;
        p.dictionary = "כרישים\nא = ב".into();
        p.remember("שורה\nועוד", false);
        p.save();
        p.save_dictionary();
        let mut q = Prefs::load();
        assert_eq!(q.count, 1);
        let told = |knows_space| (0..61).filter(|n| Prefs { count: *n, knows_space, ..Prefs::load() }.tell_of_space()).collect::<Vec<u32>>();
        assert_eq!((told(false), told(true)), (vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 20, 40, 60], vec![20, 40, 60]));
        assert!(!q.first && !q.commands && q.fillers && q.shortcut == 2 && q.choice() == "he" && q.dictionary == p.dictionary);
        assert_eq!((q.circle(), q.recent.clone()), (vec!["en,he".to_string(), "en".into(), "he".into()], vec!["שורה\nועוד".to_string()]));
        q.on.clear();
        assert_eq!((q.circle(), q.choice()), (vec!["en,he,ru,uk".to_string()], "en,he,ru,uk".to_string()));
        q.history = false;
        q.remember("סוד", true);
        assert!(Prefs::load().knows_space && q.count == 0);
        assert!(Prefs::load().recent.is_empty());
        let _ = fs::remove_dir_all(dir);
    }
}
