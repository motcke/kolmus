//! The microphones, as the Mac has them.

use block2::RcBlock;
use kolmus_core::mic::{Device, FRAME, Source, System};
use kolmus_core::speech::RATE;
use objc2::runtime::Bool;
use objc2_audio_toolbox::*;
use objc2_av_foundation::{AVAuthorizationStatus, AVCaptureDevice, AVMediaTypeAudio};
use objc2_core_audio::*;
use objc2_core_audio_types::*;
use objc2_core_foundation::{CFRetained, CFString};
use std::ffi::c_void;
use std::ptr::{NonNull, null, null_mut};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

const BUFFERS: usize = 6;

#[cfg(not(feature = "tape"))]
pub const SYSTEM: System = REAL;
#[cfg(feature = "tape")]
pub const SYSTEM: System = kolmus_core::mic::tape::SYSTEM;
#[cfg_attr(feature = "tape", allow(dead_code))]
const REAL: System = System { list, default, open };

const EVERYWHERE: u32 = kAudioObjectPropertyScopeGlobal;

/// So many of what this is made of, or fewer.
fn get<T: Clone>(object: AudioObjectID, what: u32, scope: u32, empty: T) -> Vec<T> {
    let mut address = AudioObjectPropertyAddress { mSelector: what, mScope: scope, mElement: kAudioObjectPropertyElementMain };
    let (address, mut bytes) = (NonNull::from(&mut address), 0u32);
    unsafe {
        if AudioObjectGetPropertyDataSize(object, address, 0, null(), NonNull::from(&mut bytes)) != 0 {
            return Vec::new();
        }
        let mut v = vec![empty; bytes as usize / size_of::<T>()];
        if v.is_empty() || AudioObjectGetPropertyData(object, address, 0, null(), NonNull::from(&mut bytes), NonNull::new_unchecked(v.as_mut_ptr()).cast()) != 0 {
            return Vec::new();
        }
        v.truncate(bytes as usize / size_of::<T>());
        v
    }
}

fn text(object: AudioObjectID, what: u32) -> Option<String> {
    let p = get(object, what, EVERYWHERE, null_mut::<CFString>()).pop().and_then(NonNull::new)?;
    // SAFETY: what CoreAudio gives here is ours to release
    Some(unsafe { CFRetained::from_raw(p) }.to_string())
}

fn device(d: AudioObjectID) -> Option<Device> {
    Some(Device { id: text(d, kAudioDevicePropertyDeviceUID)?, name: text(d, kAudioObjectPropertyName)? })
}

fn list() -> Vec<Device> {
    let hears = |d: &AudioObjectID| !get(*d, kAudioDevicePropertyStreams, kAudioObjectPropertyScopeInput, 0u32).is_empty();
    let hidden = |d: &AudioObjectID| get(*d, kAudioDevicePropertyIsHidden, EVERYWHERE, 0u32).pop().is_some_and(|h| h != 0);
    let all = get(kAudioObjectSystemObject as u32, kAudioHardwarePropertyDevices, EVERYWHERE, 0u32);
    // while recording there is one more, that macOS makes for this program
    all.into_iter().filter(|d| hears(d) && !hidden(d)).filter_map(device).filter(|d| !d.id.starts_with("CADefaultDeviceAggregate")).collect()
}

fn default() -> Option<Device> {
    get(kAudioObjectSystemObject as u32, kAudioHardwarePropertyDefaultInputDevice, EVERYWHERE, 0u32).pop().filter(|d| *d != 0).and_then(device)
}

#[derive(Clone, Copy, PartialEq)]
pub enum Access {
    Yes,
    No,
    /// The user was not asked yet.
    Unasked,
}

pub fn access() -> Access {
    if cfg!(feature = "tape") {
        return Access::Yes;
    }
    let Some(audio) = (unsafe { AVMediaTypeAudio }) else { return Access::Yes };
    match unsafe { AVCaptureDevice::authorizationStatusForMediaType(audio) } {
        AVAuthorizationStatus::Authorized => Access::Yes,
        AVAuthorizationStatus::NotDetermined => Access::Unasked,
        _ => Access::No,
    }
}

/// Makes macOS ask the user.
pub fn request() {
    if let Some(audio) = unsafe { AVMediaTypeAudio } {
        unsafe { AVCaptureDevice::requestAccessForMediaType_completionHandler(audio, &RcBlock::new(|_: Bool| {})) };
    }
}

