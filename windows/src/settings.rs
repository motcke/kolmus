//! The settings window, of Windows' own controls. Every change is saved as it is made.

use crate::app::launch;
use crate::{chord, mic, package, startup, wide, with};
use kolmus_core::mic::{Check, Choices, Device, choices};
use kolmus_core::{lang, prefs};
use std::cell::{Cell, RefCell};
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForSystem, GetDpiForWindow};
use windows::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

const WIDE: i32 = 720;
const HIGH: i32 = 560;
const BAND: i32 = 84;
const SUN: COLORREF = COLORREF(0x0033_CFFF);
const INK: COLORREF = COLORREF(0x0013_1A1D);
const GRAY: COLORREF = COLORREF(0x0060_5C58);
const RAIL: COLORREF = COLORREF(0x00E4_E4E4);
/// How loud the microphone is, from the right, as the window is.
const METER: [i32; 4] = [120, 455, 216, 10];

// controls: a language's are LANGUAGE + 10 * its place + 0 (on), 1 (up), 2 (down)
const LANGUAGE: usize = 100;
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

thread_local! {
    static WINDOW: Cell<Option<HWND>> = const { Cell::new(None) };
    static FONTS: Cell<[HFONT; 3]> = const { Cell::new([HFONT(std::ptr::null_mut()); 3]) };
    /// Filling the controls in: what they say now is not the user's doing.
    static FILLING: Cell<bool> = const { Cell::new(false) };
    /// The microphones in the list, after the system's.
    static MICROPHONES: RefCell<Vec<Device>> = const { RefCell::new(Vec::new()) };
    static CHECKING: RefCell<Option<Check>> = const { RefCell::new(None) };
    static LEVEL: Cell<f32> = const { Cell::new(0.0) };
}

pub fn window() -> Option<HWND> {
    WINDOW.get()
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
        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
        let dpi = GetDpiForSystem();
        let mut r = RECT { left: 0, top: 0, right: px(WIDE, dpi), bottom: px(HIGH, dpi) };
        let _ = AdjustWindowRectExForDpi(&mut r, style, false, WS_EX_LAYOUTRTL, dpi);
        let (wide, high) = (r.right - r.left, r.bottom - r.top);
        let (x, y) = ((GetSystemMetrics(SM_CXSCREEN) - wide) / 2, (GetSystemMetrics(SM_CYSCREEN) - high) / 2);
        let Ok(w) = CreateWindowExW(WS_EX_LAYOUTRTL, w!("KolmusSettings"), w!("קולמוס"), style, x, y.max(0), wide, high, None, None, Some(module.into()), None) else { return };
        WINDOW.set(Some(w));
        build(w);
        let _ = ShowWindow(w, SW_SHOW);
        let _ = SetForegroundWindow(w);
    }
}

fn px(v: i32, dpi: u32) -> i32 {
    v * dpi as i32 / 96
}

fn font(size: i32, weight: i32, dpi: u32) -> HFONT {
    unsafe { CreateFontW(-px(size, dpi), 0, 0, 0, weight, 0, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY, 0, w!("Segoe UI")) }
}

