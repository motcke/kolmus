//! The icon in the bar of the desktop, and its menu. GNOME shows such icons only with an extension (Ubuntu has it), so the
//! same menu is also in the settings window.

use crate::app::{self, with};
use kolmus_core::ui::{fill, t};
use kolmus_core::{lang, update};
use ksni::blocking::{Handle, TrayMethods};
use ksni::menu::{CheckmarkItem, StandardItem, Submenu};

#[derive(Clone, Copy, Debug)]
pub enum Do {
    Settings,
    Exit,
    Download,
    Language(usize),
    Recent(usize),
}

pub enum Item {
    Line,
    One { text: String, what: Do },
    /// One of a few, and whether it is the one in use.
    Choice { text: String, what: Do, on: bool },
    More { text: String, items: Vec<(String, Do)> },
}

/// What there is in it now.
pub fn items() -> Vec<Item> {
    let (circle, choice, recent, newer) = with(|a| (a.prefs.circle(), a.prefs.choice(), a.prefs.recent.clone(), update::waiting(&a.prefs, app::VERSION).map(String::from)));
    let mut all = Vec::new();
    if let Some(v) = newer {
        all.extend([Item::One { text: fill("menu.download", &[("version", &v)]), what: Do::Download }, Item::Line]);
    }
    if circle.len() > 1 {
        for (i, c) in circle.iter().enumerate() {
            let text = fill(if i == 0 { "menu.together" } else { "menu.only" }, &[("languages", &lang::names(c))]);
            all.push(Item::Choice { text, what: Do::Language(i), on: *c == choice });
        }
        all.push(Item::Line);
    }
    if !recent.is_empty() {
        let short = |t: &String| {
            let s: String = t.replace('\n', " ").chars().take(50).collect();
            if s.chars().count() == 50 { s + "…" } else { s }
        };
        all.push(Item::More { text: t("menu.recent").into(), items: recent.iter().enumerate().map(|(i, t)| (short(t), Do::Recent(i))).collect() });
    }
    all.extend([Item::One { text: t("menu.settings").into(), what: Do::Settings }, Item::One { text: t("menu.exit").into(), what: Do::Exit }]);
    all
}

pub struct Icon {
    items: Vec<Item>,
    name: &'static str,
}

fn act(what: Do) -> Box<dyn Fn(&mut Icon, Option<String>) + Send> {
    Box::new(move |_, _| app::on_main(move || app::act(what)))
}

impl ksni::Tray for Icon {
    const MENU_ON_ACTIVATE: bool = true;

    fn id(&self) -> String {
        "il.kolmus".into()
    }
    fn title(&self) -> String {
        self.name.into()
    }
    fn icon_name(&self) -> String {
        "il.kolmus-symbolic".into()
    }
    /// For when it runs without being installed: the same five bars, in the yellow of the icon.
    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        const SIZE: usize = 32;
        let mut data = vec![0u8; SIZE * SIZE * 4];
        for (i, tall) in [9usize, 19, 11, 27, 9].into_iter().enumerate() {
            for y in (SIZE - tall) / 2..(SIZE + tall) / 2 {
                for x in 2 + i * 6..5 + i * 6 {
                    data[(y * SIZE + x) * 4..][..4].copy_from_slice(&[255, 255, 207, 51]);
                }
            }
        }
        vec![ksni::Icon { width: SIZE as i32, height: SIZE as i32, data }]
    }
    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        let plain = |s: &str| s.replace('_', "__"); // one _ marks a letter
        self.items
            .iter()
            .map(|i| match i {
                Item::Line => ksni::MenuItem::Separator,
                Item::One { text, what } => StandardItem { label: plain(text), activate: act(*what), ..Default::default() }.into(),
                Item::Choice { text, what, on } => CheckmarkItem { label: plain(text), checked: *on, activate: act(*what), ..Default::default() }.into(),
                Item::More { text, items } => Submenu {
                    label: plain(text),
                    submenu: items.iter().map(|(text, what)| StandardItem { label: plain(text), activate: act(*what), ..Default::default() }.into()).collect(),
                    ..Default::default()
                }
                .into(),
            })
            .collect()
    }
}

/// Shows it. It comes by itself too when a bar for icons comes later.
pub fn show() -> Option<Handle<Icon>> {
    Icon { items: items(), name: t("app") }.assume_sni_available(true).spawn().ok()
}

/// What is in it changed.
pub fn refresh(h: &Handle<Icon>) {
    let (items, name) = (items(), t("app"));
    h.update(move |i| (i.items, i.name) = (items, name));
}
