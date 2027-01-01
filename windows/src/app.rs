//! The main thread: the icon by the clock, and what connects Windows to the dictations in core/src/dictation.rs.

use crate::pill::{self, Pill};
use crate::{chord, field, keys, mic, package, settings, startup, update};
use kolmus_core::dictation::{self, Dictations, Field, Say, Show};
use kolmus_core::prefs::{self, Prefs};
use kolmus_core::ui::{self, fill, t};
use kolmus_core::{lang, update as latest};
use std::cell::RefCell;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering::Relaxed};
use std::sync::mpsc::Receiver;
use std::thread::JoinHandle;
use std::time::Duration;
use windows::Foundation::Uri;
use windows::Storage::StorageFile;
use windows::System::Launcher;
use windows::Win32::Foundation::*;
use windows::Win32::Globalization::{GetUserPreferredUILanguages, MUI_LANGUAGE_NAME};
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::*;
use windows::Win32::System::Ole::CF_UNICODETEXT;
use windows::Win32::System::Threading::{CreateMutexW, WaitForSingleObject};
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, PWSTR, Result, w};

const CLASS: PCWSTR = w!("Kolmus");
pub const WM_KEY: u32 = WM_APP;
const WM_NEWS: u32 = WM_APP + 1;
const WM_ICON: u32 = WM_APP + 2;
const WM_AGAIN: u32 = WM_APP + 3;
const WM_NEWEST: u32 = WM_APP + 4;
const UPDATES: usize = 2; // a timer

const OPEN_SETTINGS: usize = 1;
const EXIT: usize = 2;
const DOWNLOAD: usize = 3;
const VERSION: &str = env!("CARGO_PKG_VERSION");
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

/// What a dictation needs of Windows.
pub struct Desktop;

impl dictation::Desktop for Desktop {
    const PASTE: &'static str = "Ctrl+V";
    fn front() -> Option<isize> {
        let w = unsafe { GetForegroundWindow() };
        (!w.is_invalid()).then_some(w.0 as isize)
    }
    fn look() -> Receiver<Field> {
        field::look()
    }
    fn type_text(delete: usize, text: &str) {
        keys::type_text(delete, text);
    }
    fn clicked() -> bool {
        keys::clicked()
    }
    fn watch_clicks(on: bool) {
        keys::watch_clicks(on);
    }
    fn typed(yes: bool) {
        keys::TYPED.store(yes, Relaxed);
    }
    fn over(id: u32) {
        keys::OVER.end(id);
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
        ui::set(&self.prefs.interface, &language());
        keys::shortcut(self.prefs.shortcut);
        self.dictations.warm(&self.prefs);
        icon(NIM_MODIFY, self.keys_name());
    }

    /// Once a day, if the user wants it. The answer comes in WM_NEWEST.
    pub fn look_for_updates(&mut self) {
        if !latest::due(&self.prefs) {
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
        if let Some(v) = latest::found(&mut self.prefs, newest, VERSION) {
            self.note(&fill("windows.update", &[("version", &v)]));
        }
    }

    fn keys_name(&self) -> &'static str {
        chord::CHOICES[self.prefs.shortcut].1
    }

    fn show(&mut self, s: Option<Show>) {
        if s.is_some_and(|s| self.pill.show(s)) {
            unsafe { SetTimer(Some(main_window()), 1, pill::TICK, None) };
        }
    }

    fn key(&mut self, what: usize) {
        let say = [Say::Start, Say::Free, Say::Finish, Say::Cancel, Say::Touched].into_iter().find(|s| *s as usize == what);
        if say == Some(Say::Start) {
            settings::stop_check();
        }
        let show = say.and_then(|s| self.dictations.key(s, &self.prefs));
        self.show(show);
    }

    fn news(&mut self) {
        let show = self.dictations.news(&mut self.prefs);
        self.show(show);
    }

    /// Unless there is something more urgent to show.
    pub fn note(&mut self, s: &str) {
        if self.dictations.idle() {
            self.show(Some(Show::Note(s.into())));
        }
    }
}

/// The language that Windows is in, such as en-US.
fn language() -> String {
    let (mut all, mut count, mut size) = ([0u16; 256], 0, 256);
    let _ = unsafe { GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, Some(PWSTR(all.as_mut_ptr())), &mut size) };
    String::from_utf16_lossy(all.split(|c| *c == 0).next().unwrap()) // the first is the one in use
}

/// Called from other threads: there is news of a dictation.
fn wake() {
    let _ = unsafe { PostMessageW(Some(main_window()), WM_NEWS, WPARAM(0), LPARAM(0)) };
}

