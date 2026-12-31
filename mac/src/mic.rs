//! The microphone that the Mac is set to.

use block2::RcBlock;
use kolmus_core::mic::{FRAME, Source};
use kolmus_core::speech::RATE;
use objc2::runtime::Bool;
use objc2_audio_toolbox::*;
use objc2_av_foundation::{AVAuthorizationStatus, AVCaptureDevice, AVMediaTypeAudio};
use objc2_core_audio_types::*;
use std::ffi::c_void;
use std::ptr::{NonNull, null, null_mut};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

const BUFFERS: usize = 6;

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

pub fn open() -> Result<Box<dyn Source>, String> {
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
