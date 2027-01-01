//! GNOME: text goes in through IBus, the input methods that write Chinese and Japanese. For the length of a dictation Kolmus
//! is the input method in use, and then the one before it is back. So it writes in any layout, and while the user holds the
//! shortcut; it knows what is before the cursor; and keys come to it before the program in front.
//!
//! The words that may still change are shown as input methods show a word that is being written: underlined, and not yet in
//! the text. So nothing has to be deleted. They go in for good once they are sure.

use crate::chord::{self, Say};
use crate::hands::{Hands, Talk};
use crate::keys;
use gtk4::gio::{Cancellable, DBusCallFlags, DBusConnection, DBusConnectionFlags, DBusInterfaceInfo, DBusNodeInfo};
use gtk4::glib::{self, Variant, prelude::*};
use kolmus_core::dictation::Field;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

const BUS: &str = "org.freedesktop.IBus";
const PATH: &str = "/org/freedesktop/IBus";
const FACTORY: &str = "org.freedesktop.IBus.Factory";
const ENGINE: &str = "org.freedesktop.IBus.Engine";
const OURS: &str = "/il/kolmus/engine";
const NAME: &str = "kolmus";
/// What GNOME sets for a plain layout: keys go through it as they are.
const PLAIN: &str = "xkb:us::eng";

const BACKSPACE: (u32, u32) = (0xFF08, 14);
/// Ctrl, Alt and Super, as GNOME and as GTK say it.
const OTHERS: u32 = 4 | 8 | 64 | 1 << 26 | 1 << 28;
const RELEASED: u32 = 1 << 30;
/// What IBus says that a field is for.
const PASSWORD: u32 = 8;
const PIN: u32 = 9;

const WHAT: &str = r#"<node>
<interface name="org.freedesktop.IBus.Factory"><method name="CreateEngine"><arg type="s" direction="in"/><arg type="o" direction="out"/></method></interface>
<interface name="org.freedesktop.IBus.Engine">
<method name="ProcessKeyEvent"><arg type="u" direction="in"/><arg type="u" direction="in"/><arg type="u" direction="in"/><arg type="b" direction="out"/></method>
<method name="SetCursorLocation"><arg type="i" direction="in"/><arg type="i" direction="in"/><arg type="i" direction="in"/><arg type="i" direction="in"/></method>
<method name="ProcessHandWritingEvent"><arg type="ad" direction="in"/></method><method name="CancelHandWriting"><arg type="u" direction="in"/></method>
<method name="SetCapabilities"><arg type="u" direction="in"/></method>
<method name="PropertyActivate"><arg type="s" direction="in"/><arg type="u" direction="in"/></method>
<method name="PropertyShow"><arg type="s" direction="in"/></method><method name="PropertyHide"><arg type="s" direction="in"/></method>
<method name="CandidateClicked"><arg type="u" direction="in"/><arg type="u" direction="in"/><arg type="u" direction="in"/></method>
<method name="FocusIn"/><method name="FocusInId"><arg type="s" direction="in"/><arg type="s" direction="in"/></method>
<method name="FocusOut"/><method name="FocusOutId"><arg type="s" direction="in"/></method>
<method name="Reset"/><method name="Enable"/><method name="Disable"/><method name="PageUp"/><method name="PageDown"/><method name="CursorUp"/><method name="CursorDown"/>
<method name="SetSurroundingText"><arg type="v" direction="in"/><arg type="u" direction="in"/><arg type="u" direction="in"/></method>
<method name="PanelExtensionReceived"><arg type="v" direction="in"/></method><method name="PanelExtensionRegisterKeys"><arg type="v" direction="in"/></method>
<property name="ContentType" type="(uu)" access="write"/><property name="FocusId" type="(b)" access="read"/><property name="ActiveSurroundingText" type="(b)" access="read"/>
</interface>
<interface name="org.freedesktop.IBus.Service"><method name="Destroy"/></interface>
</node>"#;

#[derive(Default)]
struct State {
    connection: Option<DBusConnection>,
    /// It is the one in use.
    on: bool,
    /// A field that takes text has the keyboard.
    focused: bool,
    /// What the program told of the text before the cursor. None: it did not tell.
    before: Option<Option<char>>,
    /// It is for a password, or a PIN.
    secret: bool,
    /// What is shown, and may still change.
    tail: String,
    talk: Option<Talk>,
    /// A key that was an order, and is still to come up; or what ended the dictation a moment ago, and the key for that is
    /// still to come here.
    order: Option<u32>,
    ended: Option<Instant>,
}

#[derive(Clone, Default)]
struct Shared(Arc<(Mutex<State>, Condvar)>);

enum Job {
    Begin,
    Rest,
}

struct Method {
    shared: Shared,
    jobs: Sender<Job>,
}

