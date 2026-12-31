//! The main thread: the icon by the clock, and each dictation from the shortcut to the text in the field.

use crate::chord::{self, Say};
use crate::engine::{Engine, News, Take};
use crate::field::{self, Field};
use crate::pill::{self, Pill, Show};
use crate::prefs::{self, Prefs};
use crate::{keys, lang, settings, startup, text, update};
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering::Relaxed};
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::*;
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::*;
use windows::Win32::System::Ole::CF_UNICODETEXT;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

const CLASS: PCWSTR = w!("Kolmus");
pub const WM_KEY: u32 = WM_APP;
pub const WM_NEWS: u32 = WM_APP + 1;
const WM_ICON: u32 = WM_APP + 2;
const WM_AGAIN: u32 = WM_APP + 3;
const WM_NEWEST: u32 = WM_APP + 4;
const UPDATES: usize = 2; // a timer

const OPEN_SETTINGS: usize = 1;
const EXIT: usize = 2;
const DOWNLOAD: usize = 3;
const LANGUAGES: usize = 100;
const RECENT: usize = 200;

static MAIN: AtomicIsize = AtomicIsize::new(0);
thread_local!(static APP: RefCell<Option<App>> = const { RefCell::new(None) });

pub fn main_window() -> HWND {
    HWND(MAIN.load(Relaxed) as _)
}
/// The state of the main thread. Not to be held over a call that can bring another message in.
pub fn with<R>(f: impl FnOnce(&mut App) -> R) -> R {
    APP.with_borrow_mut(|a| f(a.as_mut().unwrap()))
}
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// One dictation, and what of it is in the field.
struct Dictation {
    take: Take,
    began: Instant,
    /// The keys are up, and the last words are on their way.
    ending: bool,
    free: bool,
    /// Where the text goes: known once there is some.
    place: Option<Place>,
    look: Option<Receiver<Field>>,
    typed: String,
    before: String,
}

struct Place {
    window: HWND,
    /// Text can go in, and nothing moved the cursor since.
    open: bool,
    /// A space before the first word.
    space: bool,
}

pub struct App {
    pub prefs: Prefs,
    engine: Engine,
    news: Receiver<News>,
    pill: Pill,
    dictations: Vec<Dictation>,
    /// Where the last dictation ended, and with what, as long as the cursor is still there.
    last: Option<(HWND, char)>,
}

impl App {
    pub fn settings_changed(&mut self) {
        self.prefs.save();
        keys::shortcut(self.prefs.shortcut);
        let name = self.keys_name();
        self.engine.warm(&self.prefs.choice());
        icon(NIM_MODIFY, name);
    }

    /// The newer version, when one was found.
    fn newer(&self) -> Option<&str> {
        (self.prefs.updates == Some(true) && update::newer(&self.prefs.newest, env!("CARGO_PKG_VERSION"))).then_some(&*self.prefs.newest)
    }

    /// Once a day, if the user wants it. The answer comes in WM_NEWEST.
    pub fn look_for_updates(&mut self) {
        let now = seconds();
        if self.prefs.updates != Some(true) || (now >= self.prefs.looked && now - self.prefs.looked < update::DAY) {
            return;
        }
        std::thread::spawn(|| {
            if let Some(v) = update::ask() {
                let l = LPARAM(Box::into_raw(Box::new(v)) as isize);
                let _ = unsafe { PostMessageW(Some(main_window()), WM_NEWEST, WPARAM(0), l) };
            }
        });
    }

    fn found(&mut self, newest: String) {
        let news = newest != self.prefs.newest;
        self.prefs.looked = seconds();
        self.prefs.newest = newest;
        self.prefs.save();
        if news && let Some(v) = self.newer() {
            self.note(&format!("יש גרסה חדשה של קולמוס: {v}. ההורדה בתפריט שליד השעון."));
        }
    }

