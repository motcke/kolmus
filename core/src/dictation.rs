//! Each dictation, from the shortcut to the text in the field.

use crate::engine::{Engine, News, Take};
use crate::mic::System;
use crate::prefs::Prefs;
use crate::text;
use crate::ui::{fill, t};
use std::marker::PhantomData;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

/// What the shortcut has to say.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Say {
    Start,
    /// From now on without holding.
    Free,
    Finish,
    Cancel,
    /// A key or a click that may have moved the cursor or changed the text.
    Touched,
}

/// What the strip on the screen has to show.
#[derive(Clone, Debug, PartialEq)]
pub enum Show {
    Nothing,
    /// Listening. `free`: without holding the keys. `tell`: that Space does it. `text`: what was heard, when it cannot
    /// go into a field.
    Listen { free: bool, tell: bool, text: String },
    Busy,
    Note(String),
}

/// Tells the shortcut that a dictation ended by itself, or it would go on as if the user were still talking. The keys are
/// heard on another thread, which may already be in the next dictation: hence the numbers. The first dictation is 1.
pub struct Over {
    started: AtomicU32,
    over: AtomicU32,
}

impl Over {
    #[allow(clippy::new_without_default)]
    pub const fn new() -> Over {
        Over { started: AtomicU32::new(0), over: AtomicU32::new(0) }
    }
    /// The shortcut started a dictation. On the thread of the keys.
    pub fn start(&self) {
        self.started.fetch_add(1, Relaxed);
    }
    pub fn end(&self, id: u32) {
        self.over.store(id, Relaxed);
    }
    /// Whether this is the last one that the shortcut started.
    pub fn last(&self, id: u32) -> bool {
        id == self.started.load(Relaxed)
    }
    /// Whether the last one that the shortcut started is over. Told once.
    pub fn take(&self) -> bool {
        let id = self.over.swap(0, Relaxed);
        id != 0 && self.last(id)
    }
}

/// What is around the cursor. Many programs tell little or nothing, so all of it is a hint: without an answer the text is
/// typed anyway.
#[derive(Clone, Copy, Debug)]
pub struct Field {
    /// False when the focus is surely not on something to type in: a button, a list, a page that is only read. There
    /// letters are commands.
    pub takes_text: bool,
    /// The character before the cursor. Outer None: unknown. Inner None: the text starts here.
    pub before: Option<Option<char>>,
    /// It is for a password. What is said there is typed, and not kept.
    pub secret: bool,
}

impl Default for Field {
    fn default() -> Field {
        Field { takes_text: true, before: None, secret: false }
    }
}

/// What a dictation needs of the system it is on.
pub trait Desktop {
    /// The keys that paste, for people.
    const PASTE: &'static str;
    /// The window in front, or the program, by a number.
    fn front() -> Option<isize>;
    /// Asks what is around the cursor. The answer may take a while.
    fn look() -> Receiver<Field>;
    /// Whether text can go in while the user talks. If not, it goes in at the end, and the strip shows it until then.
    fn live() -> bool {
        true
    }
    /// Deletes so many characters before the cursor, and types.
    fn type_text(delete: usize, text: &str);
    /// How many of the characters that were typed last may still change.
    fn unsure(_: usize) {}
    /// Whether a mouse button is down, or went down since the last time this was asked.
    fn clicked() -> bool;
    /// Clicks are only listened to while they matter: from the first word until the cursor may have moved.
    fn watch_clicks(on: bool);
    /// Whether text of the current dictation is already in the field.
    fn typed(yes: bool);
    /// This dictation ended by itself, while the user was talking: for the shortcut it is over too. See Over.
    fn over(id: u32);
    /// False when the clipboard did not take it.
    fn copy(text: &str) -> bool;
}

struct Dictation {
    take: Take,
    /// The languages.
    choice: String,
    began: Instant,
    /// The keys are up, and the last words are on their way.
    ending: bool,
    free: bool,
    /// Where the text goes: known once there is some.
    place: Option<Place>,
    look: Option<Receiver<Field>>,
    typed: String,
    before: String,
    /// The name of the microphone.
    microphone: String,
    /// Something to tell while listening.
    note: String,
}

struct Place {
    window: Option<isize>,
    /// Text can go in, and nothing moved the cursor since.
    open: bool,
    /// A space before the first word.
    space: bool,
    secret: bool,
}

pub struct Dictations<D: Desktop> {
    engine: Engine,
    news: Receiver<News>,
    list: Vec<Dictation>,
    /// Where the last dictation ended, and with what, as long as the cursor is still there.
    last: Option<(Option<isize>, char)>,
    /// The user was told that the chosen microphone is not connected. Once is enough, until it is back.
    told: bool,
    desktop: PhantomData<D>,
}

