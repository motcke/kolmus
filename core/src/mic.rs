//! From a microphone, whatever system it is on, to the recognizer.

use crate::speech::RATE;
use crate::ui::{fill, t};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, TryRecvError, channel};

/// Samples in one read.
pub const FRAME: usize = RATE / 20;
const LIMIT: usize = RATE * 60 * 15;

/// How loud it is now, 0 to 1, as the bits of an f32.
static LEVEL: AtomicU32 = AtomicU32::new(0);

pub fn level() -> f32 {
    f32::from_bits(LEVEL.load(Relaxed))
}

/// An open microphone: 16 kHz, mono.
pub trait Source {
    /// Waits for the next sound, up to FRAME samples.
    fn read(&mut self) -> Result<Vec<i16>, String>;
}

/// A microphone that the computer has, or had.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Device {
    /// The system's own name for it, which stays the same.
    pub id: String,
    /// For people.
    pub name: String,
}

/// What each system does in its own way.
#[derive(Clone, Copy)]
pub struct System {
    /// Those that are connected now.
    pub list: fn() -> Vec<Device>,
    /// The one that the system is set to.
    pub default: fn() -> Option<Device>,
    /// Opens the one with this id, or the system's.
    pub open: fn(Option<&str>) -> Result<Box<dyn Source>, String>,
}

/// An open microphone, and what is known of it.
pub struct Opened {
    pub source: Box<dyn Source>,
    pub name: String,
    /// It is the system's, since the chosen one is not connected.
    pub instead: bool,
}

impl System {
    /// The chosen one among those that are connected. In another socket the same microphone may get another id.
    pub fn find(list: &[Device], chosen: &Device) -> Option<usize> {
        list.iter().position(|d| d.id == chosen.id).or_else(|| list.iter().position(|d| d.name == chosen.name))
    }

    /// None: the system's.
    pub fn open(&self, chosen: Option<&Device>) -> Result<Opened, String> {
        if let Some(c) = chosen {
            let mut list = (self.list)();
            if let Some(i) = System::find(&list, c) {
                let d = list.swap_remove(i);
                return Ok(Opened { source: (self.open)(Some(&d.id))?, name: d.name, instead: false });
            }
        }
        let source = (self.open)(None)?;
        Ok(Opened { source, name: (self.default)().map_or(t("microphone.unnamed").into(), |d| d.name), instead: chosen.is_some() })
    }
}

/// 0 to 1.
fn loudness(pcm: &[i16]) -> f32 {
    let sum: f64 = pcm.iter().map(|s| (*s as f64).powi(2)).sum();
    ((sum / pcm.len().max(1) as f64).sqrt() / 3500.0).min(1.0) as f32
}

/// Listens for a few seconds, to show in the settings that this is the right microphone. Nothing is kept.
pub struct Check {
    stop: Arc<AtomicBool>,
    heard: Receiver<Result<Heard, String>>,
    name: String,
    most: f32,
    pub level: f32,
    /// What there is to tell.
    pub note: String,
    pub over: bool,
}

enum Heard {
    From(String),
    Level(f32),
}

const CHECK: usize = RATE * 10;
/// Quieter than this is only the noise of the room.
const VOICE: f32 = 0.08;

impl Check {
    pub fn start(system: System, chosen: Option<Device>) -> Check {
        let ((tell, heard), stop) = (channel(), Arc::<AtomicBool>::default());
        let stopped = stop.clone();
        std::thread::spawn(move || {
            let listen = || {
                let mut o = system.open(chosen.as_ref())?;
                let _ = tell.send(Ok(Heard::From(o.name)));
                let mut total = 0;
                while total < CHECK && !stopped.load(Relaxed) {
                    let pcm = o.source.read()?;
                    total += pcm.len();
                    let _ = tell.send(Ok(Heard::Level(loudness(&pcm))));
                }
                Ok(())
            };
            if let Err(why) = listen() {
                let _ = tell.send(Err(why));
            }
        });
        Check { stop, heard, name: String::new(), most: 0.0, level: 0.0, note: t("microphone.opening").into(), over: false }
    }

    /// Takes what came since the last time.
    pub fn tick(&mut self) {
        while !self.over {
            match self.heard.try_recv() {
                Ok(Ok(Heard::From(name))) => {
                    self.note = fill("microphone.listening", &[("name", &name)]);
                    self.name = name;
                }
                Ok(Ok(Heard::Level(l))) => (self.level, self.most) = (l, self.most.max(l)),
                Ok(Err(why)) => (self.note, self.over) = (why, true),
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => {
                    self.note = fill(if self.most > VOICE { "microphone.heard" } else { "microphone.not_heard" }, &[("name", &self.name)]);
                    self.over = true;
                }
            }
        }
        self.level = 0.0;
    }
}

impl Drop for Check {
    fn drop(&mut self) {
        self.stop.store(true, Relaxed);
    }
}

/// What the settings have to show.
#[derive(Clone, Default, PartialEq)]
pub struct Choices {
    /// The names, and which is chosen. The first is the system's; a chosen one that is not connected is last.
    pub names: Vec<String>,
    pub at: usize,
    /// Those after the first.
    pub list: Vec<Device>,
    /// Which one the system's is now.
    pub note: String,
}

