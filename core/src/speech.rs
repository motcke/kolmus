//! One dictation: audio in, text out. When the choice of languages needs detection, each sentence starts in the language
//! of the one before it, and once it is clear that another is spoken, the sentence is heard again in that one.
//! The same rules as android/src/dev/mordechai/kolmus/Speech.java.

use crate::ui::fill;
use crate::{lang, pack, text};
use flate2::read::GzDecoder;
use std::io::Read;
use std::sync::{Mutex, OnceLock};
use tinyasr::{Event, Files, Models, Options, Session, lid};

pub const RATE: usize = 16000;
/// After this much speech (s), a detection this sure is enough. An early one is often wrong, so it must be surer.
const SURE: [(f32, f32); 5] = [(1.0, 0.85), (2.0, 0.75), (4.0, 0.6), (7.0, 0.6), (12.0, 0.6)];
/// The engine's default (1.3) did not move Hebrew words in tests, and from 8 up it repeats them where nobody said them.
const DICTIONARY_WEIGHT: f32 = 2.5;

/// A model of the engine, unpacked. In Kolmus.exe they are inside the program, which is one file.
macro_rules! model {
    ($f:literal) => {{
        #[cfg(not(any(target_os = "macos", feature = "beside")))]
        let gz = Ok(include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../engine/models/", $f)));
        #[cfg(any(target_os = "macos", feature = "beside"))]
        let gz = resource($f);
        gz.and_then(|gz| unpack(&gz[..]))
    }};
}

/// On a Mac they are in Kolmus.app, once for both kinds of processors. In the package of the Microsoft Store they are in
/// its folder `models`, already unpacked: the package is compressed itself, and is not to have archives inside.
#[cfg(any(target_os = "macos", feature = "beside"))]
fn resource(name: &str) -> Result<Vec<u8>, String> {
    let program = std::env::current_exe().map_err(|e| e.to_string())?;
    let folder = program.parent().unwrap_or(&program);
    let inside = if cfg!(target_os = "macos") { folder.join("../Resources").join(name) } else { folder.join("models").join(name.trim_end_matches(".gz")) };
    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../engine/models").join(name); // for tests
    std::fs::read(&inside).or_else(|_| std::fs::read(source)).map_err(|e| format!("{name}: {e}"))
}

fn unpack(gz: &[u8]) -> Result<Vec<u8>, String> {
    if !gz.starts_with(&[0x1F, 0x8B]) {
        return Ok(gz.into()); // it is already
    }
    let mut b = Vec::new();
    GzDecoder::new(gz).read_to_end(&mut b).map_err(|e| e.to_string())?;
    Ok(b)
}

/// More threads shorten the wait at the end of a dictation; past four there is little left to gain.
fn threads() -> usize {
    std::thread::available_parallelism().map_or(1, |n| (n.get() / 2).clamp(1, 4))
}

fn load(asr: Result<Vec<u8>, String>) -> Result<Models, String> {
    let mut m = Models::load(Files { asr: &asr?, vad: &model!("silero_vad.onnx.gz")? })?;
    m.set_threads(threads());
    Ok(m)
}

/// The loaded model that has this engine code. Once loaded it stays: the next dictation starts at once.
fn model(engine: &str) -> Result<&'static Models, String> {
    if let Some(p) = pack::of(engine) {
        return added(p, engine);
    }
    static HE: OnceLock<Result<Models, String>> = OnceLock::new();
    static EN: OnceLock<Result<Models, String>> = OnceLock::new();
    let m = if engine.starts_with("he") { HE.get_or_init(|| load(model!("he.tzf.gz"))) } else { EN.get_or_init(|| load(model!("en-ru-uk.tzf.gz"))) };
    m.as_ref().map_err(String::clone)
}

