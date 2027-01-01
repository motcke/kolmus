//! The main thread: what connects Linux to the dictations in core/src/dictation.rs.

use crate::chord::{self, Say as Heard};
use crate::hands::{self, Talk};
pub use crate::menu::Do;
use crate::menu::{self, Icon};
use crate::pill::{self, Pill};
use crate::{field, keys, mic, settings, startup, wayland};
use gtk4::gio::ApplicationFlags;
use gtk4::glib::{self, ControlFlow, ExitCode};
use gtk4::prelude::*;
use gtk4::{gdk, gio};
use kolmus_core::dictation::{self, Dictations, Field, Say, Show};
use kolmus_core::prefs::{self, Prefs};
use kolmus_core::ui::{self, fill, t};
use kolmus_core::{curl, download::Piece, update};
use std::cell::{Cell, RefCell};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::Receiver;
use std::time::Duration;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const PAGE: &str = "https://github.com/motcke/kolmus/releases?q=linux&expanded=true";
pub const ID: &str = "il.kolmus";

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
    /// The strip moves only while there is something in it.
    static TICKING: Cell<bool> = const { Cell::new(false) };
    static ICON: RefCell<Option<ksni::blocking::Handle<Icon>>> = const { RefCell::new(None) };
}

/// The state of the main thread. Not to be held over a call that can bring another event in.
pub fn with<R>(f: impl FnOnce(&mut App) -> R) -> R {
    APP.with_borrow_mut(|a| f(a.as_mut().unwrap()))
}

/// From any thread.
pub fn on_main(f: impl FnOnce() + Send + 'static) {
    glib::idle_add_full(glib::Priority::HIGH, {
        let mut f = Some(f);
        move || {
            if let Some(f) = f.take() {
                f();
            }
            ControlFlow::Break
        }
    });
}

/// What a dictation needs of Linux.
struct Desktop;

impl dictation::Desktop for Desktop {
    const PASTE: &'static str = "Ctrl+V";
    fn front() -> Option<isize> {
        hands::get().front()
    }
    fn look() -> Receiver<Field> {
        hands::get().look()
    }
    fn live() -> bool {
        hands::get().live()
    }
    fn type_text(delete: usize, text: &str) {
        hands::get().type_text(delete, text);
    }
    fn unsure(n: usize) {
        hands::get().unsure(n);
    }
    fn clicked() -> bool {
        keys::clicked()
    }
    fn watch_clicks(_: bool) {}
    fn typed(yes: bool) {
        keys::typed(yes);
    }
    fn over(id: u32) {
        if keys::over(id) {
            hands::get().talk(Talk::No); // or the next keys would still be taken from the program in front
        }
    }
    fn copy(text: &str) -> bool {
        copy(text)
    }
}

pub struct App {
    pub prefs: Prefs,
    pill: Pill,
    dictations: Dictations<Desktop>,
}

impl App {
    pub fn settings_changed(&mut self) {
        self.prefs.save();
        keys::shortcut(self.prefs.shortcut);
        self.dictations.warm(&self.prefs);
        // the user may have set the first of these for the texts alone
        let system = glib::language_names().first().map_or(String::new(), |l| l.to_string());
        ui::set(&self.prefs.interface, &system);
        gtk4::Widget::set_default_direction(if ui::rtl() { gtk4::TextDirection::Rtl } else { gtk4::TextDirection::Ltr });
        on_main(refresh_icon);
    }

    /// Once a day, if the user wants it.
    pub fn look_for_updates(&mut self) {
        if !update::due(&self.prefs) {
            return;
        }
        std::thread::spawn(|| {
            let mut list = Vec::new();
            let mut take = |p: Piece| match p {
                Piece::Answer { status, .. } => status == 200,
                Piece::Bytes(b) => {
                    list.extend_from_slice(b);
                    list.len() < 1 << 24
                }
            };
            if curl::fetch(update::RELEASES, 0, &mut take).is_ok()
                && let Some(v) = update::newest(&String::from_utf8_lossy(&list), "linux")
            {
                on_main(move || with(|a| a.found(v)));
            }
        });
    }

    fn found(&mut self, newest: String) {
        if let Some(v) = update::found(&mut self.prefs, newest, VERSION) {
            self.note(&fill("linux.update", &[("version", &v)]));
            on_main(refresh_icon);
        }
    }

    fn show(&mut self, s: Option<Show>) {
        if s.is_some_and(|s| self.pill.show(s)) && !TICKING.replace(true) {
            glib::timeout_add_local(Duration::from_millis(pill::TICK as u64), || {
                let on = with(|a| a.pill.tick());
                TICKING.set(on);
                if on { ControlFlow::Continue } else { ControlFlow::Break }
            });
        }
        if self.dictations.idle() {
            hands::get().rest();
        }
    }

    fn key(&mut self, s: Heard) {
        let hands = hands::get();
        let say = match s {
            Heard::Start => {
                hands.begin();
                hands.talk(Talk::Hold);
                Say::Start
            }
            Heard::Free => {
                hands.talk(Talk::Free);
                Say::Free
            }
            Heard::Finish => {
                hands.talk(Talk::No);
                Say::Finish
            }
            Heard::FinishLetter | Heard::FinishOther => {
                hands.talk(Talk::No);
                if !hands.undo(s == Heard::FinishLetter) {
                    self.dictations.key(Say::Finish, &self.prefs);
                    hands.unsure(0);
                    self.dictations.key(Say::Touched, &self.prefs);
                    self.show(Some(Show::Busy));
                    return;
                }
                Say::Finish
            }
            Heard::Cancel => {
                hands.talk(Talk::No);
                Say::Cancel
            }
            Heard::Touched => {
                hands.unsure(0); // what is there stays as it is
                Say::Touched
            }
        };
        let show = self.dictations.key(say, &self.prefs);
        self.show(show);
    }

