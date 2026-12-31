//! The microphone that Windows is set to, as 16 kHz mono.

use crate::speech::RATE;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};

const FRAME: usize = RATE / 20;
const LIMIT: usize = RATE * 60 * 15;

/// How loud it is now, 0 to 1, as the bits of an f32.
pub static LEVEL: AtomicU32 = AtomicU32::new(0);

/// Records until `stop`, and one frame more, for the end of the last word. Tells whether there was nothing but silence,
/// as when the microphone is blocked.
pub fn record(stop: &AtomicBool, mut hear: impl FnMut(Vec<f32>)) -> Result<bool, String> {
    let mut source = source::open()?;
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

#[cfg(not(feature = "tape"))]
mod source {
    use super::{FRAME, RATE};
    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::Media::Audio::*;
    use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};

    const BUFFERS: usize = 10;
    const SIZE: u32 = size_of::<WAVEHDR>() as u32;

    pub struct Source {
        mic: HWAVEIN,
        ready: HANDLE,
        // boxed: Windows writes to them until the reset in drop
        headers: Box<[WAVEHDR; BUFFERS]>,
        _pcm: Box<[[i16; FRAME]; BUFFERS]>,
        next: usize,
    }

    fn check(code: u32) -> Result<(), String> {
        match code {
            0 => Ok(()),
            2 | 6 => Err("לא מצאתי מיקרופון. בדוק בהגדרות הקול של Windows.".into()), // no such device, no driver
            _ => Err(format!("אין גישה למיקרופון (שגיאה {code}). בהגדרות Windows, תחת פרטיות ואבטחה, מיקרופון, צריך לאפשר גישה לאפליקציות שולחן העבודה.")),
        }
    }

    pub fn open() -> Result<Source, String> {
        let format = WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_PCM as u16,
            nChannels: 1,
            nSamplesPerSec: RATE as u32,
            nAvgBytesPerSec: RATE as u32 * 2,
            nBlockAlign: 2,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        unsafe {
            let ready = CreateEventW(None, false, false, None).map_err(|e| e.to_string())?;
            let mut mic = HWAVEIN::default();
            if let Err(e) = check(waveInOpen(Some(&mut mic), WAVE_MAPPER, &format, Some(ready.0 as usize), None, CALLBACK_EVENT)) {
                let _ = CloseHandle(ready);
                return Err(e);
            }
            let mut pcm = Box::new([[0i16; FRAME]; BUFFERS]);
            let mut headers = Box::new([WAVEHDR::default(); BUFFERS]);
            for (h, b) in headers.iter_mut().zip(pcm.iter_mut()) {
                h.lpData = windows::core::PSTR(b.as_mut_ptr().cast());
                h.dwBufferLength = FRAME as u32 * 2;
            }
            let mut s = Source { mic, ready, headers, _pcm: pcm, next: 0 };
            for h in s.headers.iter_mut() {
                check(waveInPrepareHeader(mic, h, SIZE))?;
                check(waveInAddBuffer(mic, h, SIZE))?;
            }
            check(waveInStart(mic))?;
            Ok(s)
        }
    }

    impl Source {
        pub fn read(&mut self) -> Result<Vec<i16>, String> {
            let h: *mut WAVEHDR = &mut self.headers[self.next];
            unsafe {
                // volatile: the driver sets it
                for _ in 0..40 {
                    if (&raw const (*h).dwFlags).read_volatile() & WHDR_DONE != 0 {
                        let n = (&raw const (*h).dwBytesRecorded).read_volatile() as usize / 2;
                        let p = (&raw const (*h).lpData).read_unaligned().0 as *const i16;
                        let pcm = std::slice::from_raw_parts(p, n.min(FRAME)).to_vec();
                        check(waveInAddBuffer(self.mic, h, SIZE))?;
                        self.next = (self.next + 1) % BUFFERS;
                        return Ok(pcm);
                    }
                    WaitForSingleObject(self.ready, 50);
                }
            }
            Err("המיקרופון הפסיק לענות.".into())
        }
    }

    impl Drop for Source {
        fn drop(&mut self) {
            unsafe {
                waveInReset(self.mic);
                for h in self.headers.iter_mut() {
                    waveInUnprepareHeader(self.mic, h, SIZE);
                }
                waveInClose(self.mic);
                let _ = CloseHandle(self.ready);
            }
        }
    }
}

/// For tests: a recording in place of the microphone, at the speed of life, and then silence.
#[cfg(feature = "tape")]
mod source {
    use super::{FRAME, RATE};
    use std::time::{Duration, Instant};

    pub struct Source {
        pcm: Vec<i16>,
        at: usize,
        start: Instant,
    }

    pub fn open() -> Result<Source, String> {
        let name = std::fs::read_to_string(crate::prefs::folder().join("tape.txt")).map_err(|e| e.to_string())?;
        let b = std::fs::read(name.trim()).map_err(|e| e.to_string())?;
        Ok(Source { pcm: b.chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect(), at: 0, start: Instant::now() })
    }

    impl Source {
        pub fn read(&mut self) -> Result<Vec<i16>, String> {
            let from = self.at;
            self.at += FRAME;
            let due = Duration::from_secs_f64(self.at as f64 / RATE as f64);
            std::thread::sleep(due.saturating_sub(self.start.elapsed()));
            Ok((from..self.at).map(|i| self.pcm.get(i).copied().unwrap_or(0)).collect())
        }
    }
}