    fn keys_name(&self) -> &'static str {
        chord::CHOICES[self.prefs.shortcut].1
    }

    fn show(&mut self, s: Show) {
        if self.pill.show(s) {
            unsafe { SetTimer(Some(main_window()), 1, pill::TICK, None) };
        }
    }

    /// What the strip has to show for the newest dictation.
    fn show_state(&mut self) {
        let s = match self.dictations.last() {
            None => Show::Nothing,
            Some(d) if d.ending => Show::Busy,
            Some(d) => {
                let hidden = d.place.as_ref().is_some_and(|p| !p.open);
                Show::Listen { free: d.free, tell: self.prefs.tell_of_space(), text: if hidden { d.before.clone() } else { String::new() } }
            }
        };
        self.show(s);
    }

    fn key(&mut self, what: usize) {
        const START: usize = Say::Start as usize;
        const FREE: usize = Say::Free as usize;
        const FINISH: usize = Say::Finish as usize;
        const CANCEL: usize = Say::Cancel as usize;
        match what {
            START => {
                self.finish();
                let take = self.engine.start(&self.prefs.choice(), text::context(&self.prefs.dictionary));
                self.dictations.push(Dictation {
                    take,
                    began: Instant::now(),
                    ending: false,
                    free: false,
                    place: None,
                    look: Some(field::look()),
                    typed: String::new(),
                    before: String::new(),
                });
            }
            FREE => {
                if let Some(d) = self.dictations.last_mut() {
                    d.free = true;
                }
            }
            FINISH => self.finish(),
            CANCEL => {
                if let Some(mut d) = self.dictations.pop_if(|d| !d.ending) {
                    d.erase();
                }
            }
            _ => {
                // the cursor may be elsewhere now. A dictation with nothing written yet goes to the new place
                for d in &mut self.dictations {
                    match &mut d.place {
                        Some(p) if !d.typed.is_empty() => p.open = false,
                        p => (*p, d.look) = (None, None),
                    }
                }
                self.last = None;
                keys::watch_clicks(!self.dictations.is_empty());
                return;
            }
        }
        keys::TYPED.store(false, Relaxed);
        keys::watch_clicks(!self.dictations.is_empty() || self.last.is_some());
        self.show_state();
    }

    fn finish(&mut self) {
        if let Some(d) = self.dictations.last_mut() {
            d.take.finish();
            d.ending = true;
        }
    }

    fn polish(&self, s: &str) -> String {
        text::polish(s, &self.prefs.dictionary, self.prefs.fillers, self.prefs.commands)
    }

    fn news(&mut self, n: News) {
        let (News::Heard { id, .. } | News::Done { id, .. } | News::Failed { id, .. }) = &n;
        let Some(i) = self.dictations.iter().position(|d| d.take.id == *id) else { return };
        match n {
            News::Heard { all, sure, .. } => {
                let (now, sure) = (self.polish(&all), self.polish(&sure));
                if now.is_empty() {
                    return;
                }
                let last = self.last;
                let d = &mut self.dictations[i];
                d.arrive(&now, last);
                let plan = text::plan(&d.typed, &d.before, &now, sure.split(' ').filter(|w| !w.is_empty()).count());
                d.write(&plan);
                d.before = now;
                self.show_state();
            }
            News::Done { all, mute, .. } => {
                let now = self.polish(&all);
                let last = self.last;
                let mut d = self.dictations.remove(i);
                if now.is_empty() {
                    d.erase();
                    self.show_state();
                    if mute {
                        self.note("המיקרופון החזיר שקט מוחלט. בדוק שהוא לא מושתק, ושהוא המיקרופון שנבחר ב-Windows.");
                    } else if d.began.elapsed() > Duration::from_millis(1500) {
                        self.note("לא שמעתי דיבור");
                    }
                    return;
                }
                d.arrive(&now, last);
                let done = d.write(&now);
                self.prefs.remember(&now, d.free);
                self.show_state();
                if done {
                    self.last = d.place.as_ref().zip(now.chars().last()).map(|(p, c)| (p.window, c));
                } else {
                    copy(&now);
                    self.note(if d.typed.is_empty() { "אין כאן שדה טקסט. הטקסט הועתק, ו-Ctrl+V מדביק אותו." } else { "הסמן זז באמצע. הטקסט המלא הועתק, ו-Ctrl+V מדביק אותו." });
                }
            }
            News::Failed { why, .. } => {
                self.dictations.remove(i);
                self.show_state();
                self.note(&why);
            }
        }
        keys::watch_clicks(!self.dictations.is_empty() || self.last.is_some());
    }

    /// Unless there is something more urgent to show.
    fn note(&mut self, s: &str) {
        if self.dictations.is_empty() {
            self.show(Show::Note(s.into()));
        }
    }
}

