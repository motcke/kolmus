//! From a microphone, whatever system it is on, to the recognizer.

use crate::speech::RATE;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};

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

/// Records until `stop`, and one frame more, for the end of the last word. Tells whether there was nothing but silence,
/// as when the microphone is blocked.
pub fn record(source: &mut dyn Source, stop: &AtomicBool, mut hear: impl FnMut(Vec<f32>)) -> Result<bool, String> {
    let (mut total, mut mute, mut last) = (0, true, false);
    while total < LIMIT && !last {
        last = stop.load(Relaxed);
        let pcm = source.read()?;
        total += pcm.len();
        mute &= pcm.iter().all(|s| *s == 0);
        let sum: f64 = pcm.iter().map(|s| (*s as f64).powi(2)).sum();
        let loud = (sum / pcm.len().max(1) as f64).sqrt() / 3500.0;
        LEVEL.store((loud.min(1.0) as f32).to_bits(), Relaxed);
        hear(pcm.iter().map(|s| *s as f32 / 32768.0).collect());
    }
    LEVEL.store(0, Relaxed);
    Ok(mute)
}

/// For tests: a recording in place of the microphone, at the speed of life, and then silence.
#[cfg(feature = "tape")]
pub mod tape {
    use super::{FRAME, RATE, Source};
    use std::time::{Duration, Instant};

    struct Tape {
        pcm: Vec<i16>,
        at: usize,
        start: Instant,
    }

    /// The clip that tape.txt in the settings folder names.
    pub fn open() -> Result<Box<dyn Source>, String> {
        let name = std::fs::read_to_string(crate::prefs::folder().join("tape.txt")).map_err(|e| e.to_string())?;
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
