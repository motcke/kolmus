//! Settings, the dictionary and the last dictations: three plain text files, in %APPDATA%\Kolmus on Windows, in
//! ~/Library/Application Support/Kolmus on a Mac, and in ~/.local/share/kolmus on Linux.

use crate::ui::{fill, t};
use crate::{lang, pack};
use crate::mic::Device;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

const KEEP: usize = 20;
const TELL_FIRST: u32 = 10;
const TELL_AFTER: u32 = 20;

pub struct Prefs {
    /// All languages, in the user's order.
    pub order: Vec<&'static str>,
    pub on: Vec<&'static str>,
    /// The downloaded languages, each with its file in place.
    pub added: Vec<&'static str>,
    choice: String,
    /// The language of the interface, a code of ui::languages(). Empty: the system's.
    pub interface: String,
    /// Which of the shortcuts that the app offers, and their names in the file.
    pub shortcut: usize,
    shortcuts: &'static [&'static str],
    /// None: the one that the system is set to.
    pub microphone: Option<Device>,
    pub fillers: bool,
    pub commands: bool,
    pub history: bool,
    /// Looking for newer versions. None: not asked yet, and so off.
    pub updates: Option<bool>,
    /// Opening at login was turned on once by itself. From then on it is as the user leaves it.
    at_login: bool,
    /// When it last looked (seconds since 1970), and the newest version it found.
    pub looked: u64,
    pub newest: String,
    pub dictionary: String,
    pub recent: Vec<String>,
    /// Dictations in a row without going on by Space, and without being told of it.
    count: u32,
    /// How many of the first dictations are over: in those it is always told, until Space is used once.
    first_ones: u32,
    /// There were no settings yet.
    pub first: bool,
}

pub fn folder() -> PathBuf {
    let base = std::env::var_os("KOLMUS_HOME").or_else(|| {
        let home = |v, rest| std::env::var_os(v).map(|a| PathBuf::from(a).join(rest).into());
        if cfg!(target_os = "macos") {
            home("HOME", "Library/Application Support/Kolmus")
        } else if cfg!(target_os = "linux") {
            home("XDG_DATA_HOME", "kolmus").or_else(|| home("HOME", ".local/share/kolmus"))
        } else {
            home("APPDATA", "Kolmus")
        }
    });
    PathBuf::from(base.unwrap_or_else(|| "Kolmus".into()))
}

/// First to a file beside it, so that a crash in the middle loses nothing.
fn write(name: &str, text: &str) {
    let (dir, part) = (folder(), folder().join(format!("{name}.part")));
    let _ = fs::create_dir_all(&dir).and_then(|_| private(&part)?.write_all(text.as_bytes())).and_then(|_| fs::rename(&part, dir.join(name)));
}

/// A new file that other users of the computer cannot read. On Windows the folder sees to that.
fn private(path: &Path) -> std::io::Result<fs::File> {
    let _ = fs::remove_file(path); // one that was left behind keeps its old permissions
    let mut new = fs::File::options();
    new.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut new, 0o600);
    new.open(path)
}

