//! The microphones, as Windows has them.

use kolmus_core::mic::{Device, FRAME, Source, System};
use kolmus_core::speech::RATE;
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, STGM_READ};
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};

#[cfg(not(feature = "tape"))]
pub const SYSTEM: System = REAL;
#[cfg(feature = "tape")]
pub const SYSTEM: System = kolmus_core::mic::tape::SYSTEM;
#[cfg_attr(feature = "tape", allow(dead_code))]
const REAL: System = System { list, default, open };

/// On a thread of its own, since COM has its rules for each.
fn ask<R: Send + Default + 'static>(what: fn(&IMMDeviceEnumerator) -> windows::core::Result<R>) -> R {
    let answer = std::thread::spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let r = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).and_then(|e| what(&e));
        CoUninitialize();
        r.unwrap_or_default()
    });
    answer.join().unwrap_or_default()
}

fn device(d: &IMMDevice) -> windows::core::Result<Device> {
    unsafe {
        let p = d.GetId()?;
        let id = p.to_string().unwrap_or_default();
        CoTaskMemFree(Some(p.0.cast()));
        let name = d.OpenPropertyStore(STGM_READ)?.GetValue(&PKEY_Device_FriendlyName)?.to_string();
        Ok(Device { id, name })
    }
}

fn list() -> Vec<Device> {
    ask(|e| unsafe {
        let all = e.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE)?;
        Ok((0..all.GetCount()?).filter_map(|i| all.Item(i).and_then(|d| device(&d)).ok()).collect())
    })
}

fn default() -> Option<Device> {
    ask(|e| unsafe { e.GetDefaultAudioEndpoint(eCapture, eConsole).and_then(|d| device(&d)).map(Some) })
}

/// The number that waveIn has for it.
fn number(id: &str) -> Option<u32> {
    // from mmddk.h, which the windows crate does not have
    const DRV_QUERYFUNCTIONINSTANCEID: u32 = 0x0800 + 17;
    (0..unsafe { waveInGetNumDevs() }).find(|i| {
        let mut b = [0u16; 512];
        let to = Some(HWAVEIN(*i as usize as _));
        let r = unsafe { waveInMessage(to, DRV_QUERYFUNCTIONINSTANCEID, Some(b.as_mut_ptr() as usize), Some(size_of_val(&b))) };
        let end = b.iter().position(|c| *c == 0).unwrap_or(0);
        r == 0 && String::from_utf16_lossy(&b[..end]).eq_ignore_ascii_case(id)
    })
}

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
        _ => {
            let whom = if crate::package::inside() { "לקולמוס" } else { "לאפליקציות שולחן העבודה" };
            Err(format!("אין גישה למיקרופון (שגיאה {code}). בהגדרות Windows, תחת פרטיות ואבטחה, מיקרופון, צריך לאפשר גישה {whom}."))
        }
    }
}

fn open(id: Option<&str>) -> Result<Box<dyn Source>, String> {
    // mapped: Windows changes the sound to our format, also for one that was chosen
    let (which, how) = match id {
        None => (WAVE_MAPPER, CALLBACK_EVENT),
        Some(i) => (number(i).ok_or("המיקרופון שנבחר לא נפתח. כדאי לנתק ולחבר אותו, או לבחור אחר בהגדרות.")?, CALLBACK_EVENT | WAVE_MAPPED),
    };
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
        if let Err(e) = check(waveInOpen(Some(&mut mic), which, &format, Some(ready.0 as usize), None, how)) {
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

#[cfg(test)]
mod tests {
    use super::*;

    /// What there is depends on the computer, so this only tells, and checks that both of Windows' ways agree.
    #[test]
    fn microphones() {
        println!("microphones: {:?}, the system's: {:?}", list(), default());
        for d in list() {
            assert!(!d.name.is_empty() && number(&d.id).is_some(), "{d:?}");
            let r = open(Some(&d.id)).and_then(|mut m| m.read()).map(|p| p.len());
            println!("  {}: {r:?}", d.name);
        }
        assert!(default().is_none_or(|d| list().contains(&d)));
    }
}
