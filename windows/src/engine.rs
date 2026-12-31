//! Microphone to text. One thread records, so nothing is lost while the model loads; one thread recognizes. What they
//! have to say waits in a channel, and a message wakes the main window.

use crate::speech::{self, Speech};
use crate::{WM_NEWS, main_window, mic};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, Sender, channel};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

pub enum News {
    /// The text so far, and the part of it that stays for good.
    Heard { id: u32, all: String, sure: String },
    Done { id: u32, all: String, mute: bool },
    Failed { id: u32, why: String },
}

enum Job {
    Warm(String),
    Start { id: u32, choice: String, words: String, cancelled: Arc<AtomicBool> },
    Audio(u32, Vec<f32>),
    End { id: u32, mute: bool },
}

pub struct Engine {
    jobs: Sender<Job>,
    news: Sender<News>,
    count: u32,
}

/// One dictation. Dropped without finish(), it is cancelled, and nothing more is heard of it.
pub struct Take {
    pub id: u32,
    stop: Arc<AtomicBool>,
    cancelled: Arc<AtomicBool>,
}

impl Take {
    pub fn finish(&self) {
        self.stop.store(true, Relaxed);
    }
}

impl Drop for Take {
    fn drop(&mut self) {
        self.cancelled.store(true, Relaxed);
        self.stop.store(true, Relaxed);
    }
}

fn tell(to: &Sender<News>, n: News) {
    if to.send(n).is_ok() {
        let _ = unsafe { PostMessageW(Some(main_window()), WM_NEWS, WPARAM(0), LPARAM(0)) };
    }
}

impl Engine {
    pub fn new() -> (Engine, Receiver<News>) {
        let ((jobs, todo), (news, heard)) = (channel(), channel());
        let out = news.clone();
        std::thread::spawn(move || recognize(todo, out));
        (Engine { jobs, news, count: 0 }, heard)
    }

    pub fn warm(&self, choice: &str) {
        let _ = self.jobs.send(Job::Warm(choice.into()));
    }

    pub fn start(&mut self, choice: &str, words: String) -> Take {
        self.count += 1;
        let id = self.count;
        let take = Take { id, stop: Arc::default(), cancelled: Arc::default() };
        let _ = self.jobs.send(Job::Start { id, choice: choice.into(), words, cancelled: take.cancelled.clone() });
        let (stop, jobs, news) = (take.stop.clone(), self.jobs.clone(), self.news.clone());
        std::thread::spawn(move || {
            let audio = |pcm| {
                let _ = jobs.send(Job::Audio(id, pcm));
            };
            match mic::record(&stop, audio) {
                Ok(mute) => drop(jobs.send(Job::End { id, mute })),
                Err(why) => tell(&news, News::Failed { id, why }),
            }
        });
        take
    }
}

fn recognize(todo: Receiver<Job>, out: Sender<News>) {
    let mut open: Option<(u32, Speech, Arc<AtomicBool>)> = None;
    for job in todo {
        if open.as_ref().is_some_and(|(_, _, cancelled)| cancelled.load(Relaxed)) {
            open = None;
        }
        let mut failed = None;
        match job {
            Job::Warm(choice) => drop(speech::warm(&choice)),
            Job::Start { id, choice, words, cancelled } => match Speech::new(&choice, &words) {
                Ok(s) => open = Some((id, s, cancelled)),
                Err(why) => failed = Some((id, why)),
            },
            Job::Audio(id, pcm) => {
                if let Some((_, s, _)) = open.as_mut().filter(|o| o.0 == id) {
                    match s.push(&pcm) {
                        Ok(true) => tell(&out, News::Heard { id, all: s.all().into(), sure: s.sure().into() }),
                        Ok(false) => {}
                        Err(why) => failed = Some((id, why)),
                    }
                }
            }
            Job::End { id, mute } => {
                if let Some((_, mut s, _)) = open.take_if(|o| o.0 == id) {
                    match s.finish() {
                        Ok(()) => tell(&out, News::Done { id, all: s.all().into(), mute }),
                        Err(why) => failed = Some((id, why)),
                    }
                }
            }
        }
        if let Some((id, why)) = failed {
            open = None;
            tell(&out, News::Failed { id, why: format!("התמלול נכשל: {why}") });
        }
    }
}