impl Prefs {
    pub fn load(shortcuts: &'static [&'static str]) -> Prefs {
        let read = |name: &str| fs::read_to_string(folder().join(name)).map(|s| s.trim_start_matches('\u{feff}').to_string());
        let settings = read("settings.txt");
        let get = |key: &str| settings.as_deref().unwrap_or("").lines().find_map(|l| l.split_once('=').filter(|(k, _)| *k == key).map(|(_, v)| v.to_string()));
        let yes = |key: &str| get(key).is_none_or(|v| v != "no");
        let mut added = lang::split(&get("added").unwrap_or_default());
        added.retain(|l| pack::of(l).is_some_and(|p| p.ready()));
        let order = lang::order(&get("order").unwrap_or_default(), &added);
        let mut on = lang::split(&get("languages").unwrap_or("he,en".into()));
        on.retain(|l| order.contains(l));
        let name = get("shortcut").unwrap_or_default();
        let history = yes("history");
        let recent = if history { read("recent.txt").unwrap_or_default() } else { String::new() };
        Prefs {
            order,
            on,
            added,
            choice: get("choice").unwrap_or_default(),
            interface: get("interface").unwrap_or_default(),
            shortcut: shortcuts.iter().position(|s| *s == name).unwrap_or(0),
            shortcuts,
            microphone: get("microphone").filter(|m| !m.is_empty()).map(|id| Device { id, name: get("microphone_name").unwrap_or_default() }),
            fillers: yes("fillers"),
            commands: yes("commands"),
            history,
            updates: get("updates").map(|v| v == "yes"),
            at_login: get("at_login").is_some(),
            looked: get("looked").and_then(|v| v.parse().ok()).unwrap_or(0),
            newest: get("newest").unwrap_or_default(),
            dictionary: read("dictionary.txt").unwrap_or_default().replace("\r\n", "\n"),
            recent: recent.lines().map(|l| l.replace('\u{b}', "\n")).collect(),
            count: get("count").and_then(|c| c.parse().ok()).unwrap_or(0),
            first_ones: get("first_ones").and_then(|c| c.parse().ok()).unwrap_or(0),
            first: settings.is_err(),
        }
    }

    pub fn save(&self) {
        let yes = |b: bool| if b { "yes" } else { "no" };
        let mut s = vec![
            ("order", self.order.join(",")),
            ("languages", self.on.join(",")),
            ("added", self.added.join(",")),
            ("choice", self.choice.clone()),
            ("shortcut", self.shortcuts[self.shortcut].into()),
            ("fillers", yes(self.fillers).into()),
            ("commands", yes(self.commands).into()),
            ("history", yes(self.history).into()),
            ("count", self.count.to_string()),
            ("first_ones", self.first_ones.to_string()),
        ];
        if self.at_login {
            s.push(("at_login", "set".into()));
        }
        if !self.interface.is_empty() {
            s.push(("interface", self.interface.clone()));
        }
        if let Some(m) = &self.microphone {
            s.extend([("microphone", m.id.clone()), ("microphone_name", m.name.clone())]);
        }
        if let Some(on) = self.updates {
            s.extend([("updates", yes(on).into()), ("looked", self.looked.to_string()), ("newest", self.newest.clone())]);
        }
        write("settings.txt", &s.iter().map(|(k, v)| format!("{k}={v}\n")).collect::<String>());
    }

    /// Whether to turn on opening at login now: once, so that whoever turns it off is not asked again.
    pub fn first_login(&mut self) -> bool {
        let first = !std::mem::replace(&mut self.at_login, true);
        if first {
            self.save();
        }
        first
    }

    pub fn save_dictionary(&self) {
        write("dictionary.txt", &self.dictionary);
    }

    /// Its file came. It is on: the user has just asked for it.
    pub fn add(&mut self, code: &'static str) {
        for l in [&mut self.added, &mut self.order, &mut self.on] {
            if !l.contains(&code) {
                l.push(code);
            }
        }
    }
    /// Its file goes too, when no other language needs it.
    pub fn remove(&mut self, code: &str) {
        for l in [&mut self.added, &mut self.order, &mut self.on] {
            l.retain(|c| *c != code);
        }
        if let Some(p) = pack::of(code).filter(|p| !p.languages.iter().any(|l| self.added.contains(&l.0))) {
            let _ = fs::remove_file(p.path());
        }
    }

    pub fn move_language(&mut self, code: &str, by: isize) {
        let Some(at) = self.order.iter().position(|l| *l == code) else { return };
        let Some(to) = at.checked_add_signed(by).filter(|t| *t < self.order.len()) else { return };
        let l = self.order.remove(at);
        self.order.insert(to, l);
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

    /// What the choice of languages means, in words. `list` goes before each choice of the menu, and `many` stands in place
    /// of both when the list of languages leaves less room: it is at most three lines.
    pub fn means(&self, list: &str, many: &str) -> String {
        let circle = self.circle();
        if circle.len() > 1 && circle.len() <= 3 && self.order.len() == lang::ALL.len() {
            let mut s = list.to_string();
            for (i, c) in circle.iter().enumerate() {
                let text = if i == 0 { "settings.together" } else { "settings.only" };
                s += &format!("\n{}. {}", i + 1, fill(text, &[("languages", &lang::names(c))]));
            }
            s
        } else if circle.len() > 1 {
            many.into()
        } else if circle[0].contains(',') {
            t("settings.detect").into()
        } else {
            fill("settings.one", &[("languages", &lang::names(&circle[0]))])
        }
    }

    /// Whether to tell that Space goes on without holding: in the first dictations, and then after so
    /// many without it.
    pub fn tell_of_space(&self) -> bool {
        self.first_ones < TELL_FIRST || self.count >= TELL_AFTER
    }

    /// `text`: None when it is not to be kept. `free`: it went on without holding.
    pub fn remember(&mut self, text: Option<&str>, free: bool) {
        self.count = if free || self.tell_of_space() { 0 } else { self.count + 1 };
        self.first_ones = if free { TELL_FIRST } else { TELL_FIRST.min(self.first_ones + 1) };
        self.save();
        if let Some(text) = text.filter(|_| self.history) {
            self.recent.insert(0, text.into());
            self.recent.truncate(KEEP);
        }
        self.save_recent();
    }
    pub fn save_recent(&mut self) {
        if !self.history {
            self.recent.clear();
            let _ = fs::remove_file(folder().join("recent.txt"));
            return;
        }
        // a dictation may hold new lines, and the file has one in each line
        write("recent.txt", &self.recent.iter().map(|t| t.replace('\n', "\u{b}") + "\n").collect::<String>());
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::sync::{Mutex, MutexGuard, PoisonError};

    /// A settings folder of its own, for one test at a time.
    pub(crate) fn home() -> (MutexGuard<'static, ()>, PathBuf) {
        static ONE: Mutex<()> = Mutex::new(());
        let one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
        let dir = std::env::temp_dir().join(format!("kolmus-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        // SAFETY: always the same, and the others wait
        unsafe { std::env::set_var("KOLMUS_HOME", &dir) };
        (one, dir)
    }

    fn load() -> Prefs {
        Prefs::load(&["a", "b", "c"])
    }

    #[test]
    fn saved_and_loaded() {
        let (_one, dir) = home();
        let mut p = load();
        assert!(p.first && p.fillers && p.choice() == "he,en" && p.circle() == ["he,en", "he", "en"]);
        p.move_language("en", -1);
        p.move_language("en", -1);
        p.choose("he");
        p.shortcut = 2;
        p.commands = false;
        assert!(p.updates.is_none() && { p.save(); load().updates.is_none() }, "not asked is not no");
        assert!(p.first_login() && !p.first_login() && !load().first_login(), "once");
        p.updates = Some(true);
        assert!(load().interface.is_empty());
        p.interface = "en".into();
        p.newest = "2.0".into();
        assert!(load().microphone.is_none());
        p.microphone = Some(Device { id: r"{0.0.1.00000000}.{a=b}".into(), name: "Headset (USB = 2)".into() });
        p.dictionary = "כרישים\nא = ב".into();
        p.remember(Some("שורה\nועוד"), false);
        p.remember(None, false);
        p.save();
        p.save_dictionary();
        let mut q = load();
        assert_eq!((q.count, q.first_ones), (0, 2));
        #[cfg(unix)]
        assert_eq!(std::os::unix::fs::PermissionsExt::mode(&fs::metadata(dir.join("recent.txt")).unwrap().permissions()) & 0o777, 0o600);
        assert_eq!(q.microphone, p.microphone);
        assert!(q.updates == Some(true) && q.newest == "2.0" && q.interface == "en");
        assert!(!q.first && !q.commands && q.fillers && q.shortcut == 2 && q.choice() == "he" && q.dictionary == p.dictionary);
        assert_eq!((q.circle(), q.recent.clone()), (vec!["en,he".to_string(), "en".into(), "he".into()], vec!["שורה\nועוד".to_string()]));
        q.on.clear();
        assert_eq!((q.circle(), q.choice()), (vec!["en,he,ru,uk".to_string()], "en,he,ru,uk".to_string()));
        q.move_language("uk", -3);
        q.move_language("uk", 9);
        assert_eq!(q.order, ["uk", "en", "he", "ru"]);
        q.move_language("uk", 3);
        assert_eq!(q.order, ["en", "he", "ru", "uk"]);
        q.on = vec!["he", "en"];
        assert_eq!(q.means("list:", "many"), "list:\n1. ביחד: אנגלית, עברית\n2. רק אנגלית\n3. רק עברית");
        q.on.push("ru");
        assert_eq!(q.means("list:", "many"), "many");
        q.history = false;
        q.remember(Some("סוד"), true);
        assert!(load().recent.is_empty() && !dir.join("recent.txt").exists());
        // told in the first 10, and then once in 20 without Space. Using it ends the first ones, and starts the count again
        let told = |uses_space_at: u32| {
            let mut p = Prefs { count: 0, first_ones: 0, ..load() };
            (1..=60).filter(|n| (p.tell_of_space(), p.remember(Some("א"), *n == uses_space_at)).0).collect::<Vec<u32>>()
        };
        assert_eq!((told(99), told(3), told(20)), ([(1..=10).collect(), vec![31, 52]].concat(), vec![1, 2, 3, 24, 45], [(1..=10).collect(), vec![41]].concat()));
        let _ = fs::remove_dir_all(dir);
    }
}