/// The same for one that was downloaded. What failed is tried again the next time: the file may have come since.
fn added(p: &'static pack::Pack, engine: &str) -> Result<&'static Models, String> {
    static LOADED: Mutex<Vec<(&str, &Models)>> = Mutex::new(Vec::new());
    let mut loaded = LOADED.lock().unwrap();
    if let Some((_, m)) = loaded.iter().find(|l| l.0 == p.file) {
        return Ok(m);
    }
    let gz = std::fs::read(p.path()).map_err(|_| fill("more.missing", &[("language", lang::name(engine))]))?;
    let m = Box::leak(Box::new(load(unpack(&gz))?));
    loaded.push((p.file, m));
    Ok(m)
}

fn detector() -> Result<&'static lid::Model, String> {
    static LID: OnceLock<Result<lid::Model, String>> = OnceLock::new();
    let load = || {
        let mut m = lid::Model::from_bytes(&model!("tinylid.bin.gz")?)?;
        m.set_vad(&model!("silero_vad.onnx.gz")?)?;
        m.set_threads(threads());
        Ok(m)
    };
    LID.get_or_init(load).as_ref().map_err(String::clone)
}

/// Loads ahead of the first dictation.
pub fn warm(choice: &str) -> Result<(), String> {
    model(lang::engine(lang::split(choice).first().unwrap_or(&"he"), choice))?;
    if lang::detect(choice) {
        detector()?;
    }
    Ok(())
}

pub struct Speech {
    choice: String,
    words: String,
    languages: Vec<&'static str>,
    detect: bool,
    text: text::Live,
    session: Session<'static>,
    engine: &'static str,
    // the audio whose language may still change, and where in the session it starts
    kept: Vec<f32>,
    base: usize,
    step: usize,
    look: usize,
    settled: bool,
    sure: bool,
    heard: f32, // seconds of speech in the last look
}

fn open(engine: &str, words: &str) -> Result<Session<'static>, String> {
    let mut s = Session::new(model(engine)?, engine, Options { beam: 4, ..Options::default() })?;
    if !words.is_empty() {
        s.set_context(&[(words, 1.0)], DICTIONARY_WEIGHT);
    }
    Ok(s)
}

impl Speech {
    pub fn new(choice: &str, words: &str) -> Result<Speech, String> {
        let languages = lang::split(choice);
        let engine = lang::engine(languages.first().ok_or("no language")?, choice);
        Ok(Speech {
            choice: choice.into(),
            words: words.into(),
            detect: lang::detect(choice),
            languages,
            text: text::Live::default(),
            session: open(engine, words)?,
            engine,
            kept: Vec::new(),
            base: 0,
            step: 0,
            look: 0,
            settled: false,
            sure: false,
            heard: 0.0,
        })
    }

    pub fn all(&self) -> &str {
        self.text.all()
    }
    pub fn sure(&self) -> &str {
        self.text.sure()
    }

    /// True if the text changed.
    pub fn push(&mut self, pcm: &[f32]) -> Result<bool, String> {
        if self.detect {
            self.keep(pcm);
        }
        let events = self.session.push(pcm);
        let mut changed = self.take(&events)?;
        if self.detect && !self.settled && self.step < SURE.len() {
            let (least, sure) = SURE[self.step];
            if self.kept.len() as f32 >= least * RATE as f32 && self.kept.len() >= self.look {
                self.look = self.kept.len() + RATE * 3 / 10;
                if let Some(next) = self.another(least, sure, true)? {
                    self.again(next)?;
                    changed = true;
                }
            }
        }
        Ok(changed)
    }

    pub fn finish(&mut self) -> Result<(), String> {
        if self.detect
            && !self.settled
            && !self.kept.is_empty()
            && let Some(next) = self.another(0.5, 0.6, false)?
        {
            self.again(next)?;
        }
        let events = self.session.finish();
        self.take(&events)?;
        self.text.keep();
        Ok(())
    }

    fn keep(&mut self, pcm: &[f32]) {
        const MOST: usize = RATE * 30;
        if self.kept.len() + pcm.len() > MOST {
            // longer than any open sentence: drop the oldest
            let drop = self.kept.len().min(MOST / 3);
            self.kept.drain(..drop);
            self.base += drop;
            self.look = 0;
        }
        self.kept.extend_from_slice(pcm);
    }

