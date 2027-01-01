//! Brings the file of a language (pack.rs), only when the user asked for it, and the part of the settings where one asks.
//! What came is kept when the connection breaks, and the next try goes on from there. Nothing is used before its SHA-256
//! was checked. The same rules as android/src/il/kolmus/Download.java.

use crate::lang::{self, MOST};
use crate::pack::{self, Pack};
use crate::prefs::Prefs;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{self, Read};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const LOOK: Duration = Duration::from_millis(100);

/// One download, on a thread of its own.
pub struct Download {
    pub pack: &'static Pack,
    /// The language that was asked for; the file may hold more.
    pub code: &'static str,
    state: Arc<State>,
}

#[derive(Default)]
struct State {
    cancelled: AtomicBool,
    checking: AtomicBool,
    /// How it ended. Ok: whether the file is in its place, and not cancelled.
    end: Mutex<Option<Result<bool, String>>>,
}

impl Download {
    /// `from`: the address of the folder with the files.
    pub fn start(pack: &'static Pack, code: &'static str, from: &str) -> Download {
        let state = Arc::<State>::default();
        let (s, from) = (state.clone(), from.to_string());
        std::thread::spawn(move || {
            let end = s.run(pack, &from);
            *s.end.lock().unwrap() = Some(end);
        });
        Download { pack, code, state }
    }

    /// Also forgets what came.
    pub fn cancel(&self) {
        self.state.cancelled.store(true, Relaxed);
    }

    pub fn end(&self) -> Option<Result<bool, String>> {
        self.state.end.lock().unwrap().clone()
    }

    fn says(&self) -> String {
        if self.state.cancelled.load(Relaxed) {
            "מבטל…".into()
        } else if self.state.checking.load(Relaxed) {
            "בודק את הקובץ…".into()
        } else {
            format!("{} יורדת: {} מתוך {}", lang::name(self.code), self.pack.came() / 1_000_000, mega(self.pack.size))
        }
    }
}

impl State {
    fn run(&self, pack: &Pack, from: &str) -> Result<bool, String> {
        if !pack.ready() {
            fs::create_dir_all(pack::folder()).map_err(full)?;
            if self.fetch(pack, from)? {
                self.checking.store(true, Relaxed);
                self.check(pack)?;
            }
        }
        if self.cancelled.load(Relaxed) {
            let _ = fs::remove_file(pack.part());
            return Ok(false);
        }
        if !pack.ready() {
            fs::rename(pack.part(), pack.path()).map_err(full)?;
        }
        Ok(true)
    }

    /// False when it was cancelled.
    fn fetch(&self, pack: &Pack, from: &str) -> Result<bool, String> {
        let restart = || fs::remove_file(pack.part()).map_err(full);
        if pack.came() > pack.size {
            restart()?;
        }
        for again in [false, true] {
            if pack.came() == pack.size {
                return Ok(true);
            }
            let Some(answer) = self.curl(pack, from)? else { return Ok(false) };
            match answer {
                0 if pack.came() == pack.size => return Ok(true),
                // the server does not go on from the middle
                33 | 36 if !again => restart()?,
                // a page of a filtered network, say
                0 | 63 => {
                    let _ = restart();
                    return Err("הגיע משהו אחר במקום הקובץ. אולי הוא חסום ברשת הזאת.".into());
                }
                22 => return Err("הקובץ לא זמין כרגע, או חסום ברשת הזאת.".into()),
                23 => return Err(full(io::ErrorKind::StorageFull.into())),
                _ if pack.came() > 0 => return Err("החיבור נקטע. מה שירד נשמר, ואפשר להמשיך.".into()),
                _ => return Err("אין חיבור לאינטרנט, או שהוא חסום.".into()),
            }
        }
        Err("הקובץ לא זמין כרגע, או חסום ברשת הזאת.".into())
    }

    /// The system's own curl, which Windows has since 2018. None: it was cancelled.
    fn curl(&self, pack: &Pack, from: &str) -> Result<Option<i32>, String> {
        let program = if cfg!(windows) {
            format!(r"{}\System32\curl.exe", std::env::var("SystemRoot").unwrap_or(r"C:\Windows".into()))
        } else {
            "/usr/bin/curl".into()
        };
        let mut c = Command::new(program);
        // not the user's own settings of curl. 30 seconds with nothing coming are a broken connection
        c.args(["-q", "-sf", "--connect-timeout", "15", "--speed-limit", "1", "--speed-time", "30", "-A", "kolmus", "-C", "-"]);
        c.args(["--max-filesize", &pack.size.to_string(), "-o"]).arg(pack.part()).arg(format!("{from}{}", pack.name()));
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            c.creation_flags(0x0800_0000); // no console window
            // filtered networks use a certificate of their own, which the computer trusts but which cannot be asked
            // whether it was revoked. What comes is checked by its SHA-256 anyway
            c.arg("--ssl-no-revoke");
        }
        let broken = |e: io::Error| format!("ההורדה לא התחילה: {e}");
        let mut child = c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map_err(broken)?;
        loop {
            if let Some(s) = child.try_wait().map_err(broken)? {
                return Ok(Some(s.code().unwrap_or(-1)));
            }
            if self.cancelled.load(Relaxed) {
                let _ = child.kill();
                let _ = child.wait();
                return Ok(None);
            }
            std::thread::sleep(LOOK);
        }
    }

    fn check(&self, pack: &Pack) -> Result<(), String> {
        let (mut sum, mut b) = (Sha256::new(), vec![0; 1 << 16]);
        let mut file = fs::File::open(pack.part()).map_err(|_| "הקובץ לא נקרא.")?;
        loop {
            match file.read(&mut b).map_err(|_| "הקובץ לא נקרא.")? {
                0 => break,
                n => sum.update(&b[..n]),
            }
        }
        drop(file);
        if sum.finalize().iter().map(|x| format!("{x:02x}")).collect::<String>() == pack.sha256 {
            return Ok(());
        }
        let _ = fs::remove_file(pack.part());
        Err("הקובץ הגיע פגום, ונמחק. נסה שוב.".into())
    }
}