type Extra = HashMap<String, Variant>;

fn ibus_text(s: &str) -> Variant {
    // one line under all of it
    let line = ("IBusAttribute", Extra::new(), 1u32, 1u32, 0u32, s.chars().count() as u32).to_variant();
    ("IBusText", Extra::new(), s, ("IBusAttrList", Extra::new(), vec![line]).to_variant()).to_variant()
}

/// What IBus is told about Kolmus.
fn component() -> Variant {
    let all = |name: &str, texts: &[&str]| [name.to_variant(), Extra::new().to_variant()].into_iter().chain(texts.iter().map(|s| s.to_variant())).collect::<Vec<_>>();
    let mut engine = all("IBusEngineDesc", &[NAME, "Kolmus", "Dictation", "other", "Apache-2.0", "Mordechai Alter", "il.kolmus", "default"]);
    engine.push(0u32.to_variant());
    engine.extend([""; 7].map(|s| s.to_variant()));
    let mut it = all("IBusComponent", &["il.kolmus.Engine", "Kolmus", env!("CARGO_PKG_VERSION"), "Apache-2.0", "Mordechai Alter", "https://kolmus.mordechai.dev", "", NAME]);
    it.extend([Vec::<Variant>::new().to_variant(), vec![Variant::tuple_from_iter(engine)].to_variant()]);
    Variant::tuple_from_iter(it)
}

/// Where IBus listens: it leaves a file for each screen.
fn address() -> Option<String> {
    if let Ok(a) = std::env::var("IBUS_ADDRESS") {
        return Some(a);
    }
    let base = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".config")))?;
    let wanted = format!("-unix-{}", std::env::var("WAYLAND_DISPLAY").ok()?);
    let mut files: Vec<_> = std::fs::read_dir(base.join("ibus/bus")).ok()?.flatten().filter_map(|f| Some((f.file_name().to_string_lossy().ends_with(&wanted), f.metadata().ok()?.modified().ok()?, f.path()))).collect();
    files.sort();
    std::fs::read_to_string(&files.pop()?.2).ok()?.lines().find_map(|l| l.strip_prefix("IBUS_ADDRESS=").map(String::from))
}

fn call(c: &DBusConnection, path: &str, interface: &str, method: &str, with: &Variant) -> Option<Variant> {
    c.call_sync(Some(BUS), path, interface, method, Some(with), None, DBusCallFlags::NONE, 3000, Cancellable::NONE).ok()
}