/// Makes the controls, for the size of letters on this screen.
fn build(window: HWND) {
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
        let text = wide(text);
        let at = |v| px(v, dpi);
        let style = WS_CHILD | WS_VISIBLE | WINDOW_STYLE(style);
        if let Ok(c) = CreateWindowExW(edge, class, PCWSTR(text.as_ptr()), style, at(x), at(y), at(w), at(h), Some(window), Some(HMENU(id as _)), None, None) {
            SendMessageW(c, WM_SETFONT, Some(WPARAM(font.0 as usize)), Some(LPARAM(1)));
        }
    };
    let tab = WS_TABSTOP.0;
    let (right, left, half) = (24, 384, 312); // counted from the right, as the window is
    let mut y = BAND + 14;
    add(w!("Static"), "שפות", 0, 0, [right, y, half, 22], bold);
    y += 26;
    for i in 0..lang::ALL.len() {
        let id = LANGUAGE + 10 * i;
        add(w!("Button"), "", BS_AUTOCHECKBOX as u32 | tab, id, [right, y, half - 84, 30], plain);
        add(w!("Button"), "▲", tab, id + 1, [right + half - 76, y, 36, 28], plain);
        add(w!("Button"), "▼", tab, id + 2, [right + half - 36, y, 36, 28], plain);
        y += 32;
    }
    add(w!("Static"), "", 0, MEANS, [right, y + 6, half, 122], plain);
    let y = METER[1] - 73;
    add(w!("Static"), "מיקרופון", 0, 0, [right, y, half, 22], bold);
    add(w!("ComboBox"), "", CBS_DROPDOWNLIST as u32 | WS_VSCROLL.0 | tab, MICROPHONE, [right, y + 26, half, 240], plain);
    add(w!("Button"), "בדיקה", tab, CHECK, [right, y + 64, 84, 28], plain);
    add(w!("Static"), "", 0, HEARD, [right, y + 96, half, 42], plain);

    let mut y = BAND + 14;
    add(w!("Static"), "קיצור", 0, 0, [left, y, half, 22], bold);
    add(w!("ComboBox"), "", CBS_DROPDOWNLIST as u32 | WS_VSCROLL.0 | tab, SHORTCUT, [left, y + 26, half, 200], plain);
    y += 66;
    for (text, id) in [("להפעיל עם Windows", STARTUP), ("להשמיט ״אממ״ ו״אההה״", FILLERS), ("״שורה חדשה״ יורדת שורה", COMMANDS), ("לשמור את ההכתבות האחרונות במחשב", HISTORY), ("לבדוק באינטרנט אם יש גרסה חדשה", UPDATES)] {
        if id == UPDATES && package::inside() {
            continue;
        }
        add(w!("Button"), text, BS_AUTOCHECKBOX as u32 | tab, id, [left, y, half, 26], plain);
        y += 28;
    }
    y += 6;
    add(w!("Static"), "מילון אישי", 0, 0, [left, y, half, 22], bold);
    let style = (ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN) as u32 | WS_VSCROLL.0 | tab;
    add(w!("Edit"), "", style, DICTIONARY, [left, y + 26, half, 80], plain);
    add(w!("Static"), "מילה או שם בכל שורה, כדי שהמודל יטה לזהות אותם. שורה עם = מחליפה את מה שנשמע במה שייכתב:\nגיטהאב = GitHub", 0, NOTE, [left, y + 110, half, 84], plain);
    let about = format!("גרסה {}. קוד פתוח (Apache 2.0). מנוע: TinyASR של טלגרם ו-Silero VAD.", env!("CARGO_PKG_VERSION"));
    add(w!("Static"), &about, 0, NOTE, [right, HIGH - 34, WIDE - 150, 22], plain);
    add(w!("Button"), "רישיונות", tab, LICENSES, [WIDE - 114, HIGH - 38, 90, 28], plain);
    fill(window);
}

/// Shows what changed elsewhere.
pub fn refresh() {
    if let Some(w) = WINDOW.get() {
        fill(w);
    }
}

