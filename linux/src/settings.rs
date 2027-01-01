//! The settings window. Every change is saved as it is made. What keeps Kolmus from working is at its top.

use crate::app::{launch_file, with};
use crate::menu::{self, Item};
use crate::{app, chord, hands, keys, mic, startup};
use gtk4::glib::{self, ControlFlow};
use gtk4::prelude::*;
use gtk4::{Align, Application, Box as Row, Button, CheckButton, CssProvider, DropDown, Grid, Label, LevelBar, MenuButton, Orientation, Popover, ScrolledWindow, TextView, Window, WrapMode, gdk};
use kolmus_core::curl;
use kolmus_core::download::{Shelf, View};
use kolmus_core::mic::{Check, Choices, choices};
use kolmus_core::ui::{self, fill, t};
use kolmus_core::{lang, prefs};
use std::cell::{Cell, RefCell};
use std::time::Duration;

const WIDE: i32 = 760;
const STYLE: &str = "
.band { background: #ffcf33; color: #1d1a13; padding: 18px 24px; }
.band .name { font-size: 24px; font-weight: 700; }
.lack { padding: 14px 24px; background: alpha(#ffcf33, 0.22); }
.head { font-weight: 600; }
.soft { opacity: 0.72; }
.small button, button.small { padding: 2px 8px; min-height: 22px; }
.meter trough, .meter block { min-height: 6px; border-radius: 3px; }
.meter block.filled { background: #ffcf33; border-color: #e0b020; }
";

thread_local! {
    static APP: RefCell<Option<Application>> = const { RefCell::new(None) };
    static WINDOW: RefCell<Option<Window>> = const { RefCell::new(None) };
    /// What was missing when the window was last built.
    static LACKS: Cell<[bool; 2]> = const { Cell::new([false; 2]) };
    /// What the list of microphones says.
    static MICROPHONES: RefCell<Choices> = RefCell::default();
    static CHECKING: RefCell<Option<Check>> = const { RefCell::new(None) };
    static TICKING: Cell<bool> = const { Cell::new(false) };
    /// Shows how loud it is, and what there is to tell.
    static HEARD: RefCell<Option<(LevelBar, Label)>> = const { RefCell::new(None) };
    static SHELF: RefCell<Shelf> = RefCell::new(Shelf::new(curl::fetch));
    /// What it says, and its button.
    static MORE: RefCell<Option<(Label, Button)>> = const { RefCell::new(None) };
    static ASKING: Cell<bool> = const { Cell::new(false) };
}

pub fn ready(app: &Application) {
    APP.set(Some(app.clone()));
    let css = CssProvider::new();
    css.load_from_data(STYLE);
    if let Some(d) = gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(&d, &css, gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION);
    }
    Window::set_default_icon_name(app::ID);
}

/// The keyboard is not heard; there is no way to type.
fn missing() -> [bool; 2] {
    [!keys::hears(), hands::tied()]
}

pub fn lacks() -> bool {
    missing() != [false; 2]
}

fn is_open() -> bool {
    WINDOW.with_borrow(|w| w.as_ref().is_some_and(|w| w.is_visible()))
}

pub fn open() {
    let w = WINDOW.with_borrow_mut(|w| {
        w.get_or_insert_with(|| {
            let w = Window::builder().default_width(WIDE).resizable(false).hide_on_close(true).build();
            w.set_application(APP.with_borrow(|a| a.clone()).as_ref());
            w.connect_hide(|_| stop_check());
            w
        })
        .clone()
    });
    refresh();
    w.present();
}

/// Called once a second: what changes elsewhere shows here.
pub fn tick() {
    if !is_open() {
        return;
    }
    // a microphone may have been connected since
    let now = choices(mic::SYSTEM, with(|a| a.prefs.microphone.clone()).as_ref());
    if missing() != LACKS.get() || MICROPHONES.with_borrow(|m| (&m.names, &m.list) != (&now.names, &now.list)) {
        refresh();
    }
}

/// Asks once, in so many words, whether it may use the internet.
pub fn ask_about_updates() {
    if with(|a| a.prefs.updates.is_some()) || ASKING.replace(true) {
        return;
    }
    let w = Window::builder().title(t("update.title")).modal(true).resizable(false).build();
    w.set_application(APP.with_borrow(|a| a.clone()).as_ref());
    w.set_transient_for(WINDOW.with_borrow(|o| o.clone()).filter(|_| is_open()).as_ref());
    let all = Row::builder().orientation(Orientation::Vertical).spacing(18).margin_top(22).margin_bottom(22).margin_start(24).margin_end(24).build();
    let text = label(t("update.ask"), &[]);
    text.set_max_width_chars(56);
    all.append(&text);
    let row = Row::builder().spacing(10).halign(Align::End).build();
    let answer = |yes: bool| {
        let w = w.clone();
        move |_: &Button| {
            with(|a| {
                a.prefs.updates = Some(yes);
                a.prefs.save();
                a.look_for_updates();
            });
            w.close();
        }
    };
    let (no, yes) = (Button::with_label(t("update.no")), Button::with_label(t("update.yes")));
    no.connect_clicked(answer(false));
    yes.connect_clicked(answer(true));
    row.append(&no);
    row.append(&yes);
    all.append(&row);
    w.set_child(Some(&all));
    w.set_default_widget(Some(&no));
    w.connect_close_request(|_| {
        ASKING.set(false);
        refresh();
        glib::Propagation::Proceed
    });
    w.present();
    no.grab_focus();
}

fn label(s: &str, kinds: &[&str]) -> Label {
    let l = Label::builder().label(s).wrap(true).xalign(0.0).build();
    l.set_halign(Align::Fill);
    kinds.iter().for_each(|k| l.add_css_class(k));
    l
}

fn column() -> Row {
    Row::builder().orientation(Orientation::Vertical).spacing(6).hexpand(true).build()
}

fn list(names: &[String], at: usize, changed: impl Fn(usize) + 'static) -> DropDown {
    let d = DropDown::from_strings(&names.iter().map(|s| s.as_str()).collect::<Vec<_>>());
    d.set_selected(at as u32);
    d.connect_selected_notify(move |d| changed(d.selected() as usize));
    d
}

/// After what brought us here is over: what was clicked is replaced.
fn later() {
    glib::idle_add_local_once(refresh);
}

/// Builds the controls anew, with what is so now.
pub fn refresh() {
    let Some(w) = WINDOW.with_borrow(|w| w.clone()) else { return };
    w.set_title(Some(t("app")));
    LACKS.set(missing());
    let all = Row::new(Orientation::Vertical, 0);
    all.append(&band());
    for (lack, title, how) in [(LACKS.get()[0], "linux.keys", t("linux.keys.how")), (LACKS.get()[1], "linux.type", t("linux.type.how"))] {
        if lack {
            let b = column();
            b.add_css_class("lack");
            b.append(&label(if title == "linux.keys" { t("linux.keys") } else { t("linux.type") }, &["head"]));
            b.append(&label(how, &[]));
            all.append(&b);
        }
    }
    let two = Row::builder().spacing(40).homogeneous(true).margin_top(16).margin_start(24).margin_end(24).build();
    let (one, other) = (column(), column());
    languages(&one);
    more(&one);
    microphone(&one);
    options(&other);
    two.append(&one);
    two.append(&other);
    all.append(&two);
    all.append(&foot());
    w.set_child(Some(&all));
    tell_more();
}

fn band() -> Row {
    let b = Row::new(Orientation::Horizontal, 22);
    b.add_css_class("band");
    b.append(&Label::builder().label(t("app")).css_classes(["name"]).build());
    let how = label(&fill("settings.how", &[("keys", chord::CHOICES[with(|a| a.prefs.shortcut)].1)]), &[]);
    how.set_hexpand(true);
    how.set_width_chars(60); // without a width of its own, GTK takes it for three lines
    how.set_max_width_chars(60);
    b.append(&how);
    let items = Row::new(Orientation::Vertical, 2);
    let pop = Popover::builder().child(&items).build();
    for i in menu::items() {
        let one = |text: &str, what, on| {
            let b = Button::builder().has_frame(false).child(&label(&if on { format!("✓ {text}") } else { text.to_string() }, &[])).build();
            let pop = pop.clone();
            b.connect_clicked(move |_| {
                pop.popdown();
                app::act(what);
            });
            items.append(&b);
        };
        match i {
            Item::One { text, what } => one(&text, what, false),
            Item::Choice { text, what, on } => one(&text, what, on),
            Item::Line => items.append(&gtk4::Separator::new(Orientation::Horizontal)),
            Item::More { text, items: old } => {
                let rows = Row::new(Orientation::Vertical, 0);
                for (text, what) in old {
                    let b = Button::builder().has_frame(false).child(&label(&text, &["soft"])).build();
                    let pop = pop.clone();
                    b.connect_clicked(move |_| {
                        pop.popdown();
                        app::act(what);
                    });
                    rows.append(&b);
                }
                let scroll = ScrolledWindow::builder().child(&rows).propagate_natural_height(true).propagate_natural_width(true).max_content_height(260).build();
                items.append(&gtk4::Expander::builder().label(text).child(&scroll).build());
            }
        }
    }
    b.append(&MenuButton::builder().label(t("linux.menu")).popover(&pop).valign(Align::Center).build());
    b
}

fn languages(to: &Row) {
    to.append(&label(t("settings.languages"), &["head"]));
    let (order, on) = with(|a| (a.prefs.order.clone(), a.prefs.on.clone()));
    let grid = Grid::builder().column_spacing(4).row_spacing(2).build();
    for (i, l) in order.iter().copied().enumerate() {
        let c = CheckButton::builder().label(lang::name(l)).active(on.contains(&l)).hexpand(true).build();
        c.connect_toggled(move |c| {
            with(|a| {
                a.prefs.on.retain(|x| *x != l);
                if c.is_active() {
                    a.prefs.on.push(l);
                }
                a.settings_changed();
            });
            later();
        });
        grid.attach(&c, 0, i as i32, 1, 1);
        for (n, (sign, by, can)) in [("▲", -1, i > 0), ("▼", 1, i + 1 < order.len())].into_iter().enumerate() {
            let b = Button::builder().label(sign).sensitive(can).css_classes(["small"]).build();
            b.connect_clicked(move |_| {
                with(|a| {
                    a.prefs.move_language(l, by);
                    a.settings_changed();
                });
                later();
            });
            grid.attach(&b, n as i32 + 1, i as i32, 1, 1);
        }
    }
    to.append(&grid);
    to.append(&label(&with(|a| a.prefs.means(t("linux.choices"), t("linux.choices.many"))), &["soft"]));
}

/// The languages that can be added.
fn view() -> View {
    SHELF.with_borrow(|s| with(|a| s.view(&a.prefs)))
}

fn more(to: &Row) {
    let View { names, at, .. } = view();
    let row = Row::builder().spacing(8).margin_top(6).build();
    let d = list(&names, at, |i| {
        SHELF.with_borrow_mut(|s| s.choose(i));
        tell_more();
    });
    d.set_hexpand(true);
    let b = Button::new();
    b.connect_clicked(|_| press_more());
    row.append(&d);
    row.append(&b);
    let says = label("", &["soft"]);
    to.append(&row);
    to.append(&says);
    MORE.set(Some((says, b)));
}

fn tell_more() {
    let View { says, button, .. } = view();
    MORE.with_borrow(|m| {
        if let Some((text, b)) = m {
            text.set_label(&says);
            b.set_visible(button.is_some());
            b.set_label(button.unwrap_or_default());
        }
    });
}

/// Adds, takes off, downloads or stops, as the button says. A download goes on when the window is closed.
fn press_more() {
    let was = SHELF.with_borrow(Shelf::busy);
    if SHELF.with_borrow_mut(|s| with(|a| s.press(&mut a.prefs))) {
        languages_changed();
    }
    if !was && SHELF.with_borrow(Shelf::busy) {
        glib::timeout_add_local(Duration::from_millis(250), || if downloading() { ControlFlow::Continue } else { ControlFlow::Break });
    }
    tell_more();
}

/// False when it is over.
fn downloading() -> bool {
    if let Some(name) = SHELF.with_borrow_mut(|s| with(|a| s.tick(&mut a.prefs))) {
        languages_changed();
        if !is_open() {
            with(|a| a.note(&fill("more.done", &[("language", name)])));
        }
    }
    tell_more();
    SHELF.with_borrow(Shelf::busy)
}

fn languages_changed() {
    with(|a| a.settings_changed());
    later();
}

fn microphone(to: &Row) {
    let head = label(t("settings.microphone"), &["head"]);
    head.set_margin_top(8);
    to.append(&head);
    let mics = choices(mic::SYSTEM, with(|a| a.prefs.microphone.clone()).as_ref());
    to.append(&list(&mics.names, mics.at, |i| {
        let chosen = MICROPHONES.with_borrow(|m| i.checked_sub(1).and_then(|i| m.list.get(i).cloned()));
        with(|a| {
            a.prefs.microphone = chosen;
            a.prefs.save();
        });
        check();
    }));
    let row = Row::new(Orientation::Horizontal, 12);
    let b = Button::with_label(t("settings.try"));
    b.connect_clicked(|_| check());
    let meter = LevelBar::builder().hexpand(true).valign(Align::Center).css_classes(["meter"]).build();
    for mark in [gtk4::LEVEL_BAR_OFFSET_LOW, gtk4::LEVEL_BAR_OFFSET_HIGH, gtk4::LEVEL_BAR_OFFSET_FULL] {
        meter.remove_offset_value(Some(mark));
    }
    row.append(&b);
    row.append(&meter);
    to.append(&row);
    let heard = label(&mics.note, &["soft"]);
    to.append(&heard);
    HEARD.set(Some((meter, heard)));
    MICROPHONES.set(mics);
}

/// Listens to the chosen microphone for a few seconds, and shows how loud it is.
fn check() {
    let chosen = with(|a| a.prefs.microphone.clone());
    CHECKING.set(None); // first closes the last one
    CHECKING.set(Some(Check::start(mic::SYSTEM, chosen)));
    if !TICKING.replace(true) {
        glib::timeout_add_local(Duration::from_millis(50), || {
            let on = tell();
            TICKING.set(on);
            if on { ControlFlow::Continue } else { ControlFlow::Break }
        });
    }
}

/// A dictation needs the microphone.
pub fn stop_check() {
    CHECKING.set(None);
}

/// Shows what is heard. False when there will be no more.
fn tell() -> bool {
    let now = CHECKING.with_borrow_mut(|c| {
        c.as_mut().map(|c| {
            c.tick();
            (c.level, c.note.clone(), c.over)
        })
    });
    let (level, note, over) = now.unwrap_or((0.0, String::new(), true));
    if over {
        CHECKING.set(None);
    }
    HEARD.with_borrow(|h| {
        if let Some((meter, text)) = h {
            meter.set_value(level.sqrt() as f64);
            text.set_label(&note);
        }
    });
    !over
}

fn options(to: &Row) {
    let top = Row::builder().spacing(16).homogeneous(true).build();
    let (shortcut, interface) = with(|a| (a.prefs.shortcut, a.prefs.interface.clone()));
    let one = column();
    one.append(&label(t("settings.shortcut"), &["head"]));
    one.append(&list(&chord::CHOICES.map(|c| c.1.to_string()), shortcut, |i| {
        with(|a| {
            a.prefs.shortcut = i.min(chord::CHOICES.len() - 1);
            a.settings_changed();
        });
        later();
    }));
    let other = column();
    other.append(&label(t("settings.interface"), &["head"]));
    let names: Vec<String> = [t("settings.system")].into_iter().chain(ui::languages().map(|l| l.1)).map(String::from).collect();
    let at = ui::languages().position(|l| l.0 == interface).map_or(0, |i| i + 1);
    other.append(&list(&names, at, |i| {
        with(|a| {
            a.prefs.interface = i.checked_sub(1).and_then(|i| ui::languages().nth(i)).map_or(String::new(), |l| l.0.into());
            a.settings_changed();
        });
        later();
    }));
    top.append(&one);
    top.append(&other);
    to.append(&top);

    let mark = |text: &str, on: bool, changed: fn(bool)| {
        let c = CheckButton::builder().active(on).label(text).build();
        c.connect_toggled(move |c| changed(c.is_active()));
        to.append(&c);
    };
    let [fillers, commands, history, updates] = with(|a| [a.prefs.fillers, a.prefs.commands, a.prefs.history, a.prefs.updates == Some(true)]);
    mark(t("linux.startup"), startup::is_on(), startup::set);
    mark(t("settings.fillers"), fillers, |on| set(|a| a.prefs.fillers = on));
    mark(t("settings.commands"), commands, |on| set(|a| a.prefs.commands = on));
    mark(t("settings.history"), history, |on| {
        set(|a| {
            a.prefs.history = on;
            a.prefs.save_recent();
        })
    });
    mark(t("settings.updates"), updates, |on| {
        with(|a| {
            a.prefs.updates = Some(on);
            a.prefs.save();
            a.look_for_updates();
        })
    });

    let head = label(t("settings.dictionary"), &["head"]);
    head.set_margin_top(8);
    to.append(&head);
    let words = TextView::builder().wrap_mode(WrapMode::WordChar).top_margin(6).bottom_margin(6).left_margin(8).right_margin(8).accepts_tab(false).build();
    words.buffer().set_text(&with(|a| a.prefs.dictionary.clone()));
    words.buffer().connect_changed(|b| {
        let text = b.text(&b.start_iter(), &b.end_iter(), false).to_string();
        with(|a| {
            a.prefs.dictionary = text;
            a.prefs.save_dictionary();
        });
    });
    to.append(&ScrolledWindow::builder().child(&words).has_frame(true).vexpand(true).min_content_height(110).build());
    to.append(&label(t("settings.dictionary.note"), &["soft"]));
}

fn set(change: impl FnOnce(&mut app::App)) {
    with(|a| {
        change(a);
        a.settings_changed();
    });
}

fn foot() -> Row {
    let b = Row::builder().spacing(12).margin_top(12).margin_bottom(16).margin_start(24).margin_end(24).build();
    let about = label(&fill("settings.about", &[("version", app::VERSION)]), &["soft"]);
    about.set_hexpand(true);
    b.append(&about);
    let l = Button::with_label(t("settings.licenses"));
    l.connect_clicked(|_| {
        let f = prefs::folder().join("licenses.txt");
        if std::fs::write(&f, include_str!("../../THIRD-PARTY.txt")).is_ok() {
            launch_file(&f);
        }
    });
    b.append(&l);
    b
}