pub fn choices(system: System, chosen: Option<&Device>) -> Choices {
    let mut list = (system.list)();
    let mut names = vec![t("microphone.system").to_string()];
    names.extend(list.iter().map(|d| d.name.clone()));
    let at = chosen.map_or(0, |c| {
        1 + System::find(&list, c).unwrap_or_else(|| {
            names.push(fill("microphone.gone", &[("name", &c.name)]));
            list.push(c.clone());
            list.len() - 1
        })
    });
    let note = if at > 0 { String::new() } else { (system.default)().map_or(t("microphone.none").into(), |d| fill("microphone.now", &[("name", &d.name)])) };
    Choices { names, at, list, note }
}

/// Records until `stop`, and one frame more, for the end of the last word. Tells whether there was nothing but silence,
/// as when the microphone is blocked. One that is too long ends as if something went wrong, so that the user is told.
pub fn record(source: &mut dyn Source, stop: &AtomicBool, mut hear: impl FnMut(Vec<f32>)) -> Result<bool, String> {
    let (mut total, mut mute, mut last) = (0, true, false);
    while total < LIMIT && !last {
        last = stop.load(Relaxed);
        let pcm = source.read()?;
        total += pcm.len();
        mute &= pcm.iter().all(|s| *s == 0);
        LEVEL.store(loudness(&pcm).to_bits(), Relaxed);
        hear(pcm.iter().map(|s| *s as f32 / 32768.0).collect());
    }
    LEVEL.store(0, Relaxed);
    if last { Ok(mute) } else { Err(t("dictation.long").into()) }
}

/// For tests: recordings in place of the microphones, at the speed of life, and then silence. mics.txt in the settings
/// folder has the microphones, id=name; tape.txt names the clip of the system's, and tape-<id>.txt of another.
#[cfg(feature = "tape")]
pub mod tape {
    use super::{Device, FRAME, RATE, Source, System};
    use std::time::{Duration, Instant};

    struct Tape {
        pcm: Vec<i16>,
        at: usize,
        start: Instant,
    }

    pub const SYSTEM: System = System { list, default: || list().into_iter().next(), open };

    fn list() -> Vec<Device> {
        let all = std::fs::read_to_string(crate::prefs::folder().join("mics.txt")).unwrap_or_default();
        all.lines().filter_map(|l| l.split_once('=')).map(|(id, name)| Device { id: id.into(), name: name.into() }).collect()
    }

    fn open(id: Option<&str>) -> Result<Box<dyn Source>, String> {
        let file = id.map_or("tape.txt".into(), |i| format!("tape-{i}.txt"));
        let name = std::fs::read_to_string(crate::prefs::folder().join(file)).map_err(|e| e.to_string())?;
        let b = std::fs::read(name.trim()).map_err(|e| e.to_string())?;
        Ok(Box::new(Tape { pcm: b.chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect(), at: 0, start: Instant::now() }))
    }

    impl Source for Tape {
        fn read(&mut self) -> Result<Vec<i16>, String> {
            let from = self.at;
            self.at += FRAME;
            let due = Duration::from_secs_f64(self.at as f64 / RATE as f64);
            std::thread::sleep(due.saturating_sub(self.start.elapsed()));
            Ok((from..self.at).map(|i| self.pcm.get(i).copied().unwrap_or(0)).collect())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Quiet;
    impl Source for Quiet {
        fn read(&mut self) -> Result<Vec<i16>, String> {
            Ok(vec![3; FRAME])
        }
    }
    fn device(id: &str, name: &str) -> Device {
        Device { id: id.into(), name: name.into() }
    }
    const TWO: System = System {
        list: || vec![device("1", "Camera"), device("2", "Headset")],
        default: || Some(device("1", "Camera")),
        open: |id| if id == Some("1") { Err("busy".into()) } else { Ok(Box::new(Quiet)) },
    };

    #[test]
    fn the_right_one() {
        let open = |d: Option<Device>| TWO.open(d.as_ref()).map(|o| (o.name, o.instead));
        assert_eq!(open(None), Ok(("Camera".into(), false)));
        assert_eq!(open(Some(device("2", "?"))), Ok(("Headset".into(), false)));
        assert_eq!(open(Some(device("9", "Headset"))), Ok(("Headset".into(), false)), "in another socket");
        assert_eq!(open(Some(device("9", "Gone"))), Ok(("Camera".into(), true)));
        assert_eq!(open(Some(device("1", ""))), Err("busy".into()), "never another one without a word");
    }

    #[test]
    fn in_the_settings() {
        let at = |d: Option<Device>| { let c = choices(TWO, d.as_ref()); (c.list.len(), c.names[c.at].clone() + &c.note) };
        assert_eq!(at(None), (2, "לפי המערכתכרגע: Camera".into()));
        assert_eq!(at(Some(device("2", ""))), (2, "Headset".into()));
        assert_eq!(at(Some(device("9", "Gone"))), (3, "Gone (לא מחובר)".into()));
    }

    #[test]
    fn check() {
        let end = |chosen| {
            let mut c = Check::start(TWO, chosen);
            while !c.over {
                c.tick();
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            c.note.clone()
        };
        assert!(end(None).starts_with("לא נשמע קול מ-Camera"));
        assert_eq!(end(Some(device("1", ""))), "busy");
    }
}