impl<D: Desktop> Dictations<D> {
    /// `wake` is called from other threads when there is something in news().
    pub fn new(system: System, wake: fn()) -> Dictations<D> {
        let (engine, news) = Engine::new(system, wake);
        Dictations { engine, news, list: Vec::new(), last: None, told: false, desktop: PhantomData }
    }

    /// Loads ahead of the first dictation.
    pub fn warm(&self, prefs: &Prefs) {
        self.engine.warm(&prefs.choice());
    }

    pub fn idle(&self) -> bool {
        self.list.is_empty()
    }

    /// What the strip has to show for the newest dictation.
    fn state(&self, prefs: &Prefs) -> Show {
        match self.list.last() {
            None => Show::Nothing,
            Some(d) if d.ending => Show::Busy,
            Some(d) => {
                let hidden = !D::live() || d.place.as_ref().is_some_and(|p| !p.open);
                Show::Listen { free: d.free, tell: prefs.tell_of_space(), text: if hidden && !d.before.is_empty() { d.before.clone() } else { d.note.clone() } }
            }
        }
    }

    /// None: nothing new to show.
    pub fn key(&mut self, say: Say, prefs: &Prefs) -> Option<Show> {
        match say {
            Say::Start => {
                self.finish();
                let choice = prefs.choice();
                let take = self.engine.start(&choice, text::context(&prefs.dictionary), prefs.microphone.clone());
                self.list.push(Dictation {
                    take,
                    choice,
                    began: Instant::now(),
                    ending: false,
                    free: false,
                    place: None,
                    look: Some(D::look()),
                    typed: String::new(),
                    before: String::new(),
                    microphone: String::new(),
                    note: String::new(),
                });
            }
            Say::Free => {
                if let Some(d) = self.list.last_mut() {
                    d.free = true;
                }
            }
            Say::Finish => self.finish(),
            Say::Cancel => {
                if let Some(mut d) = self.list.pop_if(|d| !d.ending) {
                    d.write::<D>("");
                }
            }
            Say::Touched => {
                // the cursor may be elsewhere now. A dictation with nothing written yet goes to the new place
                for d in &mut self.list {
                    match &mut d.place {
                        Some(p) if !d.typed.is_empty() => p.open = false,
                        p => (*p, d.look) = (None, None),
                    }
                }
                self.last = None;
                D::watch_clicks(!self.list.is_empty());
                return None;
            }
        }
        D::typed(false);
        D::watch_clicks(!self.list.is_empty() || self.last.is_some());
        Some(self.state(prefs))
    }

    fn finish(&mut self) {
        if let Some(d) = self.list.last_mut() {
            d.take.finish();
            d.ending = true;
        }
    }

    /// Takes all there is: only the newest text of each dictation matters. None: nothing new to show.
    pub fn news(&mut self, prefs: &mut Prefs) -> Option<Show> {
        let mut news = self.news.try_iter().collect::<Vec<_>>().into_iter().peekable();
        let mut show = None;
        while let Some(n) = news.next() {
            if matches!((&n, news.peek()), (News::Heard { id, .. }, Some(News::Heard { id: next, .. } | News::Done { id: next, .. })) if id == next) {
                continue;
            }
            if let Some(note) = self.one(n, prefs) {
                // unless there is something more urgent to show
                show = Some(note.filter(|_| self.list.is_empty()).map_or_else(|| self.state(prefs), Show::Note));
            }
        }
        show
    }

