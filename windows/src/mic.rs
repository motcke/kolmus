//! The microphone that Windows is set to.

use kolmus_core::mic::{FRAME, Source};
use kolmus_core::speech::RATE;
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};

const BUFFERS: usize = 10;
const SIZE: u32 = size_of::<WAVEHDR>() as u32;

struct WaveIn {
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

pub fn open() -> Result<Box<dyn Source>, String> {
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
        let mut s = WaveIn { mic, ready, headers, _pcm: pcm, next: 0 };
        for h in s.headers.iter_mut() {
            check(waveInPrepareHeader(mic, h, SIZE))?;
            check(waveInAddBuffer(mic, h, SIZE))?;
        }
        check(waveInStart(mic))?;
        Ok(Box::new(s))
    }
}

impl Source for WaveIn {
    fn read(&mut self) -> Result<Vec<i16>, String> {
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

impl Drop for WaveIn {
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