pub fn hands() -> Option<Box<dyn Hands>> {
    let shared = Shared::default();
    // GNOME starts it with itself. At login Kolmus may be there before it, and then connects at the first dictation
    let quiet = std::env::args().any(|a| a == crate::startup::QUIET);
    let gnome = std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|d| d.contains("GNOME"));
    let mut tries = if gnome { 8 } else { 1 };
    while !shared.connect() && !(gnome && quiet) {
        tries -= 1;
        if tries == 0 {
            return None;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    let (jobs, todo) = channel();
    let s = shared.clone();
    std::thread::spawn(move || s.switch(todo));
    Some(Box::new(Method { shared, jobs }))
}

impl Shared {
    fn state(&self) -> MutexGuard<'_, State> {
        self.0.0.lock().unwrap()
    }

    /// Changes the state, and wakes who waits for it.
    fn set(&self, f: impl FnOnce(&mut State)) {
        f(&mut self.state());
        self.0.1.notify_all();
    }

    /// Connects to IBus, and answers it from a thread.
    fn connect(&self) -> bool {
        if self.state().connection.as_ref().is_some_and(|c| !c.is_closed()) {
            return true;
        }
        let Some(address) = address() else { return false };
        let (tell, done) = channel();
        let shared = self.clone();
        std::thread::spawn(move || {
            let run = glib::MainLoop::new(Some(&glib::MainContext::new()), false);
            let _ = run.context().with_thread_default(|| {
                let c = shared.serve(&address);
                let ok = c.is_some();
                shared.set(|s| *s = State { connection: c, ..State::default() });
                let _ = tell.send(ok);
                if ok {
                    run.run();
                }
            });
        });
        done.recv_timeout(Duration::from_secs(5)).unwrap_or(false)
    }

    fn serve(&self, address: &str) -> Option<DBusConnection> {
        let c = DBusConnection::for_address_sync(address, DBusConnectionFlags::AUTHENTICATION_CLIENT | DBusConnectionFlags::MESSAGE_BUS_CONNECTION, None, Cancellable::NONE).ok()?;
        c.set_exit_on_close(false);
        let all = DBusNodeInfo::for_xml(WHAT).expect("our own description");
        for (path, name) in [("/org/freedesktop/IBus/Factory", FACTORY), (OURS, ENGINE), (OURS, "org.freedesktop.IBus.Service")] {
            let what: DBusInterfaceInfo = all.lookup_interface(name)?;
            let s = self.clone();
            let id = c
                .register_object(path, &what)
                .method_call(move |_, _, _, _, method, with, answer| answer.return_value(s.asked(method, &with).as_ref()))
                .property(|_, _, _, _, name| (name == "ActiveSurroundingText",).to_variant()) // it wants to know what is before the cursor
                .set_property({
                    let s = self.clone();
                    move |_, _, _, _, name, v| {
                        if let Some((purpose, _)) = v.get::<(u32, u32)>().filter(|_| name == "ContentType") {
                            s.set(|s| s.secret = [PASSWORD, PIN].contains(&purpose));
                        }
                        true
                    }
                })
                .build();
            id.ok()?;
        }
        call(&c, PATH, BUS, "RegisterComponent", &(component(),).to_variant())?;
        Some(c)
    }

    fn emit(c: Option<&DBusConnection>, what: &str, with: Variant) {
        if let Some(c) = c {
            let _ = c.emit_signal(None, OURS, ENGINE, what, Some(&with));
            let _ = c.flush_sync(Cancellable::NONE);
        }
    }

    /// Puts what was only shown into the text.
    fn keep(s: &mut State) {
        if !s.tail.is_empty() {
            let c = s.connection.as_ref();
            Shared::emit(c, "UpdatePreeditText", (ibus_text(""), 0u32, false, 0u32).to_variant());
            Shared::emit(c, "CommitText", (ibus_text(&s.tail),).to_variant());
            s.tail.clear();
        }
    }

    /// IBus wants something of the engine.
    fn asked(&self, method: &str, with: &Variant) -> Option<Variant> {
        match method {
            "CreateEngine" => return Some((glib::variant::ObjectPath::try_from(OURS.to_string()).ok()?,).to_variant()),
            "ProcessKeyEvent" => {
                let (_, code, state) = with.get::<(u32, u32, u32)>().unwrap_or_default();
                return Some((self.key(code, state),).to_variant());
            }
            "FocusIn" | "FocusInId" => {
                // when no field has the keyboard, IBus says that one of its own does, the first that it made
                let c = self.state().connection.clone();
                let now = c.and_then(|c| call(&c, PATH, "org.freedesktop.DBus.Properties", "Get", &(BUS, "CurrentInputContext").to_variant()));
                let real = now.and_then(|v| v.child_value(0).as_variant()?.str().map(|p| !p.ends_with("InputContext_1"))).unwrap_or(true);
                self.set(|s| {
                    if s.focused != real {
                        s.before = None;
                    }
                    s.focused = real;
                });
            }
            "FocusOut" | "FocusOutId" | "Disable" => {
                let mut lost = false;
                self.set(|s| {
                    // what was shown is put in by the program itself
                    lost = s.focused && s.on && s.talk.is_some();
                    (s.focused, s.before, s.secret) = (false, None, false);
                    s.tail.clear();
                });
                if lost {
                    keys::say(Say::Touched);
                }
            }
            "Enable" => Shared::emit(self.state().connection.as_ref(), "RequireSurroundingText", ().to_variant()),
            // the cursor was moved, as by a click, in the middle of what was shown
            "Reset" => {
                let mut moved = false;
                self.set(|s| {
                    moved = !s.tail.is_empty();
                    s.tail.clear();
                });
                if moved {
                    keys::say(Say::Touched);
                }
            }
            "SetSurroundingText" => {
                let text = with.child_value(0).as_variant().and_then(|t| t.try_child_value(2)).and_then(|t| t.get::<String>());
                let at = with.child_value(1).get::<u32>().unwrap_or(0) as usize;
                if let Some(t) = text {
                    self.set(|s| s.before = Some(at.checked_sub(1).and_then(|i| t.chars().nth(i))));
                }
            }
            _ => {}
        }
        None
    }

    /// Whether to keep this key from the program in front. It is the same key that kolmus-keys hears, before or after.
    fn key(&self, code: u32, state: u32) -> bool {
        let mut s = self.state();
        if state & RELEASED != 0 {
            return s.order.take_if(|o| *o == code).is_some();
        }
        if s.order == Some(code) {
            return true; // held, and the keyboard repeats it
        }
        let key = code as u16;
        let mine = match s.talk {
            _ if chord::holds(key) || chord::nothing(key) => return false,
            Some(Talk::Hold) => [chord::SPACE, chord::ESC].contains(&key) || keys::TYPED.load(std::sync::atomic::Ordering::Relaxed),
            Some(Talk::Free) => state & OTHERS == 0,
            _ => state & OTHERS == 0 && s.ended.take().is_some_and(|t| t.elapsed() < Duration::from_millis(150)),
        };
        if mine {
            s.order = Some(code);
            s.ended = None;
        } else {
            Shared::keep(&mut s); // or it would come before the words
        }
        mine
    }

    /// Becomes the input method in use, and gives its place back. Apart, as IBus asks Kolmus things meanwhile.
    fn switch(&self, todo: Receiver<Job>) {
        let mut old = None;
        for job in todo {
            match job {
                Job::Begin if !self.state().on && self.connect() => {
                    let Some(c) = self.state().connection.clone() else { continue };
                    let now = call(&c, PATH, "org.freedesktop.DBus.Properties", "Get", &(BUS, "GlobalEngine").to_variant());
                    let name = now.and_then(|v| v.child_value(0).as_variant()?.as_variant()?.try_child_value(2)?.get::<String>());
                    old = name.filter(|n| n != NAME).or(old);
                    self.state().on = true;
                    if call(&c, PATH, BUS, "SetGlobalEngine", &(NAME,).to_variant()).is_none() {
                        self.set(|s| s.on = false);
                    }
                }
                Job::Rest if self.state().on => {
                    self.set(|s| {
                        Shared::keep(s);
                        s.on = false;
                    });
                    if let Some(c) = self.state().connection.clone() {
                        call(&c, PATH, BUS, "SetGlobalEngine", &(old.as_deref().unwrap_or(PLAIN),).to_variant());
                    }
                }
                _ => {}
            }
        }
    }
}