    /// Outer None: nothing changed. Inner: something to tell.
    fn one(&mut self, n: News, prefs: &mut Prefs) -> Option<Option<String>> {
        let (News::Opened { id, .. } | News::Heard { id, .. } | News::Done { id, .. }) = &n;
        let i = self.list.iter().position(|d| d.take.id == *id)?;
        let choice = self.list[i].choice.clone();
        let polish = |s: &str| text::polish(s, &prefs.dictionary, prefs.fillers, prefs.commands, &choice);
        let mut note = None;
        match n {
            News::Opened { name, instead, .. } => {
                let d = &mut self.list[i];
                if instead && !self.told {
                    d.note = fill("dictation.instead", &[("name", &short(&name))]);
                }
                d.microphone = name;
                self.told = instead;
            }
            News::Heard { all, sure, .. } => {
                let (now, sure) = (polish(&all), polish(&sure));
                if now.is_empty() {
                    return None;
                }
                let d = &mut self.list[i];
                if D::live() {
                    d.arrive::<D>(&now, self.last);
                    let sure = sure.split(' ').filter(|w| !w.is_empty()).count();
                    let plan = text::plan(&d.typed, &d.before, &now, sure);
                    if d.write::<D>(&plan) {
                        D::unsure(d.typed.split_inclusive(' ').skip(sure).map(|w| w.chars().count()).sum());
                    }
                }
                d.before = now;
            }
            News::Done { all, mute, why, .. } => {
                let mut now = polish(&all);
                let mut d = self.list.remove(i);
                if why.is_some() {
                    if !std::mem::replace(&mut d.ending, true) {
                        D::over(d.take.id);
                        D::typed(false);
                    }
                    if now.is_empty() {
                        now = std::mem::take(&mut d.before); // nothing that was heard is lost
                    }
                }
                if now.is_empty() {
                    d.write::<D>("");
                    if why.is_some() {
                        note = why;
                    } else if mute {
                        note = Some(fill("dictation.silence", &[("name", &short(&d.microphone))]));
                    } else if d.began.elapsed() > Duration::from_millis(1500) {
                        note = Some(fill("dictation.nothing", &[("name", &short(&d.microphone))]));
                    }
                } else {
                    d.arrive::<D>(&now, self.last);
                    let done = d.write::<D>(&now);
                    if done {
                        D::unsure(0);
                    }
                    let secret = d.place.as_ref().is_some_and(|p| p.secret);
                    prefs.remember(Some(&*now).filter(|_| !secret), d.free);
                    note = why;
                    if done {
                        self.last = d.place.as_ref().zip(now.chars().last()).map(|(p, c)| (p.window, c));
                    } else {
                        let end = if !D::copy(&now) {
                            t(if prefs.history && !secret { "dictation.stuck.kept" } else { "dictation.stuck" }).into()
                        } else {
                            fill(if d.typed.is_empty() { "dictation.nowhere" } else { "dictation.moved" }, &[("keys", D::PASTE)])
                        };
                        note = Some(note.map_or(end.clone(), |why| format!("{}. {end}", why.trim_end_matches('.'))));
                    }
                }
            }
        }
        D::watch_clicks(!self.list.is_empty() || self.last.is_some());
        Some(note)
    }
}

/// Names of microphones may be long, and the strip is not.
fn short(name: &str) -> String {
    if name.chars().count() <= 32 { name.into() } else { name.chars().take(31).chain(['…']).collect() }
}

impl Dictation {
    /// Finds out where the first words go.
    fn arrive<D: Desktop>(&mut self, first: &str, last: Option<(Option<isize>, char)>) {
        if self.place.is_some() {
            return;
        }
        D::clicked();
        let window = D::front();
        let look = self.look.take().unwrap_or_else(D::look);
        let f = look.recv_timeout(Duration::from_millis(600)).unwrap_or_default();
        let before = f.before.unwrap_or(last.filter(|l| l.0 == window).map(|l| l.1));
        self.place = Some(Place { window, open: f.takes_text && window.is_some(), space: text::spaced(before, first), secret: f.secret });
    }