/// Opens an address in the program that Windows has for it. Windows starts that program, and not this one: the Store
/// does not like programs that can start others (ShellExecute), and Windows in S mode does not let them.
pub fn launch(address: &'static str) -> JoinHandle<Result<bool>> {
    ask(move || Launcher::LaunchUriAsync(&Uri::CreateUri(&HSTRING::from(address))?)?.join())
}

/// The same with a file.
pub fn launch_file(file: &Path) -> JoinHandle<Result<bool>> {
    let file = HSTRING::from(file);
    ask(move || Launcher::LaunchFileAsync(&StorageFile::GetFileFromPathAsync(&file)?.join()?)?.join())
}

/// On a thread of its own: see startup::task.
fn ask(launch: impl FnOnce() -> Result<bool> + Send + 'static) -> JoinHandle<Result<bool>> {
    std::thread::spawn(launch)
}

/// Asks once, in so many words, whether it may use the internet.
fn ask_about_updates() {
    static ASKING: AtomicBool = AtomicBool::new(false);
    if with(|a| a.prefs.updates.is_some()) || ASKING.swap(true, Relaxed) {
        return;
    }
    let way = if ui::rtl() { MB_RTLREADING | MB_RIGHT } else { MESSAGEBOX_STYLE(0) };
    let style = MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2 | MB_SETFOREGROUND | way;
    let answer = unsafe { MessageBoxW(settings::window(), PCWSTR(wide(t("update.ask")).as_ptr()), PCWSTR(wide(t("app")).as_ptr()), style) };
    with(|a| {
        a.prefs.updates = Some(answer == IDYES);
        a.prefs.save();
        a.look_for_updates();
    });
    settings::refresh();
}

