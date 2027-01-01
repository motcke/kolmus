//! Microphone to text. One thread records, so nothing is lost while the model loads; one thread recognizes. What they
//! have to say waits in a channel, and the main thread is woken.

use crate::speech::{self, Speech};
use crate::mic::{self, Device, System};
use crate::ui::fill;
use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, Sender, channel};

pub enum News {
    /// The microphone is open. `instead`: it is not the chosen one, which is not connected.
    Opened { id: u32, name: String, instead: bool },
    /// The text so far, and the part of it that stays for good.
    Heard { id: u32, all: String, sure: String },
    /// It is over. `why`: it ended by itself, before the user ended it, and `all` is what was heard until then.
    Done { id: u32, all: String, mute: bool, why: Option<String> },
}

enum Job {
    Warm(String),
    Start { id: u32, choice: String, words: String, cancelled: Arc<AtomicBool> },
    Audio(u32, Vec<f32>),
    /// Nothing more comes from the microphone: whether there was only silence, or what went wrong.
    End { id: u32, end: Result<bool, String> },
}

impl Job {
    fn id(&self) -> Option<u32> {
        match self {
            Job::Warm(_) => None,
            Job::Start { id, .. } | Job::Audio(id, _) | Job::End { id, .. } => Some(*id),
        }
    }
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
            let end = system.open(microphone.as_ref()).and_then(|mut o| {
                news.tell(News::Opened { id, name: o.name, instead: o.instead });
                mic::record(&mut *o.source, &stop, audio)
            });
            // also when it failed: what was heard until then is not lost
            let _ = jobs.send(Job::End { id, end });
        });
        take
    }
}

/// The dictation that is being recognized.
struct Open {
    id: u32,
    speech: Speech,
    cancelled: Arc<AtomicBool>,
}

/// One dictation after another. The next may start while the end of the one before it is still on its way from the
/// microphone, and then it waits.
fn recognize(todo: Receiver<Job>, out: Out) {
    let mut open: Option<Open> = None;
    let mut waiting = VecDeque::new();
    for job in todo {
        waiting.push_back(job);
        loop {
            open.take_if(|o| o.cancelled.load(Relaxed));
            let next = open.as_ref().map_or(Some(0), |o| waiting.iter().position(|j: &Job| j.id() == Some(o.id)));
            let Some(job) = next.and_then(|i| waiting.remove(i)) else { break };
            one(job, &mut open, &out);
        }
    }
}

fn one(job: Job, open: &mut Option<Open>, out: &Out) {
    let failed = |why: String| Some(fill("dictation.failed", &[("why", &why)]));
    match job {
        Job::Warm(choice) => drop(speech::warm(&choice)),
        Job::Start { cancelled, .. } if cancelled.load(Relaxed) => {}
        Job::Start { id, choice, words, cancelled } => match Speech::new(&choice, &words) {
            Ok(speech) => *open = Some(Open { id, speech, cancelled }),
            Err(why) => out.tell(News::Done { id, all: String::new(), mute: false, why: failed(why) }),
        },
        Job::Audio(id, pcm) => {
            let Some(o) = open.as_mut().filter(|o| o.id == id) else { return };
            match o.speech.push(&pcm) {
                Ok(true) => out.tell(News::Heard { id, all: o.speech.all().into(), sure: o.speech.sure().into() }),
                Ok(false) => {}
                Err(why) => {
                    out.tell(News::Done { id, all: o.speech.all().into(), mute: false, why: failed(why) });
                    *open = None;
                }
            }
        }
        Job::End { id, end } => {
            let Some(mut o) = open.take_if(|o| o.id == id) else { return };
            let last = o.speech.finish();
            let (mute, why) = match (end, last) {
                (Err(why), _) => (false, Some(why)),
                (Ok(_), Err(why)) => (false, failed(why)),
                (Ok(mute), Ok(())) => (mute, None),
            };
            out.tell(News::Done { id, all: o.speech.all().into(), mute, why });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mic::{Device, FRAME, Source};
    use std::time::Duration;

    /// A microphone that is slow to open, hears nothing, and breaks after so many frames.
    struct Slow(u32);
    impl Source for Slow {
        fn read(&mut self) -> Result<Vec<i16>, String> {
            std::thread::sleep(Duration::from_millis(20));
            self.0 = self.0.checked_sub(1).ok_or("unplugged")?;
            Ok(vec![0; FRAME])
        }
    }
    const SYSTEM: System = System {
        list: || vec![Device { id: "breaks".into(), name: "?".into() }],
        default: || None,
        open: |id| {
            std::thread::sleep(Duration::from_millis(150));
            Ok(Box::new(Slow(if id.is_some() { 5 } else { u32::MAX })))
        },
    };

    fn next(news: &Receiver<News>) -> (u32, bool, Option<String>) {
        loop {
            if let News::Done { id, mute, why, .. } = news.recv_timeout(Duration::from_secs(60)).expect("it never ended") {
                return (id, mute, why);
            }
        }
    }

    #[test]
    fn one_right_after_another() {
        let (mut e, news) = Engine::new(SYSTEM, || {});
        let a = e.start("he", String::new(), None);
        a.finish();
        let b = e.start("he", String::new(), None); // the microphone of the first is not even open yet
        b.finish();
        assert_eq!([next(&news), next(&news)], [(1, true, None), (2, true, None)], "both end, and in their order");
        // one that was cancelled is not waited for
        let c = e.start("he", String::new(), None);
        let d = e.start("he", String::new(), None);
        drop(c);
        d.finish();
        assert_eq!(next(&news), (4, true, None));
    }

    #[test]
    fn a_microphone_that_breaks() {
        let (mut e, news) = Engine::new(SYSTEM, || {});
        let _a = e.start("he", String::new(), (SYSTEM.list)().pop());
        assert_eq!(next(&news), (1, false, Some("unplugged".into())));
    }
}