impl Dictation {
    /// Finds out where the first words go.
    fn arrive(&mut self, first: &str, last: Option<(HWND, char)>) {
        if self.place.is_some() {
            return;
        }
        keys::clicked();
        let window = unsafe { GetForegroundWindow() };
        let look = self.look.take().unwrap_or_else(field::look);
        let f = look.recv_timeout(Duration::from_millis(600)).unwrap_or_default();
        let before = f.before.unwrap_or(last.filter(|l| l.0 == window).map(|l| l.1));
        self.place = Some(Place { window, open: f.takes_text && !window.is_invalid(), space: text::spaced(before, first) });
    }

    /// Makes the field say this instead of what is there from this dictation. False when it no longer can.
    fn write(&mut self, text: &str) -> bool {
        let Some(p) = &mut self.place else { return false };
        p.open = p.open && p.window == unsafe { GetForegroundWindow() } && (self.typed.is_empty() || !keys::clicked());
        if !p.open {
            return false;
        }
        let (delete, add) = text::edit(&self.typed, text);
        // the space before the first word comes and goes with it
        let space = if p.space && self.typed.is_empty() && !text.is_empty() { " " } else { "" };
        let delete = delete + (p.space && text.is_empty() && !self.typed.is_empty()) as usize;
        keys::type_text(delete, &format!("{space}{add}"));
        self.typed = text.into();
        keys::TYPED.store(!self.ending && !text.is_empty(), Relaxed);
        true
    }

    fn erase(&mut self) {
        self.write("");
    }
}

fn seconds() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Opens a file or an address in the program that Windows has for it.
pub fn launch(what: &str) {
    unsafe { ShellExecuteW(None, w!("open"), PCWSTR(wide(what).as_ptr()), None, None, SW_SHOWNORMAL) };
}

/// Asks once, in so many words, whether it may use the internet.
fn ask_about_updates() {
    static ASKING: AtomicBool = AtomicBool::new(false);
    if with(|a| a.prefs.updates.is_some()) || ASKING.swap(true, Relaxed) {
        return;
    }
    let text = "קולמוס לא ניגש לאינטרנט. האם לאפשר לו גישה, רק כדי לבדוק פעם ביום אם יצאה גרסה חדשה?\n\nבכל מקרה, מה שאתה אומר לא יוצא מהמחשב. אפשר לשנות את זה בהגדרות.";
    let style = MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2 | MB_RTLREADING | MB_RIGHT | MB_SETFOREGROUND;
    let answer = unsafe { MessageBoxW(settings::window(), PCWSTR(wide(text).as_ptr()), w!("קולמוס"), style) };
    with(|a| {
        a.prefs.updates = Some(answer == IDYES);
        a.prefs.save();
        a.look_for_updates();
    });
    settings::refresh();
}

