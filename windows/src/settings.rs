//! The settings window, of Windows' own controls. Every change is saved as it is made.

use crate::app::{launch_file, main_window};
use crate::{chord, http, mic, package, rows, startup, wide, with};
use kolmus_core::download::{Shelf, View};
use kolmus_core::mic::{Check, Choices, Device, choices};
use kolmus_core::ui::{self, fill as with_text, t};
use kolmus_core::{lang, prefs};
use std::cell::{Cell, RefCell};
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForSystem, GetDpiForWindow};
use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

const WIDE: i32 = 720;
const BAND: i32 = 84;
/// Where the languages begin, how wide they are, and how much of it a language is dragged by.
pub const ROWS: [i32; 2] = [24, BAND + 40];
pub const HALF: i32 = 312;
pub const HANDLE: i32 = 36;
const SUN: COLORREF = COLORREF(0x0033_CFFF);
const INK: COLORREF = COLORREF(0x0013_1A1D);
pub const GRAY: COLORREF = COLORREF(0x0060_5C58);
const RAIL: COLORREF = COLORREF(0x00E4_E4E4);

// controls: a language's are LANGUAGE + 10 * its place + 0 (on), 1 (what it is dragged by: rows.rs)
pub const LANGUAGE: usize = 100;
const MEANS: usize = 200;
const SHORTCUT: usize = 201;
const STARTUP: usize = 202;
const FILLERS: usize = 203;
const COMMANDS: usize = 204;
const HISTORY: usize = 205;
const DICTIONARY: usize = 206;
const NOTE: usize = 207;
const UPDATES: usize = 208;
const LICENSES: usize = 209;
const MICROPHONE: usize = 210;
const CHECK: usize = 211;
const HEARD: usize = 212;
const INTERFACE: usize = 213;
const MORE: usize = 214;
const MORE_SAYS: usize = 215;
const MORE_DO: usize = 216;
const SS_NOPREFIX: u32 = 0x80;

/// The interface is in another language now.
const WM_LANGUAGE: u32 = WM_APP;
/// The languages to talk in changed, and so did their number of rows. Posted, as the button that did it is replaced.
const WM_ROWS: u32 = WM_APP + 1;
/// A timer of the main window: a download goes on when this one is closed.
pub const DOWNLOAD: usize = 3;

/// Where things are, which depends on how many languages there are.
pub struct Places {
    /// The height of a language.
    pub row: i32,
    /// The top and the height of what the choice means.
    means: [i32; 2],
    more: i32,
    microphone: i32,
    high: i32,
}

pub fn places() -> Places {
    let n = with(|a| a.prefs.order.len()) as i32;
    let row = if n > 6 { 28 } else { 32 };
    let means = [BAND + 40 + n * row + 6, if n > lang::ALL.len() as i32 { 62 } else { 84 }];
    let more = means[0] + means[1] + 8;
    let microphone = more + 106;
    Places { row, means, more, microphone, high: microphone + 178 }
}

thread_local! {
    static WINDOW: Cell<Option<HWND>> = const { Cell::new(None) };
    static FONTS: Cell<[HFONT; 3]> = const { Cell::new([HFONT(std::ptr::null_mut()); 3]) };
    /// Filling the controls in: what they say now is not the user's doing.
    static FILLING: Cell<bool> = const { Cell::new(false) };
    /// The microphones in the list, after the system's.
    static MICROPHONES: RefCell<Vec<Device>> = const { RefCell::new(Vec::new()) };
    static CHECKING: RefCell<Option<Check>> = const { RefCell::new(None) };
    static LEVEL: Cell<f32> = const { Cell::new(0.0) };
    static SHELF: RefCell<Shelf> = RefCell::new(Shelf::new(http::fetch));
}

pub fn window() -> Option<HWND> {
    WINDOW.get()
}

fn way() -> WINDOW_EX_STYLE {
    if ui::rtl() { WS_EX_LAYOUTRTL } else { WINDOW_EX_STYLE(0) }
}