    fn take(&mut self, events: &[Event]) -> Result<bool, String> {
        let Some(end) = text::ended(events) else { return Ok(self.text.accept(events)) };
        if !self.detect {
            self.text.accept(events);
            self.text.keep();
            return Ok(true);
        }
        // a sentence ended. A short one may end before the language was clear, so look at it once more first
        if !self.settled
            && let Some(next) = self.another(0.5, 0.6, false)?
        {
            self.again(next)?;
            return Ok(true);
        }
        let changed = self.text.accept(events);
        // too short to tell ("yes."): it stays open to change together with the sentence after it
        if !self.settled && !self.sure && self.heard < 2.5 {
            return Ok(changed);
        }
        self.text.keep();
        let cut = ((end.max(0.0) * RATE as f32) as usize + RATE / 10).saturating_sub(self.base).min(self.kept.len());
        self.kept.drain(..cut);
        self.base += cut;
        (self.step, self.look, self.settled) = (0, 0, false);
        Ok(changed)
    }

    /// The engine code of the language that is surely spoken in what is kept, when it is not the one listening.
    fn another(&mut self, least: f32, sure: f32, count: bool) -> Result<Option<&'static str>, String> {
        let d = detector()?;
        self.sure = false;
        self.heard = d.speech(&self.kept).map_or(0.0, |s| s.len() as f32 / RATE as f32);
        if self.heard < least {
            return Ok(None);
        }
        if count {
            self.step += 1;
        }
        let Some((code, _)) = d.detect(&self.kept, &self.languages).filter(|(_, p)| *p >= sure) else { return Ok(None) };
        self.sure = true;
        if !self.languages.contains(&code.as_str()) {
            return Ok(None);
        }
        let next = lang::engine(&code, &self.choice);
        if next != self.engine {
            return Ok(Some(next));
        }
        self.settled = self.heard >= 2.0;
        Ok(None)
    }

    /// Hears what is kept again, in the language it turned out to be.
    fn again(&mut self, next: &'static str) -> Result<(), String> {
        self.session = open(next, &self.words)?;
        self.engine = next;
        self.text.rewind();
        self.settled = true;
        self.base = 0;
        let audio = std::mem::take(&mut self.kept);
        for part in audio.chunks(RATE / 10) {
            self.keep(part);
            let events = self.session.push(part);
            self.take(&events)?;
        }
        Ok(())
    }
}

/// The languages told apart in recordings. `CLIPS`: a folder with the clips android/test/run.sh describes.
#[cfg(test)]
mod tests {
    use super::*;

    fn hear(clip: &str, choice: &str, words: &str) -> String {
        let b = std::fs::read(format!("{}/{clip}.pcm", std::env::var("CLIPS").unwrap())).unwrap();
        let pcm: Vec<f32> = b.chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0).collect();
        let mut s = Speech::new(choice, words).unwrap();
        for p in pcm.chunks(800) {
            s.push(p).unwrap();
        }
        s.finish().unwrap();
        println!("{choice} / {clip}: {}", s.all());
        s.all().to_string()
    }

    #[test]
    fn recordings() {
        if std::env::var("CLIPS").is_err() {
            return;
        }
        assert!(hear("hebrew_speech_kan-383", "he,en", "").contains("אין חוק שאוסר"));
        assert!(hear("hebrew_speech_kan-383", "he", "כרישים").contains("כרישים"));
        // not the first words in English: with hardly a pause after the Hebrew, the engine sometimes loses them
        let all = hear("mix1", "he,en", "");
        assert!(all.contains("אין חוק") && all.contains("your country") && all.contains("קשה לי לתאר"));
        for choice in ["he,en,ru,uk", "uk,en,he,ru"] {
            assert!(hear("ru", choice, "").contains("На его месте"));
            assert!(hear("rujfk", choice, "").contains("your country"));
            let all = hear("mix3", choice, "");
            assert!(all.contains("קשה לי לתאר") && all.contains("На его месте") && all.contains("country"));
        }
    }
}
