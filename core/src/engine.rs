//! Microphone to text. One thread records, so nothing is lost while the model loads; one thread recognizes. What they
//! have to say waits in a channel, and the main thread is woken.

use crate::speech::{self, Speech};
use crate::mic::{self, Device, System};
use crate::ui::fill;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, Sender, channel};

pub enum News {
    /// The microphone is open. `instead`: it is not the chosen one, which is not connected.
    Opened { id: u32, name: String, instead: bool },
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
    news: Out,
    count: u32,
    system: System,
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

#[derive(Clone)]
struct Out {
    to: Sender<News>,
    wake: fn(),
}

impl Out {
    fn tell(&self, n: News) {
        if self.to.send(n).is_ok() {
            (self.wake)();
        }
    }
}

impl Engine {
    pub fn new(system: System, wake: fn()) -> (Engine, Receiver<News>) {
        let ((jobs, todo), (to, heard)) = (channel(), channel());
        let news = Out { to, wake };
        let out = news.clone();
        std::thread::spawn(move || recognize(todo, out));
        (Engine { jobs, news, count: 0, system }, heard)
    }

    pub fn warm(&self, choice: &str) {
        let _ = self.jobs.send(Job::Warm(choice.into()));
    }

    pub fn start(&mut self, choice: &str, words: String, microphone: Option<Device>) -> Take {
        self.count += 1;
        let id = self.count;
        let take = Take { id, stop: Arc::default(), cancelled: Arc::default() };
        let _ = self.jobs.send(Job::Start { id, choice: choice.into(), words, cancelled: take.cancelled.clone() });
        let (stop, jobs, news, system) = (take.stop.clone(), self.jobs.clone(), self.news.clone(), self.system);
        std::thread::spawn(move || {
            let audio = |pcm| {
                let _ = jobs.send(Job::Audio(id, pcm));
            };
            let opened = system.open(microphone.as_ref()).and_then(|mut o| {
                news.tell(News::Opened { id, name: o.name, instead: o.instead });
                mic::record(&mut *o.source, &stop, audio)
            });
            match opened {
                Ok(mute) => drop(jobs.send(Job::End { id, mute })),
                Err(why) => news.tell(News::Failed { id, why }),
            }
        });
        take
    }
}

fn recognize(todo: Receiver<Job>, out: Out) {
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
                        Ok(true) => out.tell(News::Heard { id, all: s.all().into(), sure: s.sure().into() }),
                        Ok(false) => {}
                        Err(why) => failed = Some((id, why)),
                    }
                }
            }
            Job::End { id, mute } => {
                if let Some((_, mut s, _)) = open.take_if(|o| o.0 == id) {
                    match s.finish() {
                        Ok(()) => out.tell(News::Done { id, all: s.all().into(), mute }),
                        Err(why) => failed = Some((id, why)),
                    }
                }
            }
        }
        if let Some((id, why)) = failed {
            open = None;
            out.tell(News::Failed { id, why: fill("dictation.failed", &[("why", &why)]) });
        }
    }
}