    /// Unless there is something more urgent to show.
    pub fn note(&mut self, s: &str) {
        if self.dictations.idle() {
            self.show(Some(Show::Note(s.into())));
        }
    }
}

/// The shortcut said something. Called from the thread that listens to the keys.
pub fn say(s: Heard) {
    on_main(move || {
        if s == Heard::Start {
            settings::stop_check();
        }
        with(|a| a.key(s));
    });
}

/// There is news of a dictation. Called from other threads.
fn wake() {
    on_main(|| {
        with(|a| {
            let show = a.dictations.news(&mut a.prefs);
            let over = a.dictations.idle() && show.is_some();
            a.show(show);
            if over {
                on_main(refresh_icon); // it has the last dictations
            }
        });
    });
}

fn refresh_icon() {
    ICON.with_borrow(|i| i.iter().for_each(menu::refresh));
}

/// Opens an address in the program that the system has for it.
fn launch(address: &str) {
    let _ = gio::AppInfo::launch_default_for_uri(address, gio::AppLaunchContext::NONE);
}
pub fn launch_file(file: &Path) {
    launch(&gio::File::for_path(file).uri());
}

fn copy(text: &str) -> bool {
    if hands::on_wayland() && wayland::copy(text, false) {
        return true;
    }
    // GNOME gives the clipboard only to a window that is in front, but takes it from any program of X11
    thread_local!(static X11: Option<gdk::Display> = std::env::var("DISPLAY").ok().and_then(|d| gdk::Display::open(Some(d.as_str()))));
    let other = X11.with(|d| d.as_ref().filter(|_| hands::on_wayland()).map(|d| d.clipboard()));
    let Some(c) = other.or_else(|| gdk::Display::default().map(|d| d.clipboard())) else { return false };
    c.set_text(text);
    true
}

/// Something was chosen in the menu.
pub fn act(what: Do) {
    match what {
        Do::Settings => open_settings(),
        Do::Exit => leave(|| std::process::exit(0)),
        Do::Download => launch(PAGE),
        Do::Recent(i) => {
            if let Some(t) = with(|a| a.prefs.recent.get(i).cloned()) {
                copy(&t);
            }
        }
        Do::Language(i) => {
            with(|a| {
                if let Some(c) = a.prefs.circle().get(i) {
                    a.prefs.choose(c);
                    a.settings_changed();
                }
            });
            settings::refresh();
        }
    }
}

fn leave(then: impl FnOnce() + 'static) {
    hands::get().rest();
    keys::stop();
    // IBus gets its place back on a thread
    glib::timeout_add_local_once(Duration::from_millis(150), then);
}

/// A new version was installed while this one runs, and the user opened it: it comes in the place of this one.
fn restart(new: PathBuf) {
    leave(move || {
        let why = Command::new(new).exec();
        eprintln!("{why}");
        std::process::exit(1);
    });
}

fn open_settings() {
    settings::open();
    settings::ask_about_updates();
}

fn start(app: &gtk4::Application, quiet: bool) {
    std::mem::forget(app.hold()); // it lives without a window
    let prefs = Prefs::load(&chord::NAMES);
    let (first, shortcut) = (prefs.first, prefs.shortcut);
    keys::shortcut(shortcut);
    APP.set(Some(App { prefs, pill: Pill::new(), dictations: Dictations::new(mic::SYSTEM, wake) }));
    with(|a| a.settings_changed());
    settings::ready(app);
    hands::get();
    field::listen();
    keys::listen();
    ICON.set(menu::show());
    if with(|a| a.prefs.first_login()) || startup::is_on() {
        startup::set(true); // the first time, and when the program may have moved
    }
    with(App::look_for_updates);
    glib::timeout_add_seconds_local(3600, || {
        with(App::look_for_updates);
        ControlFlow::Continue
    });
    glib::timeout_add_seconds_local(1, || {
        settings::tick();
        ControlFlow::Continue
    });
    // a moment for finding the keyboard
    glib::timeout_add_local_once(Duration::from_millis(700), move || {
        if first || !quiet && settings::lacks() {
            open_settings();
        } else if !quiet {
            with(|a| {
                let name = chord::CHOICES[a.prefs.shortcut].1;
                a.note(&fill("ready", &[("keys", name)]));
            });
            settings::ask_about_updates();
        }
    });
}

pub fn run() {
    std::panic::set_hook(Box::new(|p| {
        let _ = std::fs::create_dir_all(prefs::folder());
        let _ = std::fs::write(prefs::folder().join("error.txt"), format!("{VERSION}\n{p}\n"));
        eprintln!("{p}");
    }));
    glib::set_application_name(t("app"));
    let app = gtk4::Application::new(Some(ID), ApplicationFlags::HANDLES_COMMAND_LINE);
    let started = Cell::new(false);
    app.connect_command_line(move |app, line| {
        let quiet = line.arguments().iter().any(|a| a == startup::QUIET);
        if !started.replace(true) {
            start(app, quiet);
        } else if let Some(new) = startup::replaced().filter(|_| !quiet) {
            restart(new);
        } else if !quiet {
            open_settings(); // it was opened again while it runs
        }
        ExitCode::SUCCESS
    });
    app.run();
}