pub fn open() {
    if let Some(w) = WINDOW.get() {
        unsafe {
            let _ = ShowWindow(w, SW_RESTORE);
            let _ = SetForegroundWindow(w);
        }
        return;
    }
    unsafe {
        let module = GetModuleHandleW(None).unwrap_or_default();
        let class = WNDCLASSW {
            lpfnWndProc: Some(events),
            hInstance: module.into(),
            hIcon: LoadIconW(Some(module.into()), PCWSTR(1 as _)).unwrap_or_default(),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hbrBackground: GetSysColorBrush(COLOR_WINDOW),
            lpszClassName: w!("KolmusSettings"),
            ..Default::default()
        };
        RegisterClassW(&class);
        rows::register();
        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
        let dpi = GetDpiForSystem();
        let (across, high) = size(style, dpi);
        let (x, y) = ((GetSystemMetrics(SM_CXSCREEN) - across) / 2, (GetSystemMetrics(SM_CYSCREEN) - high) / 2);
        let Ok(w) = CreateWindowExW(way(), w!("KolmusSettings"), PCWSTR(wide(t("app")).as_ptr()), style, x, y.max(0), across, high, None, None, Some(module.into()), None) else { return };
        WINDOW.set(Some(w));
        build(w);
        let _ = ShowWindow(w, SW_SHOW);
        let _ = SetForegroundWindow(w);
    }
}

/// Of the whole window.
fn size(style: WINDOW_STYLE, dpi: u32) -> (i32, i32) {
    let mut r = RECT { left: 0, top: 0, right: px(WIDE, dpi), bottom: px(places().high, dpi) };
    let _ = unsafe { AdjustWindowRectExForDpi(&mut r, style, false, way(), dpi) };
    (r.right - r.left, r.bottom - r.top)
}

pub fn px(v: i32, dpi: u32) -> i32 {
    v * dpi as i32 / 96
}

fn font(size: i32, weight: i32, dpi: u32) -> HFONT {
    unsafe { CreateFontW(-px(size, dpi), 0, 0, 0, weight, 0, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY, 0, w!("Segoe UI")) }
}