impl Hands for Method {
    fn begin(&self) {
        let _ = self.jobs.send(Job::Begin);
    }
    fn rest(&self) {
        let _ = self.jobs.send(Job::Rest);
    }
    fn talk(&self, t: Talk) {
        self.shared.set(|s| {
            let was = s.talk.replace(t);
            s.ended = (was == Some(Talk::Free) && t == Talk::No).then(Instant::now);
        });
    }
    /// It did not get there.
    fn undo(&self, _: bool) -> bool {
        true
    }
    /// IBus does not tell one window from another, but tells when the keyboard leaves one.
    fn front(&self) -> Option<isize> {
        self.shared.state().focused.then_some(1)
    }

    fn type_text(&self, delete: usize, text: &str) {
        self.shared.set(|s| {
            let more = delete.saturating_sub(s.tail.chars().count());
            for _ in 0..delete - more {
                s.tail.pop();
            }
            let c = s.connection.as_ref();
            if more > 0 && s.before.is_some() {
                Shared::emit(c, "UpdatePreeditText", (ibus_text(""), 0u32, false, 0u32).to_variant());
                Shared::emit(c, "DeleteSurroundingText", (-(more as i32), more as u32).to_variant());
            } else {
                // a program that tells nothing about its text, such as a terminal
                for state in std::iter::repeat_n([0, RELEASED], more).flatten() {
                    Shared::emit(c, "ForwardKeyEvent", (BACKSPACE.0, BACKSPACE.1, state).to_variant());
                }
            }
            s.tail += text;
            Shared::emit(c, "UpdatePreeditText", (ibus_text(&s.tail), s.tail.chars().count() as u32, !s.tail.is_empty(), 1u32).to_variant());
        });
    }

    fn unsure(&self, n: usize) {
        self.shared.set(|s| {
            let sure = s.tail.chars().count().saturating_sub(n);
            if sure > 0 {
                let rest = s.tail.chars().skip(sure).collect();
                let now = std::mem::replace(&mut s.tail, rest);
                let now: String = now.chars().take(sure).collect();
                let c = s.connection.as_ref();
                Shared::emit(c, "UpdatePreeditText", (ibus_text(""), 0u32, false, 0u32).to_variant());
                Shared::emit(c, "CommitText", (ibus_text(&now),).to_variant());
                if !s.tail.is_empty() {
                    Shared::emit(c, "UpdatePreeditText", (ibus_text(&s.tail), n as u32, true, 1u32).to_variant());
                }
            }
        });
    }

    fn look(&self) -> Receiver<Field> {
        let (tell, answer) = channel();
        let s = self.shared.clone();
        std::thread::spawn(move || {
            // first until a field is there, and then a moment for what is in it
            let until = |ready: fn(&State) -> bool, ms: u64| {
                let end = Instant::now() + Duration::from_millis(ms);
                let mut g = s.state();
                while !ready(&g) && Instant::now() < end {
                    g = s.0.1.wait_timeout(g, end.saturating_duration_since(Instant::now())).unwrap().0;
                }
                (g.focused, g.before)
            };
            let (focused, before) = if until(|s| s.focused, 450).0 { until(|s| s.before.is_some(), 120) } else { (false, None) };
            let _ = tell.send(Field { takes_text: focused, before, secret: s.state().secret });
        });
        answer
    }
}
