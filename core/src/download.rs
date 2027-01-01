//! Brings the file of a language (pack.rs), only when the user asked for it, and the part of the settings where one asks.
//! What came is kept when the connection breaks, and the next try goes on from there. Nothing is used before its SHA-256
//! was checked. The same rules as android/src/dev/mordechai/kolmus/Download.java.

use crate::lang::{self, MOST};
use crate::pack::{self, Pack};
use crate::prefs::Prefs;
use crate::ui::{fill, t};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex};

/// Asks for an address, from a byte of the file on (0: all of it), following where it leads. Gives what comes, in order,
/// until `take` says to stop, which is no error. Err: there is no connection, or it broke. Each system has its own.
pub type Fetch = fn(address: &str, from: u64, take: &mut dyn FnMut(Piece) -> bool) -> Result<(), String>;

pub enum Piece<'a> {
    /// First, and once.
    Answer { status: u32, length: Option<u64>, range: Option<String> },
    Bytes(&'a [u8]),
}

/// Why it did not work: the key of a text.
type Why = &'static str;
const DISK: Why = "more.disk";

enum Stop {
    Cancelled,
    Failed(Why),
}

impl From<std::io::Error> for Stop {
    fn from(_: std::io::Error) -> Stop {
        Stop::Failed(DISK)
    }
}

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
    end: Mutex<Option<Result<bool, Why>>>,
}

impl Download {
    /// `from`: the addresses of the folders with the files, to try in this order.
    pub fn start(pack: &'static Pack, code: &'static str, from: &[String], fetch: Fetch) -> Download {
        let state = Arc::<State>::default();
        let (s, from) = (state.clone(), from.to_vec());
        std::thread::spawn(move || {
            let end = match s.run(pack, &from, fetch) {
                Ok(()) => Ok(true),
                Err(Stop::Cancelled) => Ok(false),
                Err(Stop::Failed(why)) => Err(why),
            };
            if end == Ok(false) {
                let _ = fs::remove_file(pack.part());
            }
            *s.end.lock().unwrap() = Some(end);
        });
        Download { pack, code, state }
    }

    /// Also forgets what came.
    pub fn cancel(&self) {
        self.state.cancelled.store(true, Relaxed);
    }

    pub fn end(&self) -> Option<Result<bool, Why>> {
        *self.state.end.lock().unwrap()
    }

    fn says(&self) -> String {
        if self.state.cancelled.load(Relaxed) {
            t("more.cancelling").into()
        } else if self.state.checking.load(Relaxed) {
            t("more.checking").into()
        } else {
            fill("more.coming", &[("language", lang::name(self.code)), ("done", &(self.pack.came() / 1_000_000).to_string()), ("size", &mega(self.pack))])
        }
    }
}

impl State {
    fn go(&self) -> Result<(), Stop> {
        if self.cancelled.load(Relaxed) { Err(Stop::Cancelled) } else { Ok(()) }
    }

    /// The same file is in every place, so the next one goes on from where the one before it stopped.
    fn run(&self, pack: &Pack, from: &[String], fetch: Fetch) -> Result<(), Stop> {
        if pack.ready() {
            return Ok(());
        }
        fs::create_dir_all(pack::folder())?;
        let mut end = Err(Stop::Failed("more.unavailable"));
        for address in from {
            end = self.bring(pack, address, fetch);
            if !matches!(end, Err(Stop::Failed(why)) if why != DISK) {
                break;
            }
        }
        end?;
        self.go()?;
        Ok(fs::rename(pack.part(), pack.path())?)
    }

    fn bring(&self, pack: &Pack, from: &str, fetch: Fetch) -> Result<(), Stop> {
        self.checking.store(false, Relaxed);
        let mut got = pack.came();
        if got > pack.size {
            fs::remove_file(pack.part())?;
            got = 0;
        }
        if got < pack.size {
            self.fetch(pack, &format!("{from}{}", pack.name()), got, fetch)?;
        }
        self.checking.store(true, Relaxed);
        self.check(pack)
    }

    fn fetch(&self, pack: &Pack, address: &str, mut got: u64, fetch: Fetch) -> Result<(), Stop> {
        self.go()?;
        let (begin, mut file, mut stop) = (got, None, None);
        let ended = fetch(address, begin, &mut |piece| {
            let take = || -> Result<(), Stop> {
                self.go()?;
                match piece {
                    Piece::Answer { status, length, range } => {
                        let goes_on = status == 206 && range.is_some_and(|r| r == format!("bytes {begin}-{}/{}", pack.size - 1, pack.size));
                        if status == 200 {
                            got = 0; // it does not go on from the middle
                        } else if !goes_on {
                            if matches!(status, 206 | 416) {
                                fs::remove_file(pack.part())?; // what is here does not fit: next time from the start
                            }
                            return Err(Stop::Failed("more.unavailable"));
                        }
                        // a page of a filtered network, say
                        if length.is_some_and(|l| l != pack.size - got) {
                            return Err(Stop::Failed("more.wrong"));
                        }
                        file = Some(fs::OpenOptions::new().create(true).write(true).append(got > 0).truncate(got == 0).open(pack.part())?);
                    }
                    Piece::Bytes(b) => {
                        got += b.len() as u64;
                        if got > pack.size {
                            let _ = fs::remove_file(pack.part());
                            return Err(Stop::Failed("more.wrong"));
                        }
                        if let Some(f) = &mut file {
                            f.write_all(b)?;
                        }
                    }
                }
                Ok(())
            };
            stop = take().err();
            stop.is_none()
        });
        if let Some(s) = stop {
            return Err(s);
        }
        self.go()?;
        match ended {
            _ if got == pack.size && file.is_some() => Ok(()),
            _ if got > 0 => Err(Stop::Failed("more.cut")),
            _ => Err(Stop::Failed("more.offline")),
        }
    }