    /// Makes the field say this instead of what is there from this dictation. False when it no longer can.
    fn write<D: Desktop>(&mut self, text: &str) -> bool {
        let Some(p) = &mut self.place else { return false };
        p.open = p.open && p.window == D::front() && (self.typed.is_empty() || !D::clicked());
        if !p.open {
            return false;
        }
        let (delete, add) = text::edit(&self.typed, text);
        // the space before the first word comes and goes with it
        let space = if p.space && self.typed.is_empty() && !text.is_empty() { " " } else { "" };
        let delete = delete + (p.space && text.is_empty() && !self.typed.is_empty()) as usize;
        D::type_text(delete, &format!("{space}{add}"));
        self.typed = text.into();
        D::typed(!self.ending && !text.is_empty());
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::sync::mpsc::{Sender, channel};

    /// What the desktop of the test is, and what was done to it.
    #[derive(Default)]
    struct Pc {
        field: String,
        clipboard: String,
        window: isize,
        secret: bool,
        stuck: bool,
        over: Vec<u32>,
    }
    thread_local!(static PC: RefCell<Pc> = RefCell::default());
    fn pc<R>(f: impl FnOnce(&mut Pc) -> R) -> R {
        PC.with_borrow_mut(f)
    }

    struct Desk;
    impl Desktop for Desk {
        const PASTE: &'static str = "Ctrl+V";
        fn front() -> Option<isize> {
            Some(pc(|p| p.window))
        }
        fn look() -> Receiver<Field> {
            let (tell, answer) = channel();
            tell.send(Field { takes_text: true, before: None, secret: pc(|p| p.secret) }).unwrap();
            answer
        }
        fn type_text(delete: usize, text: &str) {
            pc(|p| {
                let keep = p.field.chars().count() - delete;
                p.field = p.field.chars().take(keep).chain(text.chars()).collect();
            });
        }
        fn clicked() -> bool {
            false
        }
        fn watch_clicks(_: bool) {}
        fn typed(_: bool) {}
        fn over(id: u32) {
            pc(|p| p.over.push(id));
        }
        fn copy(text: &str) -> bool {
            pc(|p| {
                if !p.stuck {
                    p.clipboard = text.into();
                }
                !p.stuck
            })
        }
    }

    /// Dictations whose news come from the test. The microphone of them is never there.
    fn new() -> (Dictations<Desk>, Sender<News>, Prefs) {
        const NONE: System = System { list: Vec::new, default: || None, open: |_| Err("none".into()) };
        let (tell, news) = channel();
        let mut prefs = Prefs::load(&["a"]);
        (prefs.recent, prefs.history) = (Vec::new(), true);
        (Dictations { news, ..Dictations::new(NONE, || {}) }, tell, prefs)
    }
    fn heard(id: u32, s: &str) -> News {
        News::Heard { id, all: s.into(), sure: s.into() }
    }
    fn done(id: u32, s: &str, why: Option<&str>) -> News {
        News::Done { id, all: s.into(), mute: false, why: why.map(String::from) }
    }
    fn note(s: Option<Show>) -> String {
        match s {
            Some(Show::Note(s)) => s,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn what_was_heard_is_not_lost() {
        let _home = crate::prefs::tests::home();
        let (mut d, tell, mut prefs) = new();
        // the microphone was unplugged in the middle
        d.key(Say::Start, &prefs);
        tell.send(heard(1, "one two")).unwrap();
        d.news(&mut prefs);
        tell.send(done(1, "one two three", Some("Gone."))).unwrap();
        assert_eq!(note(d.news(&mut prefs)), "Gone.");
        assert_eq!(pc(|p| (p.field.clone(), p.over.clone())), ("one two three".into(), vec![1]));
        assert_eq!(prefs.recent, ["one two three"]);
        // and after the user went elsewhere. Even if the last words of it are lost
        d.key(Say::Start, &prefs);
        tell.send(heard(2, "four")).unwrap();
        d.news(&mut prefs);
        pc(|p| p.window = 5);
        tell.send(done(2, "", Some("Gone."))).unwrap();
        let end = fill("dictation.moved", &[("keys", "Ctrl+V")]);
        assert_eq!(note(d.news(&mut prefs)), format!("Gone. {end}"));
        assert_eq!((pc(|p| p.clipboard.clone()), &*prefs.recent[0]), ("four".into(), "four"));
        // the user had let go: the shortcut knows
        d.key(Say::Start, &prefs);
        d.key(Say::Finish, &prefs);
        tell.send(done(3, "", Some("Gone."))).unwrap();
        d.news(&mut prefs);
        assert_eq!(pc(|p| p.over.clone()), [1, 2]);
        assert!(d.idle());
    }

    #[test]
    fn passwords_and_a_clipboard_that_is_taken() {
        let _home = crate::prefs::tests::home();
        let (mut d, tell, mut prefs) = new();
        pc(|p| p.secret = true);
        d.key(Say::Start, &prefs);
        d.key(Say::Finish, &prefs);
        tell.send(done(1, "open sesame", None)).unwrap();
        d.news(&mut prefs);
        assert_eq!((pc(|p| p.field.clone()), prefs.recent.len()), ("open sesame".into(), 0));
        // it does not say that it was copied when it was not
        for (secret, text) in [(false, "dictation.stuck.kept"), (true, "dictation.stuck")] {
            pc(|p| (p.secret, p.stuck) = (secret, true));
            d.key(Say::Start, &prefs);
            let id = d.list[0].take.id;
            tell.send(heard(id, "one")).unwrap();
            d.news(&mut prefs);
            d.key(Say::Finish, &prefs);
            pc(|p| p.window += 1);
            tell.send(done(id, "one two", None)).unwrap();
            assert_eq!(note(d.news(&mut prefs)), t(text));
        }
        assert_eq!(prefs.recent, ["one two"]);
    }

    #[test]
    fn over() {
        let o = Over::new();
        assert!(!o.take());
        o.start();
        o.end(1);
        assert!(o.take() && !o.take());
        o.end(1);
        o.start(); // the user was faster
        assert!(!o.take());
    }
}