fn item(window: HWND, id: usize) -> HWND {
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
    let (order, on, checks, shortcut, dictionary) = with(|a| {
        let p = &a.prefs;
        (p.order.clone(), p.on.clone(), [(FILLERS, p.fillers), (COMMANDS, p.commands), (HISTORY, p.history), (UPDATES, p.updates == Some(true))], p.shortcut, p.dictionary.replace('\n', "\r\n"))
    });
    for (i, l) in order.iter().enumerate() {
        let id = LANGUAGE + 10 * i;
        put(window, id, lang::name(l));
        send(window, id, BM_SETCHECK, on.contains(l) as usize, 0);
        unsafe {
            let _ = EnableWindow(item(window, id + 1), i > 0);
            let _ = EnableWindow(item(window, id + 2), i + 1 < order.len());
        }
    }
    for (id, v) in checks.into_iter().chain([(STARTUP, startup::is_on())]) {
        send(window, id, BM_SETCHECK, v as usize, 0);
    }
    send(window, SHORTCUT, CB_RESETCONTENT, 0, 0);
    for c in chord::CHOICES {
        send(window, SHORTCUT, CB_ADDSTRING, 0, wide(c.1).as_ptr() as isize);
    }
    send(window, SHORTCUT, CB_SETCURSEL, shortcut, 0);
    fill_microphones(window);
    put(window, DICTIONARY, &dictionary);
    put(window, MEANS, &means());
    FILLING.set(false);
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

fn meter(dpi: u32, level: f32) -> RECT {
    let [x, y, w, h] = METER.map(|v| px(v, dpi));
    RECT { left: x, top: y, right: x + (w as f32 * level) as i32, bottom: y + h }
}

/// What the choice of languages means, in words.
fn means() -> String {
    let circle = with(|a| a.prefs.circle());
    if circle.len() > 1 {
        let mut s = String::from("בתפריט שליד השעון אפשר לעבור ביניהן:");
        for (i, c) in circle.iter().enumerate() {
            s += &format!("\n{}. {} {}", i + 1, if i == 0 { "ביחד:" } else { "רק" }, lang::names(c));
        }
        s
    } else if circle[0].contains(',') {
        "לא סומנה שפה, אז קולמוס מזהה לבד בין כולן. עדיף לסמן את השפות שלך: ככה הוא טועה פחות.".into()
    } else {
        format!("רק {}.", lang::names(&circle[0]))
    }
}

fn command(window: HWND, id: usize, what: u32) {
    if FILLING.get() {
        return;
    }
    let checked = || send(window, id, BM_GETCHECK, 0, 0) == 1;
    match (id, what) {
        (LANGUAGE..=199, BN_CLICKED) => {
            let (i, part) = ((id - LANGUAGE) / 10, (id - LANGUAGE) % 10);
            with(|a| {
                let l = a.prefs.order[i];
                match part {
                    0 if a.prefs.on.contains(&l) => a.prefs.on.retain(|x| *x != l),
                    0 => a.prefs.on.push(l),
                    1 => a.prefs.move_language(l, -1),
                    _ => a.prefs.move_language(l, 1),
                }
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
                launch(&f.display().to_string());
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
    let how = format!("מחזיקים {keys} ומדברים, והטקסט נכתב במקום שהסמן נמצא. עוזבים, וסיימת.\nרווח תוך כדי החזקה: מדברים בלי להחזיק, וכל מקש מסיים. Esc מבטל ומוחק.");
    // the window is mirrored, so plain text runs from the right, and DT_RTLREADING would turn it back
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
        for (text, font, x, y) in [("קולמוס", big, 24, 22), (how.as_str(), plain, 150, 20)] {
            let old = SelectObject(dc, font.into());
            let mut t = wide(text);
            t.pop();
            DrawTextW(dc, &mut t, &mut RECT { left: px(x, dpi), top: px(y, dpi), right: r.right - px(20, dpi), bottom: r.bottom }, DT_NOPREFIX);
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
            SetTextColor(dc, if matches!(id, NOTE | MEANS | HEARD) { GRAY } else { INK });
            SetBkColor(dc, COLORREF(GetSysColor(COLOR_WINDOW)));
            return LRESULT(GetSysColorBrush(COLOR_WINDOW).0 as isize);
        },
        WM_TIMER => tick(window),
        WM_DPICHANGED => unsafe {
            let r = &*(l.0 as *const RECT);
            let _ = SetWindowPos(window, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE);
            build(window);
        },
        WM_DESTROY => {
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