    fn check(&self, pack: &Pack) -> Result<(), Stop> {
        let (mut sum, mut b) = (Sha256::new(), vec![0; 1 << 16]);
        let mut file = fs::File::open(pack.part())?;
        loop {
            self.go()?;
            match file.read(&mut b)? {
                0 => break,
                n => sum.update(&b[..n]),
            }
        }
        drop(file);
        if sum.finalize().iter().map(|x| format!("{x:02x}")).collect::<String>() == pack.sha256 {
            return Ok(());
        }
        fs::remove_file(pack.part())?;
        Err(Stop::Failed("more.damaged"))
    }
}

/// The size in millions of bytes, as people say it.
fn mega(pack: &Pack) -> String {
    ((pack.size + 500_000) / 1_000_000).to_string()
}

/// The list of languages to add in the settings, the lines below it, and its button.
pub struct Shelf {
    fetch: Fetch,
    from: Vec<String>,
    chosen: Option<&'static str>,
    now: Option<Download>,
    /// What the last one ended with.
    why: Option<(&'static str, Why)>,
}

#[derive(Debug, PartialEq)]
pub struct View {
    /// The first is not a language.
    pub names: Vec<String>,
    pub at: usize,
    pub says: String,
    /// None: there is nothing to do now.
    pub button: Option<&'static str>,
}

/// By name, in the language that the interface is in now.
fn codes() -> Vec<&'static str> {
    let mut l: Vec<_> = pack::languages().map(|l| l.0).collect();
    l.sort_by_key(|c| lang::name(c));
    l
}

impl Shelf {
    pub fn new(fetch: Fetch) -> Shelf {
        Shelf { fetch, from: pack::FROM.map(String::from).into(), chosen: None, now: None, why: None }
    }

    pub fn view(&self, p: &Prefs) -> View {
        let codes = codes();
        let name = |c: &&str| format!("{}{}", lang::name(c), if p.added.contains(c) { " ✓" } else { "" });
        let names = std::iter::once(t("more.title").to_string()).chain(codes.iter().map(name)).collect();
        let at = codes.iter().position(|c| Some(*c) == self.chosen).map_or(0, |i| i + 1);
        let (says, button) = self.says(p);
        View { names, at, says, button }
    }

    fn says(&self, p: &Prefs) -> (String, Option<&'static str>) {
        if let Some(d) = &self.now {
            return (d.says(), Some(t("more.cancel")));
        }
        let Some((code, pack)) = self.chosen() else {
            return (fill("more.how", &[("count", &(pack::languages().count() / 10 * 10).to_string())]), None);
        };
        let language = ("language", lang::name(code));
        let came = pack.came().min(pack.size);
        if p.added.contains(&code) {
            return (fill("more.added", &[language]), Some(t("more.remove")));
        }
        if p.order.len() >= MOST {
            return (fill("more.full", &[language, ("count", &MOST.to_string())]), None);
        }
        if let Some((_, why)) = self.why.filter(|w| w.0 == code) {
            return (t(why).into(), Some(if came > 0 { t("more.resume") } else { t("more.again") }));
        }
        if pack.ready() {
            return (fill("more.here", &[language]), Some(t("more.add")));
        }
        if came > 0 {
            return (fill("more.stopped", &[("done", &(came / 1_000_000).to_string()), ("size", &mega(pack))]), Some(t("more.resume")));
        }
        let others: Vec<_> = pack.languages.iter().filter(|l| l.0 != code).map(|l| t(l.1)).collect();
        let mut s = fill("more.size", &[("size", &mega(pack))]);
        if !others.is_empty() {
            s += &format!(" {}", fill("more.shared", &[("languages", &others.join(", "))]));
        }
        (s, Some(t("more.download")))
    }

    fn chosen(&self) -> Option<(&'static str, &'static Pack)> {
        self.chosen.and_then(|c| Some((c, pack::of(c)?)))
    }

    /// The user chose a line of the list.
    pub fn choose(&mut self, at: usize) {
        self.chosen = at.checked_sub(1).and_then(|i| codes().get(i).copied());
    }

    /// The button was pressed. True when the user's languages changed.
    pub fn press(&mut self, p: &mut Prefs) -> bool {
        if let Some(d) = &self.now {
            d.cancel();
            return false;
        }
        let Some((code, pack)) = self.chosen() else { return false };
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
        self.now = Some(Download::start(pack, code, &self.from, self.fetch));
        false
    }

    /// Whether a download is on its way: then tick() has to be called from time to time.
    pub fn busy(&self) -> bool {
        self.now.is_some()
    }

    /// The name of a language that was added now, as its file came.
    pub fn tick(&mut self, p: &mut Prefs) -> Option<&'static str> {
        let (code, end) = self.now.as_ref().and_then(|d| Some((d.code, d.end()?)))?;
        self.now = None;
        match end {
            Ok(true) => {
                p.add(code);
                return Some(lang::name(code));
            }
            Ok(false) => {}
            Err(why) => self.why = Some((code, why)),
        }
        None
    }
}