/// The open window in the language that was just chosen, and in its direction, which the controls take as they are made.
fn turn(window: HWND) {
    unsafe {
        let style = GetWindowLongPtrW(window, GWL_EXSTYLE) & !(WS_EX_LAYOUTRTL.0 as isize);
        SetWindowLongPtrW(window, GWL_EXSTYLE, style | way().0 as isize);
        let _ = SetWindowTextW(window, PCWSTR(wide(t("app")).as_ptr()));
        build(window);
        let _ = SetWindowPos(window, None, 0, 0, 0, 0, SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        let _ = InvalidateRect(Some(window), None, true);
        let _ = SetFocus(Some(item(window, INTERFACE)));
    }
}

/// Makes room for the languages there are now.
fn resize(window: HWND) {
    unsafe {
        let (across, high) = size(WINDOW_STYLE(GetWindowLongW(window, GWL_STYLE) as u32), GetDpiForWindow(window));
        let _ = SetWindowPos(window, None, 0, 0, across, high, SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE);
        build(window);
        let _ = InvalidateRect(Some(window), None, true);
    }
}

/// Makes the controls, for the size of letters on this screen.
fn build(window: HWND) {
    rows::forget(window);
    let dpi = unsafe { GetDpiForWindow(window) };
    let old = FONTS.replace([font(15, 400, dpi), font(15, 600, dpi), font(26, 700, dpi)]);
    unsafe {
        while let Ok(c) = GetWindow(window, GW_CHILD) {
            let _ = DestroyWindow(c);
        }
        for f in old {
            let _ = DeleteObject(f.into());
        }
    }
    let [plain, bold, _] = FONTS.get();
    let add = |class: PCWSTR, text: &str, style: u32, id: usize, [x, y, w, h]: [i32; 4], font: HFONT| unsafe {
        let edge = if style & ES_MULTILINE as u32 != 0 && class == w!("Edit") { WS_EX_CLIENTEDGE } else { WINDOW_EX_STYLE(0) };
        let text = wide(&text.replace('&', "&&")); // or the letter after it is underlined
        let at = |v| px(v, dpi);
        let style = WS_CHILD | WS_VISIBLE | WINDOW_STYLE(style);
        if let Ok(c) = CreateWindowExW(edge, class, PCWSTR(text.as_ptr()), style, at(x), at(y), at(w), at(h), Some(window), Some(HMENU(id as _)), None, None) {
            SendMessageW(c, WM_SETFONT, Some(WPARAM(font.0 as usize)), Some(LPARAM(1)));
        }
    };
    let tab = WS_TABSTOP.0;
    let (right, left, half) = (ROWS[0], 384, HALF); // counted as the window is
    let Places { row, means, more, microphone, high } = places();
    let count = with(|a| a.prefs.order.len());
    let mut y = BAND + 14;
    add(w!("Static"), t("settings.languages"), 0, 0, [right, y, half, 22], bold);
    y += 26;
    for i in 0..count {
        let id = LANGUAGE + 10 * i;
        // they pass over each other
        add(w!("Button"), "", BS_AUTOCHECKBOX as u32 | tab | WS_CLIPSIBLINGS.0, id, [right, y, half - HANDLE, row - 2], plain);
        add(rows::CLASS, "", tab | WS_CLIPSIBLINGS.0, id + 1, [right + half - HANDLE, y, HANDLE, row - 2], plain);
        y += row;
    }
    add(w!("Static"), "", 0, MEANS, [right, means[0], half, means[1]], plain);
    add(w!("ComboBox"), "", CBS_DROPDOWNLIST as u32 | WS_VSCROLL.0 | tab, MORE, [right, more, half - 92, 400], plain);
    add(w!("Button"), "", tab, MORE_DO, [right + half - 84, more, 84, 28], plain);
    add(w!("Static"), "", 0, MORE_SAYS, [right, more + 34, half, 62], plain);
    let y = microphone;
    add(w!("Static"), t("settings.microphone"), 0, 0, [right, y, half, 22], bold);
    add(w!("ComboBox"), "", CBS_DROPDOWNLIST as u32 | WS_VSCROLL.0 | tab, MICROPHONE, [right, y + 26, half, 240], plain);
    add(w!("Button"), t("settings.try"), tab, CHECK, [right, y + 64, 84, 28], plain);
    add(w!("Static"), "", SS_NOPREFIX, HEARD, [right, y + 96, half, 42], plain);

    let mut y = BAND + 14;
    add(w!("Static"), t("settings.shortcut"), 0, 0, [left, y, 150, 22], bold);
    add(w!("ComboBox"), "", CBS_DROPDOWNLIST as u32 | WS_VSCROLL.0 | tab, SHORTCUT, [left, y + 26, 150, 200], plain);
    add(w!("Static"), t("settings.interface"), 0, 0, [left + half - 150, y, 150, 22], bold);
    add(w!("ComboBox"), "", CBS_DROPDOWNLIST as u32 | WS_VSCROLL.0 | tab, INTERFACE, [left + half - 150, y + 26, 150, 200], plain);
    y += 66;
    for (text, id) in [(t("windows.startup"), STARTUP), (t("settings.fillers"), FILLERS), (t("settings.commands"), COMMANDS), (t("settings.history"), HISTORY), (t("settings.updates"), UPDATES)] {
        if id == UPDATES && package::inside() {
            continue;
        }
        add(w!("Button"), text, BS_AUTOCHECKBOX as u32 | tab, id, [left, y, half, 26], plain);
        y += 28;
    }
    y += 6;
    add(w!("Static"), t("settings.dictionary"), 0, 0, [left, y, half, 22], bold);
    let style = (ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN) as u32 | WS_VSCROLL.0 | tab;
    add(w!("Edit"), "", style, DICTIONARY, [left, y + 26, half, high - y - 164], plain);
    add(w!("Static"), t("settings.dictionary.note"), 0, NOTE, [left, high - 130, half, 84], plain);
    let about = with_text("settings.about", &[("version", env!("CARGO_PKG_VERSION"))]);
    add(w!("Static"), &about, 0, NOTE, [right, high - 34, WIDE - 150, 22], plain);
    add(w!("Button"), t("settings.licenses"), tab, LICENSES, [WIDE - 114, high - 38, 90, 28], plain);
    fill(window);
}

/// Shows what changed elsewhere.
pub fn refresh() {
    if let Some(w) = WINDOW.get() {
        fill(w);
    }
}

pub fn item(window: HWND, id: usize) -> HWND {
    unsafe { GetDlgItem(Some(window), id as i32) }.unwrap_or_default()
}
fn send(window: HWND, id: usize, message: u32, w: usize, l: isize) -> isize {
    unsafe { SendMessageW(item(window, id), message, Some(WPARAM(w)), Some(LPARAM(l))) }.0
}
fn put(window: HWND, id: usize, text: &str) {
    let _ = unsafe { SetWindowTextW(item(window, id), PCWSTR(wide(text).as_ptr())) };
}

fn text(window: HWND, id: usize) -> String {
    let mut t = vec![0u16; send(window, id, WM_GETTEXTLENGTH, 0, 0) as usize + 1];
    let n = unsafe { GetWindowTextW(item(window, id), &mut t) } as usize;
    String::from_utf16_lossy(&t[..n])
}

fn fill(window: HWND) {
    FILLING.set(true);
    let (order, on, checks, shortcut, interface, dictionary) = with(|a| {
        let p = &a.prefs;
        (p.order.clone(), p.on.clone(), [(FILLERS, p.fillers), (COMMANDS, p.commands), (HISTORY, p.history), (UPDATES, p.updates == Some(true))], p.shortcut, p.interface.clone(), p.dictionary.replace('\n', "\r\n"))
    });
    for (i, l) in order.iter().enumerate() {
        let id = LANGUAGE + 10 * i;
        put(window, id, lang::name(l));
        send(window, id, BM_SETCHECK, on.contains(l) as usize, 0);
        put(window, id + 1, &with_text("settings.drag", &[("language", lang::name(l))]));
    }
    for (id, v) in checks.into_iter().chain([(STARTUP, startup::is_on())]) {
        send(window, id, BM_SETCHECK, v as usize, 0);
    }
    send(window, SHORTCUT, CB_RESETCONTENT, 0, 0);
    for c in chord::CHOICES {
        send(window, SHORTCUT, CB_ADDSTRING, 0, wide(c.1).as_ptr() as isize);
    }
    send(window, SHORTCUT, CB_SETCURSEL, shortcut, 0);
    send(window, INTERFACE, CB_RESETCONTENT, 0, 0);
    for name in [t("settings.system")].into_iter().chain(ui::languages().map(|l| l.1)) {
        send(window, INTERFACE, CB_ADDSTRING, 0, wide(name).as_ptr() as isize);
    }
    send(window, INTERFACE, CB_SETCURSEL, ui::languages().position(|l| l.0 == interface).map_or(0, |i| i + 1), 0);
    fill_microphones(window);
    let View { names, at, .. } = more();
    send(window, MORE, CB_RESETCONTENT, 0, 0);
    for n in names {
        send(window, MORE, CB_ADDSTRING, 0, wide(&n).as_ptr() as isize);
    }
    send(window, MORE, CB_SETCURSEL, at, 0);
    tell_more(window);
    put(window, DICTIONARY, &dictionary);
    put(window, MEANS, &with(|a| a.prefs.means(t("windows.choices"), t("windows.choices.many"))));
    FILLING.set(false);
}

/// The languages that can be added.
fn more() -> View {
    SHELF.with_borrow(|s| with(|a| s.view(&a.prefs)))
}

fn tell_more(window: HWND) {
    let View { says, button, .. } = more();
    if text(window, MORE_SAYS) != says {
        put(window, MORE_SAYS, &says);
    }
    if let Some(b) = button.filter(|b| text(window, MORE_DO) != *b) {
        put(window, MORE_DO, b);
    }
    let _ = unsafe { ShowWindow(item(window, MORE_DO), if button.is_some() { SW_SHOW } else { SW_HIDE }) };
}

/// Adds, takes off, downloads or stops, as the button says.
fn press_more(window: HWND) {
    if SHELF.with_borrow_mut(|s| with(|a| s.press(&mut a.prefs))) {
        languages_changed();
    }
    if SHELF.with_borrow(Shelf::busy) {
        unsafe { SetTimer(Some(main_window()), DOWNLOAD, 250, None) };
    }
    tell_more(window);
}

/// The timer of a download.
pub fn downloading() {
    let added = SHELF.with_borrow_mut(|s| with(|a| s.tick(&mut a.prefs)));
    if !SHELF.with_borrow(Shelf::busy) {
        let _ = unsafe { KillTimer(Some(main_window()), DOWNLOAD) };
    }
    if added.is_some() {
        languages_changed();
    }
    match (WINDOW.get(), added) {
        (Some(w), _) => tell_more(w),
        (None, Some(name)) => with(|a| a.note(&with_text("more.done", &[("language", name)]))),
        _ => {}
    }
}

fn languages_changed() {
    with(|a| a.settings_changed());
    if let Some(w) = WINDOW.get() {
        let _ = unsafe { PostMessageW(Some(w), WM_ROWS, WPARAM(0), LPARAM(0)) };
    }
}

fn fill_microphones(window: HWND) {
    let Choices { names, at, list, note } = choices(mic::SYSTEM, with(|a| a.prefs.microphone.clone()).as_ref());
    MICROPHONES.set(list);
    if CHECKING.with_borrow(|c| c.is_none()) {
        put(window, HEARD, &note);
    }
    send(window, MICROPHONE, CB_RESETCONTENT, 0, 0);
    for n in names {
        send(window, MICROPHONE, CB_ADDSTRING, 0, wide(&n).as_ptr() as isize);
    }
    send(window, MICROPHONE, CB_SETCURSEL, at, 0);
}

/// Listens to the chosen microphone for a few seconds, and shows how loud it is.
fn check(window: HWND) {
    let chosen = with(|a| a.prefs.microphone.clone());
    CHECKING.set(None); // first closes the last one
    CHECKING.set(Some(Check::start(mic::SYSTEM, chosen)));
    unsafe { SetTimer(Some(window), 1, 50, None) };
}

/// A dictation needs the microphone.
pub fn stop_check() {
    CHECKING.set(None);
}

fn tick(window: HWND) {
    let (level, note, over) = CHECKING.with_borrow_mut(|c| {
        c.as_mut().map_or((0.0, String::new(), true), |c| {
            c.tick();
            (c.level, c.note.clone(), c.over)
        })
    });
    if over {
        CHECKING.set(None);
        let _ = unsafe { KillTimer(Some(window), 1) };
    }
    if text(window, HEARD) != note {
        put(window, HEARD, &note);
    }
    LEVEL.set(level);
    let dpi = unsafe { GetDpiForWindow(window) };
    let _ = unsafe { InvalidateRect(Some(window), Some(&meter(dpi, 1.0)), false) };
}

/// How loud the microphone is. Places are counted from the right, and in a language that runs from the left, from there:
/// Windows mirrors the window.
fn meter(dpi: u32, level: f32) -> RECT {
    let [x, y, w, h] = [120, places().microphone + 73, 216, 10].map(|v| px(v, dpi));
    RECT { left: x, top: y, right: x + (w as f32 * level) as i32, bottom: y + h }
}

/// A language was dragged to another place.
pub fn moved(window: HWND, from: usize, to: usize) {
    with(|a| {
        let l = a.prefs.order[from];
        a.prefs.move_language(l, to as isize - from as isize);
        a.settings_changed();
    });
    fill(window);
}

fn command(window: HWND, id: usize, what: u32) {
    if FILLING.get() {
        return;
    }
    let checked = || send(window, id, BM_GETCHECK, 0, 0) == 1;
    match (id, what) {
        (LANGUAGE..=199, BN_CLICKED) => {
            with(|a| {
                let l = a.prefs.order[(id - LANGUAGE) / 10];
                if a.prefs.on.contains(&l) { a.prefs.on.retain(|x| *x != l) } else { a.prefs.on.push(l) }
                a.settings_changed();
            });
            fill(window);
        }
        (SHORTCUT, CBN_SELCHANGE) => {
            let i = send(window, id, CB_GETCURSEL, 0, 0).max(0) as usize;
            with(|a| {
                a.prefs.shortcut = i.min(chord::CHOICES.len() - 1);
                a.settings_changed();
            });
            let _ = unsafe { InvalidateRect(Some(window), None, true) };
        }
        (INTERFACE, CBN_SELCHANGE) => {
            let i = send(window, id, CB_GETCURSEL, 0, 0).max(0) as usize;
            with(|a| {
                a.prefs.interface = i.checked_sub(1).and_then(|i| ui::languages().nth(i)).map_or(String::new(), |l| l.0.into());
                a.settings_changed();
            });
            // after the click is over: the control that was clicked is replaced
            let _ = unsafe { PostMessageW(Some(window), WM_LANGUAGE, WPARAM(0), LPARAM(0)) };
        }
        (MICROPHONE, CBN_DROPDOWN) => fill_microphones(window), // one may have been connected since
        (MICROPHONE, CBN_SELCHANGE) => {
            let i = send(window, id, CB_GETCURSEL, 0, 0).max(0) as usize;
            let chosen = MICROPHONES.with_borrow(|m| i.checked_sub(1).and_then(|i| m.get(i).cloned()));
            with(|a| {
                a.prefs.microphone = chosen;
                a.prefs.save();
            });
            check(window);
        }
        (CHECK, BN_CLICKED) => check(window),
        (MORE, CBN_SELCHANGE) => {
            let i = send(window, id, CB_GETCURSEL, 0, 0).max(0) as usize;
            SHELF.with_borrow_mut(|s| s.choose(i));
            tell_more(window);
        }
        (MORE_DO, BN_CLICKED) => press_more(window),
        (STARTUP, BN_CLICKED) => {
            startup::set(checked());
            send(window, id, BM_SETCHECK, startup::is_on() as usize, 0); // Windows may refuse
        }
        (UPDATES, BN_CLICKED) => {
            let v = checked();
            with(|a| {
                a.prefs.updates = Some(v);
                a.prefs.save();
                a.look_for_updates();
            });
        }
        (LICENSES, BN_CLICKED) => {
            let f = prefs::folder().join("licenses.txt");
            if std::fs::write(&f, include_str!("../../THIRD-PARTY.txt")).is_ok() {
                launch_file(&f);
            }
        }
        (FILLERS | COMMANDS | HISTORY, BN_CLICKED) => {
            let v = checked();
            with(|a| {
                match id {
                    FILLERS => a.prefs.fillers = v,
                    COMMANDS => a.prefs.commands = v,
                    _ => {
                        a.prefs.history = v;
                        a.prefs.save_recent();
                    }
                }
                a.settings_changed();
            });
        }
        (DICTIONARY, EN_CHANGE) => {
            let words = text(window, id);
            with(|a| {
                a.prefs.dictionary = words.replace("\r\n", "\n");
                a.prefs.save_dictionary();
            });
        }
        _ => {}
    }
}

fn paint(window: HWND) {
    let dpi = unsafe { GetDpiForWindow(window) };
    let [plain, _, big] = FONTS.get();
    let keys = with(|a| chord::CHOICES[a.prefs.shortcut].1);
    let how = with_text("settings.how", &[("keys", keys)]);
    // from right to left the window is mirrored, so plain text runs from there, and DT_RTLREADING would turn it back
    unsafe {
        let mut ps = PAINTSTRUCT::default();
        let dc = BeginPaint(window, &mut ps);
        let mut r = RECT::default();
        let _ = GetClientRect(window, &mut r);
        r.bottom = px(BAND, dpi);
        let sun = CreateSolidBrush(SUN);
        FillRect(dc, &r, sun);
        let _ = DeleteObject(sun.into());
        let (all, loud) = (meter(dpi, 1.0), meter(dpi, LEVEL.get().sqrt()));
        for (color, r) in [(SUN, loud), (RAIL, RECT { left: loud.right, ..all })] {
            let b = CreateSolidBrush(color);
            FillRect(dc, &r, b);
            let _ = DeleteObject(b.into());
        }
        SetBkMode(dc, TRANSPARENT);
        SetTextColor(dc, INK);
        for (text, font, x, y) in [(t("app"), big, 24, 22), (how.as_str(), plain, 150, 20)] {
            let old = SelectObject(dc, font.into());
            let mut t = wide(text);
            t.pop();
            DrawTextW(dc, &mut t, &mut RECT { left: px(x, dpi), top: px(y, dpi), right: r.right - px(20, dpi), bottom: r.bottom }, DT_NOPREFIX | DT_WORDBREAK);
            SelectObject(dc, old);
        }
        let _ = EndPaint(window, &ps);
    }
}

extern "system" fn events(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match message {
        WM_COMMAND => command(window, w.0 & 0xFFFF, (w.0 >> 16) as u32),
        WM_PAINT => paint(window),
        WM_CTLCOLORSTATIC => unsafe {
            let dc = HDC(w.0 as _);
            let id = GetDlgCtrlID(HWND(l.0 as _)) as usize;
            SetTextColor(dc, if matches!(id, NOTE | MEANS | HEARD | MORE_SAYS) { GRAY } else { INK });
            if rows::dragged(id) {
                return LRESULT(rows::color(dc).0 as isize);
            }
            SetBkColor(dc, COLORREF(GetSysColor(COLOR_WINDOW)));
            return LRESULT(GetSysColorBrush(COLOR_WINDOW).0 as isize);
        },
        WM_TIMER if w.0 == rows::TIMER => rows::tick(window),
        WM_TIMER => tick(window),
        WM_LANGUAGE => turn(window),
        WM_ROWS => resize(window),
        WM_DPICHANGED => unsafe {
            let r = &*(l.0 as *const RECT);
            let _ = SetWindowPos(window, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE);
            build(window);
        },
        WM_DESTROY => {
            rows::forget(window);
            WINDOW.set(None);
            CHECKING.set(None);
            LEVEL.set(0.0);
            for f in FONTS.take() {
                let _ = unsafe { DeleteObject(f.into()) };
            }
        }
        _ => return unsafe { DefWindowProcW(window, message, w, l) },
    }
    LRESULT(0)
}