/// False when another program did not let go of the clipboard.
fn copy(text: &str) -> bool {
    let t = wide(text);
    let mut done = false;
    unsafe {
        // another program may be holding it
        if (0..10).all(|i| {
            std::thread::sleep(Duration::from_millis(i * 5));
            OpenClipboard(Some(main_window())).is_err()
        }) {
            return false;
        }
        let _ = EmptyClipboard();
        if let Ok(h) = GlobalAlloc(GMEM_MOVEABLE, t.len() * 2) {
            let p = GlobalLock(h);
            if !p.is_null() {
                std::ptr::copy_nonoverlapping(t.as_ptr(), p.cast(), t.len());
                let _ = GlobalUnlock(h);
                done = SetClipboardData(CF_UNICODETEXT.0 as u32, Some(HANDLE(h.0))).is_ok();
            }
        }
        let _ = CloseClipboard();
    }
    done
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
    // the last stays 0, however long it is in some language
    for (to, from) in d.szTip[..127].iter_mut().zip(wide(&fill("windows.tip", &[("keys", keys)]))) {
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
    let (circle, choice, recent, newer) = with(|a| (a.prefs.circle(), a.prefs.choice(), a.prefs.recent.clone(), latest::waiting(&a.prefs, VERSION).map(String::from)));
    let add = |m: HMENU, id: usize, text: &str, on: bool| {
        let flags = MF_STRING | if on { MF_CHECKED } else { MF_UNCHECKED };
        let _ = unsafe { AppendMenuW(m, flags, id, PCWSTR(wide(&text.replace('&', "&&")).as_ptr())) };
    };
    unsafe {
        let (Ok(m), Ok(old)) = (CreatePopupMenu(), CreatePopupMenu()) else { return };
        if let Some(v) = newer {
            add(m, DOWNLOAD, &fill("menu.download", &[("version", &v)]), false);
            let _ = AppendMenuW(m, MF_SEPARATOR, 0, None);
        }
        if circle.len() > 1 {
            for (i, c) in circle.iter().enumerate() {
                add(m, LANGUAGES + i, &fill(if i == 0 { "menu.together" } else { "menu.only" }, &[("languages", &lang::names(c))]), *c == choice);
            }
            let _ = AppendMenuW(m, MF_SEPARATOR, 0, None);
        }
        if !recent.is_empty() {
            for (i, t) in recent.iter().enumerate() {
                let short: String = t.replace('\n', " ").chars().take(50).collect();
                add(old, RECENT + i, &if short.chars().count() == 50 { short + "…" } else { short }, false);
            }
            let _ = AppendMenuW(m, MF_POPUP, old.0 as usize, PCWSTR(wide(t("menu.recent")).as_ptr()));
        }
        add(m, OPEN_SETTINGS, t("menu.settings"), false);
        add(m, EXIT, t("menu.exit"), false);
        let mut at = POINT::default();
        let _ = GetCursorPos(&mut at);
        let _ = SetForegroundWindow(window); // or the menu stays open after a click elsewhere
        let way = if ui::rtl() { TPM_LAYOUTRTL } else { TPM_LEFTALIGN };
        let id = TrackPopupMenu(m, TPM_RETURNCMD | TPM_NONOTIFY | way | TPM_BOTTOMALIGN, at.x, at.y, None, window, None).0 as usize;
        if recent.is_empty() {
            let _ = DestroyMenu(old);
        }
        let _ = DestroyMenu(m);
        match id {
            OPEN_SETTINGS => open_settings(),
            DOWNLOAD => drop(launch(update::PAGE)),
            EXIT => drop(DestroyWindow(window)),
            RECENT.. => drop(copy(&recent[id - RECENT])),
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
        WM_NEWS => with(App::news),
        WM_ICON if matches!(l.0 as u32, WM_LBUTTONUP | WM_RBUTTONUP) => menu(window),
        WM_AGAIN => open_settings(),
        WM_NEWEST => {
            // SAFETY: look_for_updates made it, and sends it once
            let v = unsafe { Box::from_raw(l.0 as *mut String) };
            with(|a| a.found(*v));
        }
        WM_TIMER if w.0 == UPDATES => with(App::look_for_updates),
        WM_TIMER if w.0 == settings::DOWNLOAD => settings::downloading(),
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

/// Whether Kolmus that already runs, with this window, is an older Kolmus.exe: then it makes room for this one. Otherwise
/// a new version that is opened would only show the settings of the old one.
fn replaces(window: HWND) -> bool {
    let Some((path, process)) = package::program(window) else { return false };
    let mine = std::env::current_exe().unwrap_or_default();
    if package::inside() || package::from_store(&path) || path == mine || !package::version(&path).is_none_or(|v| latest::newer(VERSION, &v)) {
        return false;
    }
    unsafe {
        let _ = PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0));
        let gone = WaitForSingleObject(process, 5000) == WAIT_OBJECT_0;
        let _ = CloseHandle(process);
        gone
    }
}

pub fn run() {
    package::settle();
    std::panic::set_hook(Box::new(|p| {
        let _ = std::fs::create_dir_all(prefs::folder());
        let _ = std::fs::write(prefs::folder().join("error.txt"), format!("{}\n{p}\n", env!("CARGO_PKG_VERSION")));
    }));
    unsafe {
        // one is enough, also of Kolmus.exe and the Store's together; the second only shows that it is running, unless it
        // is a newer version
        let _only = CreateMutexW(None, false, w!("Local\\Kolmus"));
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let running = if startup::quiet() { None } else { FindWindowW(CLASS, None).ok() };
            if !running.is_some_and(|w| replaces(w)) {
                if let Some(w) = running {
                    let _ = AllowSetForegroundWindow(ASFW_ANY);
                    let _ = PostMessageW(Some(w), WM_AGAIN, WPARAM(0), LPARAM(0));
                }
                return;
            }
        }
        let module = GetModuleHandleW(None).unwrap_or_default();
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(events), hInstance: module.into(), lpszClassName: CLASS, ..Default::default() });
        let window = CreateWindowExW(WINDOW_EX_STYLE(0), CLASS, w!("Kolmus"), WS_POPUP, 0, 0, 0, 0, None, None, Some(module.into()), None).expect("no window");
        MAIN.store(window.0 as isize, Relaxed);

        let mut prefs = Prefs::load(&chord::NAMES);
        if package::inside() {
            prefs.updates = Some(false); // the Store brings them, so there is nothing to ask the user
        }
        let app = App { prefs, pill: Pill::new(), dictations: Dictations::new(mic::SYSTEM, wake) };
        let first = app.prefs.first;
        APP.set(Some(app));
        keys::listen();
        icon(NIM_ADD, with(|a| a.keys_name()));
        with(|a| a.settings_changed());
        if with(|a| a.prefs.first_login()) {
            startup::begin();
        } else if !package::inside() && startup::is_on() {
            startup::set(true); // the program may have moved
        }
        SetTimer(Some(window), UPDATES, 60 * 60 * 1000, None);
        with(App::look_for_updates);
        if first {
            open_settings();
        } else if !startup::quiet() {
            with(|a| a.note(&fill("ready", &[("keys", a.keys_name())])));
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

#[cfg(test)]
mod tests {
    #[test]
    #[ignore = "opens the settings of Windows, and then tests/live.rs cannot put its window in front. Run it after it"]
    fn windows_opens_addresses() {
        let opened = super::launch("ms-settings:startupapps").join().unwrap();
        std::thread::sleep(std::time::Duration::from_secs(3));
        let _ = std::process::Command::new("taskkill").args(["/f", "/im", "SystemSettings.exe"]).output();
        assert_eq!(opened, Ok(true));
    }
}