fn full(_: io::Error) -> String {
    "הכתיבה למחשב נכשלה. אולי אין מספיק מקום.".into()
}

/// The size as people say it.
fn mega(bytes: u64) -> String {
    format!("{} מ״ב", (bytes + 500_000) / 1_000_000)
}

/// The list of languages to add in the settings, the line below it, and its button.
pub struct Shelf {
    /// By name. The list on the screen has one line before them.
    codes: Vec<&'static str>,
    chosen: Option<&'static str>,
    now: Option<Download>,
    /// What the last one ended with.
    why: Option<(&'static str, String)>,
    from: String,
}

#[derive(Debug, PartialEq)]
pub struct View {
    pub names: Vec<String>,
    pub at: usize,
    pub says: String,
    /// None: there is nothing to do now.
    pub button: Option<&'static str>,
}

impl Default for Shelf {
    fn default() -> Shelf {
        let mut l: Vec<_> = pack::languages().collect();
        l.sort_by_key(|l| l.1);
        // KOLMUS_LANGUAGES: for the tests
        let from = std::env::var("KOLMUS_LANGUAGES").unwrap_or(pack::FROM.into());
        Shelf { codes: l.into_iter().map(|l| l.0).collect(), chosen: None, now: None, why: None, from }
    }
}

impl Shelf {
    pub fn view(&self, p: &Prefs) -> View {
        let name = |c: &&str| format!("{}{}", lang::name(c), if p.added.contains(c) { " ✓" } else { "" });
        let names = std::iter::once("עוד שפות…".to_string()).chain(self.codes.iter().map(name)).collect();
        let at = self.codes.iter().position(|c| Some(*c) == self.chosen).map_or(0, |i| i + 1);
        let (says, button) = self.says(p);
        View { names, at, says, button }
    }

    fn says(&self, p: &Prefs) -> (String, Option<&'static str>) {
        if let Some(d) = &self.now {
            return (d.says(), Some("לבטל"));
        }
        let Some(code) = self.chosen else {
            return (format!("אפשר להוסיף עוד כ-{} שפות. שפה יורדת מ-GitHub פעם אחת, ואחר כך עובדת בלי אינטרנט. הדיוק משתנה משפה לשפה.", self.codes.len() / 10 * 10), None);
        };
        let Some(pack) = pack::of(code) else { return (String::new(), None) };
        let (name, came) = (lang::name(code), pack.came().min(pack.size));
        if p.added.contains(&code) {
            return (format!("{name} ברשימה שלמעלה."), Some("להסיר"));
        }
        if p.order.len() >= MOST {
            return (format!("אפשר עד {MOST} שפות ברשימה. כדי להוסיף את {name}, בחר כאן שפה עם ✓ והסר אותה."), None);
        }
        if let Some((_, why)) = self.why.as_ref().filter(|w| w.0 == code) {
            return (why.clone(), Some(if came > 0 { "להמשיך" } else { "שוב" }));
        }
        if pack.ready() {
            return (format!("הקובץ של {name} כבר במחשב."), Some("להוסיף"));
        }
        if came > 0 {
            return (format!("ההורדה נעצרה ב-{} מתוך {}.", came / 1_000_000, mega(pack.size)), Some("להמשיך"));
        }
        let others: Vec<_> = pack.languages.iter().filter(|l| l.0 != code).map(|l| l.1).collect();
        let shared = if others.is_empty() { String::new() } else { format!(" הקובץ משותף ל{}.", others.join(", ")) };
        (format!("{}, מ-GitHub.{shared}", mega(pack.size)), Some("להוריד"))
    }

    /// The user chose a line of the list.
    pub fn choose(&mut self, at: usize) {
        self.chosen = at.checked_sub(1).and_then(|i| self.codes.get(i).copied());
    }

    /// The button was pressed. True when the user's languages changed.
    pub fn press(&mut self, p: &mut Prefs) -> bool {
        if let Some(d) = &self.now {
            d.cancel();
            return false;
        }
        let Some((code, pack)) = self.chosen.and_then(|c| Some((c, pack::of(c)?))) else { return false };
        self.why = None;
        if p.added.contains(&code) {
            p.remove(code);
            return true;
        }
        if p.order.len() >= MOST {
            return false;
        }
        if pack.ready() {
            p.add(code);
            return true;
        }
        self.now = Some(Download::start(pack, code, &self.from));
        false
    }

    /// Whether a download is on its way: then tick() has to be called from time to time.
    pub fn busy(&self) -> bool {
        self.now.is_some()
    }

    /// True when the user's languages changed.
    pub fn tick(&mut self, p: &mut Prefs) -> bool {
        let Some((code, end)) = self.now.as_ref().and_then(|d| Some((d.code, d.end()?))) else { return false };
        self.now = None;
        match end {
            Ok(true) => p.add(code),
            Ok(false) => {}
            Err(why) => self.why = Some((code, why)),
        }
        p.added.contains(&code)
    }
}