struct Queue {
    queue: AudioQueueRef,
    heard: Receiver<Vec<i16>>,
    /// What the callback sends to. macOS holds a pointer to it until the queue is gone.
    tell: *mut Sender<Vec<i16>>,
}

unsafe extern "C-unwind" fn arrived(tell: *mut c_void, queue: AudioQueueRef, buffer: AudioQueueBufferRef, _: NonNull<objc2_core_audio_types::AudioTimeStamp>, _: u32, _: *const AudioStreamPacketDescription) {
    // SAFETY: the pointer given in open(), and a buffer that macOS filled
    unsafe {
        let (tell, b) = (&*(tell as *const Sender<Vec<i16>>), &*buffer);
        let pcm = std::slice::from_raw_parts(b.mAudioData.as_ptr() as *const i16, b.mAudioDataByteSize as usize / 2).to_vec();
        if tell.send(pcm).is_ok() {
            AudioQueueEnqueueBuffer(queue, buffer, 0, null());
        }
    }
}

fn open(id: Option<&str>) -> Result<Box<dyn Source>, String> {
    match access() {
        Access::Yes => {}
        Access::No => return Err("אין לקולמוס גישה למיקרופון. פותחים אותה בהגדרות המערכת, תחת פרטיות ואבטחה, מיקרופון.".into()),
        Access::Unasked => {
            request();
            return Err("צריך לאשר לקולמוס גישה למיקרופון, ואז לנסות שוב.".into());
        }
    }
    let check = |code: i32| if code == 0 { Ok(()) } else { Err(format!("המיקרופון לא נפתח (שגיאה {code}). בדוק איזה מיקרופון נבחר בהגדרות הקול.")) };
    let mut format = AudioStreamBasicDescription {
        mSampleRate: RATE as f64,
        mFormatID: kAudioFormatLinearPCM,
        mFormatFlags: kAudioFormatFlagIsSignedInteger | kAudioFormatFlagIsPacked,
        mBytesPerPacket: 2,
        mFramesPerPacket: 1,
        mBytesPerFrame: 2,
        mChannelsPerFrame: 1,
        mBitsPerChannel: 16,
        mReserved: 0,
    };
    let (tell, heard) = channel();
    let mut q = Queue { queue: null_mut(), heard, tell: Box::into_raw(Box::new(tell)) };
    unsafe {
        check(AudioQueueNewInput(NonNull::from(&mut format), Some(arrived), q.tell.cast(), None, None, 0, NonNull::from(&mut q.queue)))?;
        if let Some(i) = id {
            let uid = CFString::from_str(i);
            let p: *const CFString = &*uid;
            check(AudioQueueSetProperty(q.queue, kAudioQueueProperty_CurrentDevice, NonNull::from(&p).cast(), size_of_val(&p) as u32))?;
        }
        for _ in 0..BUFFERS {
            let mut b: AudioQueueBufferRef = null_mut();
            check(AudioQueueAllocateBuffer(q.queue, FRAME as u32 * 2, NonNull::from(&mut b)))?;
            check(AudioQueueEnqueueBuffer(q.queue, b, 0, null()))?;
        }
        check(AudioQueueStart(q.queue, null()))?;
    }
    Ok(Box::new(q))
}

impl Source for Queue {
    fn read(&mut self) -> Result<Vec<i16>, String> {
        self.heard.recv_timeout(Duration::from_secs(3)).map_err(|_| "המיקרופון הפסיק לענות.".into())
    }
}

impl Drop for Queue {
    fn drop(&mut self) {
        unsafe {
            if !self.queue.is_null() {
                AudioQueueStop(self.queue, true);
                AudioQueueDispose(self.queue, true);
            }
            drop(Box::from_raw(self.tell));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What there is depends on the computer, so this mostly tells.
    #[test]
    fn microphones() {
        println!("microphones: {:?}, the system's: {:?}", list(), default());
        assert!(default().is_none_or(|d| list().contains(&d)));
        for d in list() {
            assert!(!d.name.is_empty() && !d.id.is_empty(), "{d:?}");
            if allowed() {
                let r = open(Some(&d.id)).and_then(|mut m| m.read()).map(|p| p.len());
                println!("  {}: {r:?}", d.name);
            }
        }
    }

    /// Whether what runs the test may use the microphone. Never asks.
    fn allowed() -> bool {
        unsafe { AVMediaTypeAudio.is_some_and(|a| AVCaptureDevice::authorizationStatusForMediaType(a) == AVAuthorizationStatus::Authorized) }
    }
}