fn copy(text: &str) {
    let t = wide(text);
    unsafe {
        // another program may be holding it
        if (0..10).all(|i| {
            std::thread::sleep(Duration::from_millis(i * 5));
            OpenClipboard(Some(main_window())).is_err()
        }) {
            return;
        }
        let _ = EmptyClipboard();
        if let Ok(h) = GlobalAlloc(GMEM_MOVEABLE, t.len() * 2) {
            let p = GlobalLock(h);
            if !p.is_null() {
                std::ptr::copy_nonoverlapping(t.as_ptr(), p.cast(), t.len());
                let _ = GlobalUnlock(h);
                let _ = SetClipboardData(CF_UNICODETEXT.0 as u32, Some(HANDLE(h.0)));
            }
        }
        let _ = CloseClipboard();
    }
}

fn icon(what: NOTIFY_ICON_MESSAGE, keys: &str) {
    let mut d = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: main_window(),
        uID: 1,
        uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
        uCallbackMessage: WM_ICON,
        ..Default::default()
    };
    for (to, from) in d.szTip.iter_mut().zip(wide(&format!("קולמוס: מחזיקים {keys} ומדברים"))) {
        *to = from;
    }
    unsafe {
        let module = GetModuleHandleW(None).unwrap_or_default();
        let size = GetSystemMetrics(SM_CXSMICON);
        d.hIcon = LoadImageW(Some(module.into()), PCWSTR(1 as _), IMAGE_ICON, size, size, LR_SHARED).map(|h| HICON(h.0)).unwrap_or_default();
        let _ = Shell_NotifyIconW(what, &d);
    }
}

fn menu(window: HWND) {
    let (circle, choice, recent, newer) = with(|a| (a.prefs.circle(), a.prefs.choice(), a.prefs.recent.clone(), a.newer().map(String::from)));
    let add = |m: HMENU, id: usize, text: &str, on: bool| {
        let flags = MF_STRING | if on { MF_CHECKED } else { MF_UNCHECKED };
        let _ = unsafe { AppendMenuW(m, flags, id, PCWSTR(wide(&text.replace('&', "&&")).as_ptr())) };
    };
    unsafe {
        let (Ok(m), Ok(old)) = (CreatePopupMenu(), CreatePopupMenu()) else { return };
        if let Some(v) = newer {
            add(m, DOWNLOAD, &format!("להורדת גרסה {v}"), false);
            let _ = AppendMenuW(m, MF_SEPARATOR, 0, None);
        }
        if circle.len() > 1 {
            for (i, c) in circle.iter().enumerate() {
                add(m, LANGUAGES + i, &if i == 0 { format!("{} ביחד", lang::names(c)) } else { format!("רק {}", lang::names(c)) }, *c == choice);
            }
            let _ = AppendMenuW(m, MF_SEPARATOR, 0, None);
        }
        if !recent.is_empty() {
            for (i, t) in recent.iter().enumerate() {
                let short: String = t.replace('\n', " ").chars().take(50).collect();
                add(old, RECENT + i, &if short.chars().count() == 50 { short + "…" } else { short }, false);
            }
            let _ = AppendMenuW(m, MF_POPUP, old.0 as usize, w!("העתקת הכתבה קודמת"));
        }
        add(m, OPEN_SETTINGS, "הגדרות", false);
        add(m, EXIT, "יציאה", false);
        let mut at = POINT::default();
        let _ = GetCursorPos(&mut at);
        let _ = SetForegroundWindow(window); // or the menu stays open after a click elsewhere
        let id = TrackPopupMenu(m, TPM_RETURNCMD | TPM_NONOTIFY | TPM_LAYOUTRTL | TPM_BOTTOMALIGN, at.x, at.y, None, window, None).0 as usize;
        if recent.is_empty() {
            let _ = DestroyMenu(old);
        }
        let _ = DestroyMenu(m);
        match id {
            OPEN_SETTINGS => open_settings(),
            DOWNLOAD => launch(update::PAGE),
            EXIT => drop(DestroyWindow(window)),
            RECENT.. => copy(&recent[id - RECENT]),
            LANGUAGES.. => with(|a| {
                a.prefs.choose(&circle[id - LANGUAGES]);
                a.settings_changed();
            }),
            _ => {}
        }
    }
}

fn open_settings() {
    settings::open();
    ask_about_updates();
}

extern "system" fn events(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    thread_local!(static TASKBAR: u32 = unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) });
    match message {
        WM_KEY => with(|a| a.key(w.0)),
        WM_NEWS => {
            // all there is: only the newest text of each dictation matters
            let news: Vec<News> = with(|a| a.news.try_iter().collect());
            let late: Vec<bool> = (0..news.len())
                .map(|i| matches!((&news[i], news.get(i + 1)), (News::Heard { id, .. }, Some(News::Heard { id: next, .. } | News::Done { id: next, .. })) if id == next))
                .collect();
            news.into_iter().zip(late).filter(|(_, late)| !late).for_each(|(n, _)| with(|a| a.news(n)));
        }
        WM_ICON if matches!(l.0 as u32, WM_LBUTTONUP | WM_RBUTTONUP) => menu(window),
        WM_AGAIN => open_settings(),
        WM_NEWEST => {
            // SAFETY: look_for_updates made it, and sends it once
            let v = unsafe { Box::from_raw(l.0 as *mut String) };
            with(|a| a.found(*v));
        }
        WM_TIMER if w.0 == UPDATES => with(App::look_for_updates),
        WM_TIMER => {
            if !with(|a| a.pill.tick()) {
                let _ = unsafe { KillTimer(Some(window), 1) };
            }
        }
        WM_DESTROY => {
            icon(NIM_DELETE, "");
            unsafe { PostQuitMessage(0) };
        }
        m if m == TASKBAR.with(|t| *t) => icon(NIM_ADD, with(|a| a.keys_name())),
        _ => return unsafe { DefWindowProcW(window, message, w, l) },
    }
    LRESULT(0)
}

pub fn run() {
    std::panic::set_hook(Box::new(|p| {
        let _ = std::fs::create_dir_all(prefs::folder());
        let _ = std::fs::write(prefs::folder().join("error.txt"), format!("{}\n{p}\n", env!("CARGO_PKG_VERSION")));
    }));
    unsafe {
        // one is enough; the second only shows that it is running
        let _only = CreateMutexW(None, false, w!("Local\\Kolmus"));
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if let Ok(w) = FindWindowW(CLASS, None) {
                let _ = AllowSetForegroundWindow(ASFW_ANY);
                let _ = PostMessageW(Some(w), WM_AGAIN, WPARAM(0), LPARAM(0));
            }
            return;
        }
        let module = GetModuleHandleW(None).unwrap_or_default();
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(events), hInstance: module.into(), lpszClassName: CLASS, ..Default::default() });
        let window = CreateWindowExW(WINDOW_EX_STYLE(0), CLASS, w!("Kolmus"), WS_POPUP, 0, 0, 0, 0, None, None, Some(module.into()), None).expect("no window");
        MAIN.store(window.0 as isize, Relaxed);

        let (engine, news) = Engine::new();
        let app = App { prefs: Prefs::load(), engine, news, pill: Pill::new(), dictations: Vec::new(), last: None };
        let first = app.prefs.first;
        APP.set(Some(app));
        keys::listen();
        icon(NIM_ADD, with(|a| a.keys_name()));
        with(|a| a.settings_changed());
        if startup::is_on() {
            startup::set(true); // the program may have moved
        }
        SetTimer(Some(window), UPDATES, 60 * 60 * 1000, None);
        with(App::look_for_updates);
        if first {
            open_settings();
        } else if !std::env::args().any(|a| a == startup::QUIET) {
            with(|a| a.note(&format!("קולמוס מוכן. מחזיקים {} ומדברים.", a.keys_name())));
            ask_about_updates();
        }

        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            if settings::window().is_some_and(|w| IsDialogMessageW(w, &m).as_bool()) {
                continue; // Tab goes between the controls
            }
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        // what is still being recognized is not worth waiting for
        std::process::exit(0);
    }
}
