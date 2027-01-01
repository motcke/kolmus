//! The whole program on a real Windows desktop: real keys, real windows, and recordings in place of the microphone.
//!   CLIPS=folder cargo test --release --features tape --test live
//! CLIPS holds the clips that clips.sh fetches. Leaves pictures of the screen in SHOTS, when it is set.
//! It takes over the keyboard for a few minutes.
#![cfg(all(windows, feature = "tape"))]

#[path = "../src/field.rs"]
mod field;

use std::path::PathBuf;
use std::process::{Child, Command};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::Memory::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

const CTRL: u16 = 0xA2;
const WIN: u16 = 0x5B;
const SPACE: u16 = 0x20;
const ESC: u16 = 0x1B;
const LEFT: u16 = 0x25;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// Lets windows of this thread live, for so long.
fn wait(ms: u64) -> Vec<u32> {
    let end = Instant::now() + Duration::from_millis(ms);
    let mut seen = Vec::new();
    loop {
        let mut m = MSG::default();
        while unsafe { PeekMessageW(&mut m, None, 0, 0, PM_REMOVE) }.as_bool() {
            seen.push(m.message);
            unsafe {
                let _ = TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
        if Instant::now() >= end {
            return seen;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn key(vk: u16, down: bool) {
    let extended = if vk == WIN { KEYEVENTF_EXTENDEDKEY } else { KEYBD_EVENT_FLAGS(0) };
    let ki = KEYBDINPUT { wVk: VIRTUAL_KEY(vk), dwFlags: extended | if down { KEYBD_EVENT_FLAGS(0) } else { KEYEVENTF_KEYUP }, ..Default::default() };
    unsafe { SendInput(&[INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki } }], size_of::<INPUT>() as i32) };
    wait(30);
}
fn tap(vk: u16) {
    key(vk, true);
    key(vk, false);
}
fn click(window: HWND, x: i32, y: i32) {
    let mut p = POINT { x, y };
    unsafe {
        let _ = ClientToScreen(window, &mut p);
        let _ = SetCursorPos(p.x, p.y);
    }
    wait(50);
    mouse(MOUSEEVENTF_LEFTDOWN);
    mouse(MOUSEEVENTF_LEFTUP);
    wait(50);
}
fn mouse(what: MOUSE_EVENT_FLAGS) {
    let mi = MOUSEINPUT { dwFlags: what, ..Default::default() };
    unsafe { SendInput(&[INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi } }], size_of::<INPUT>() as i32) };
}
/// Takes a language by its handle, and goes so many rows up or down. The button stays down.
fn take(settings: HWND, row: i32, by: f64) {
    let at = |row: i32| {
        let mut r = RECT::default();
        unsafe { GetWindowRect(GetDlgItem(Some(settings), 101 + 10 * row).unwrap(), &mut r) }.unwrap();
        (r.left.midpoint(r.right), r.top.midpoint(r.bottom))
    };
    let ((x, y), high) = (at(row), at(1).1 - at(0).1);
    let _ = unsafe { SetCursorPos(x, y) };
    wait(50);
    mouse(MOUSEEVENTF_LEFTDOWN);
    for i in 1..=12 {
        let _ = unsafe { SetCursorPos(x, y + (high as f64 * by * i as f64 / 12.0) as i32) };
        mouse(MOUSEEVENTF_MOVE);
        wait(20);
    }
    wait(400);
}

fn text(window: HWND) -> String {
    let mut b = vec![0u16; 20000];
    let n = unsafe { SendMessageW(window, WM_GETTEXT, Some(WPARAM(b.len())), Some(LPARAM(b.as_mut_ptr() as isize))) }.0;
    String::from_utf16_lossy(&b[..n as usize])
}

fn clipboard() -> String {
    unsafe {
        let _ = OpenClipboard(None);
        let s = GetClipboardData(13).map(|h| {
            let g = HGLOBAL(h.0);
            let s = PCWSTR(GlobalLock(g).cast()).to_string().unwrap_or_default();
            let _ = GlobalUnlock(g);
            s
        });
        let _ = CloseClipboard();
        s.unwrap_or_default()
    }
}

fn copy_nothing() {
    unsafe {
        let _ = OpenClipboard(None);
        let _ = EmptyClipboard();
        let _ = CloseClipboard();
    }
}

/// A picture of the screen, as a BMP.
fn shot(name: &str) {
    let Some(dir) = std::env::var_os("SHOTS") else { return };
    unsafe {
        let (w, h) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
        let screen = GetDC(None);
        let dc = CreateCompatibleDC(Some(screen));
        let head = BITMAPINFOHEADER { biSize: 40, biWidth: w, biHeight: h, biPlanes: 1, biBitCount: 32, ..Default::default() };
        let mut bits = std::ptr::null_mut();
        let bitmap = CreateDIBSection(None, &BITMAPINFO { bmiHeader: head, ..Default::default() }, DIB_RGB_COLORS, &mut bits, None, 0).unwrap();
        SelectObject(dc, bitmap.into());
        let _ = BitBlt(dc, 0, 0, w, h, Some(screen), 0, 0, SRCCOPY | CAPTUREBLT);
        let pixels = std::slice::from_raw_parts(bits as *const u8, (w * h * 4) as usize);
        let mut f = b"BM".to_vec();
        for v in [54 + pixels.len() as u32, 0, 54, 40, w as u32, h as u32, 1 | 32 << 16, 0, pixels.len() as u32, 0, 0, 0, 0] {
            f.extend(v.to_le_bytes());
        }
        f.extend(pixels);
        let _ = std::fs::write(PathBuf::from(dir).join(format!("{name}.bmp")), f);
        ReleaseDC(None, screen);
    }
}

struct Kolmus {
    home: PathBuf,
    program: Child,
    seconds: f64,
}

impl Drop for Kolmus {
    fn drop(&mut self) {
        let _ = self.program.kill();
        if let Ok(e) = std::fs::read_to_string(self.home.join("error.txt")) {
            println!("PANIC in kolmus: {e}");
        }
    }
}

impl Kolmus {
    fn start() -> Kolmus {
        Kolmus::with("interface=he\nlanguages=he,en\nupdates=no\n", &["--quiet"])
    }
    fn with(settings: &str, args: &[&str]) -> Kolmus {
        let home = std::env::temp_dir().join("kolmus-live");
        let _ = std::fs::remove_dir_all(&home);
        std::fs::create_dir_all(&home).unwrap();
        std::fs::write(home.join("settings.txt"), settings).unwrap();
        std::fs::write(home.join("mics.txt"), "a=Microphone Array (Realtek(R) Audio)\nb=USB Headset\n").unwrap();
        // SAFETY: nothing else runs yet
        unsafe { std::env::set_var("KOLMUS_HOME", &home) };
        let program = Command::new(env!("CARGO_BIN_EXE_kolmus")).args(args).spawn().unwrap();
        Kolmus { home, program, seconds: 0.0 }
    }
    /// What the microphone with this id hears.
    fn tape_of(&self, id: &str, clip: &str) {
        let f = PathBuf::from(std::env::var("CLIPS").expect("CLIPS")).join(format!("{clip}.pcm"));
        std::fs::write(self.home.join(format!("tape-{id}.txt")), f.to_str().unwrap()).unwrap();
    }
    fn tape(&mut self, clip: &str) {
        let f = PathBuf::from(std::env::var("CLIPS").expect("CLIPS")).join(format!("{clip}.pcm"));
        self.seconds = std::fs::metadata(&f).expect("clip").len() as f64 / 32000.0;
        std::fs::write(self.home.join("tape.txt"), f.to_str().unwrap()).unwrap();
    }
    /// Holds the keys for the length of the clip. What `read` said meanwhile, and in the end.
    fn dictate(&mut self, clip: &str, read: impl Fn() -> String) -> (Vec<String>, String) {
        self.tape(clip);
        key(CTRL, true);
        key(WIN, true);
        let during = self.follow(&read);
        key(WIN, false);
        key(CTRL, false);
        (during, settle(&read))
    }
    fn follow(&self, read: &impl Fn() -> String) -> Vec<String> {
        let end = Instant::now() + Duration::from_secs_f64(self.seconds + 0.2);
        let mut seen: Vec<String> = Vec::new();
        let start = Instant::now();
        while Instant::now() < end {
            wait(60);
            let t = read();
            if seen.last() != Some(&t) {
                println!("      {:5} {t}", start.elapsed().as_millis());
                seen.push(t);
            }
        }
        seen
    }
}

/// The text once it has stopped changing.
fn settle(read: &impl Fn() -> String) -> String {
    let start = Instant::now();
    let (mut t, mut since) = (read(), Instant::now());
    while since.elapsed() < Duration::from_millis(2500) && start.elapsed() < Duration::from_secs(20) {
        wait(20);
        let now = read();
        if now != t {
            (t, since) = (now, Instant::now());
        }
    }
    println!("    last change {} ms after the keys went up", (since - start).as_millis());
    t
}

fn up() -> bool {
    [CTRL, 0xA3, WIN, 0x5C, 0x10, 0x12].iter().all(|k| unsafe { GetAsyncKeyState(*k as i32) } >= 0)
}

extern "system" fn plain(w: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT {
    unsafe { DefWindowProcW(w, m, a, b) }
}

fn control(parent: HWND, class: PCWSTR, style: u32, y: i32, h: i32) -> HWND {
    unsafe { CreateWindowExW(WINDOW_EX_STYLE(0), class, w!(""), WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(style), 10, y, 860, h, Some(parent), None, None, None) }.unwrap()
}

/// A page in a browser that writes what is in it to its title.
fn browser(k: &mut Kolmus, body: &str, name: &str) -> Option<(Vec<String>, String)> {
    let exe = [r"C:\Program Files\Google\Chrome\Application\chrome.exe", r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"].into_iter().find(|p| std::path::Path::new(p).exists())?;
    let page = k.home.join(format!("{name}.html"));
    let script = "onload=()=>{let e=document.getElementById('x');e&&e.focus();setInterval(()=>document.title='T:'+(e?e.value??e.innerText:'')+'|'+(window.keys||''),50);onkeydown=e=>window.keys=(window.keys||'')+'k'}";
    std::fs::write(&page, format!("<!doctype html><meta charset=utf-8><script>{script}</script>{body}")).unwrap();
    let mut b = Command::new(exe)
        .args(["--no-first-run", "--no-default-browser-check", "--disable-sync", "--new-window"])
        .arg(format!("--user-data-dir={}", k.home.join("browser").display()))
        .arg(format!("file:///{}", page.display().to_string().replace('\\', "/")))
        .spawn()
        .ok()?;
    let title = || {
        let mut t = [0u16; 4000];
        let n = unsafe { GetWindowTextW(GetForegroundWindow(), &mut t) };
        String::from_utf16_lossy(&t[..n as usize]).split_once("T:").map_or(String::new(), |(_, t)| t.rsplit_once('|').map_or(t, |(t, _)| t).to_string())
    };
    let whole = || {
        let mut t = [0u16; 4000];
        let n = unsafe { GetWindowTextW(GetForegroundWindow(), &mut t) };
        String::from_utf16_lossy(&t[..n as usize])
    };
    let start = Instant::now();
    while !whole().contains("T:") && start.elapsed() < Duration::from_secs(40) {
        wait(200);
    }
    wait(1500);
    if !whole().contains("T:") {
        println!("    {name}: the browser did not open its page; skipped");
        let _ = b.kill();
        return None;
    }
    let r = k.dictate("hebrew_speech_kan-383", title);
    shot(name);
    println!("    {name}: {:?}", field::look().recv_timeout(Duration::from_secs(3)));
    let _ = b.kill();
    let _ = Command::new("taskkill").args(["/f", "/im", exe.rsplit('\\').next().unwrap()]).output();
    wait(1500);
    Some(r)
}

#[test]
fn live() {
    let mut bad: Vec<String> = Vec::new();
    let mut check = |what: &str, ok: bool| {
        println!("{} {what}", if ok { "ok  " } else { "BAD " });
        if !ok {
            bad.push(what.into());
        }
    };
    let window = unsafe {
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(plain), lpszClassName: w!("Live"), hbrBackground: GetSysColorBrush(COLOR_BTNFACE), ..Default::default() });
        CreateWindowExW(WINDOW_EX_STYLE(0), w!("Live"), w!("Live"), WS_OVERLAPPEDWINDOW | WS_VISIBLE, 40, 40, 900, 400, None, None, None, None).unwrap()
    };
    let edit = control(window, w!("Edit"), (ES_MULTILINE | ES_AUTOVSCROLL) as u32 | WS_BORDER.0, 10, 200);
    let button = control(window, w!("Button"), 0, 230, 40);
    let front = |c: HWND| unsafe {
        let _ = ShowWindow(window, SW_SHOWNORMAL);
        let _ = SetForegroundWindow(window);
        let _ = SetFocus(Some(c));
        wait(300);
    };
    let clear = || unsafe {
        let _ = SetWindowTextW(edit, w!(""));
        tap(0x23); // End: the cursor may have moved
    };
    let read = || text(edit);
    let mut k = Kolmus::start();
    wait(8000);
    front(edit);
    check("the test window is in front", unsafe { GetForegroundWindow() } == window);

    // hold, talk, let go
    let kan = "בעיקרון אין חוק שאוסר לדוג פה";
    k.tape("hebrew_speech_kan-383");
    key(CTRL, true);
    key(WIN, true);
    wait(k.seconds as u64 * 700);
    shot("listening");
    check("the keys are up for everyone else while they are held", up());
    let during = k.follow(&read);
    println!("    while talking: {during:#?}");
    key(WIN, false);
    key(CTRL, false);
    let first = settle(&read);
    println!("    {first}");
    check("the text was there while talking", during.iter().filter(|t| !t.is_empty()).count() > 2);
    check("and is right in the end", first.contains(kan));
    check("the window is still in front, with no Start menu", unsafe { GetForegroundWindow() } == window && up());

    // and on: with a space between
    let (_, both) = k.dictate("saspeech-375", read);
    println!("    {both}");
    check("a second one goes on after a space", both.starts_with(&format!("{first} ")) && both.contains("קשה לי לתאר") && !both.contains("  "));

    // Win first, long, both languages
    clear();
    k.tape("mix1");
    key(WIN, true);
    key(CTRL, true);
    let during = k.follow(&read);
    key(WIN, false);
    key(CTRL, false);
    let t = settle(&read);
    println!("    {} versions while talking; {t}", during.len());
    shot("long");
    check("Win first, two languages", t.contains(kan) && t.contains("your country") && t.contains("קשה לי לתאר"));
    check("no Start menu when Win was first", unsafe { GetForegroundWindow() } == window && up());

    // without holding
    clear();
    k.tape("hebrew_speech_kan-383");
    key(CTRL, true);
    key(WIN, true);
    tap(SPACE);
    key(CTRL, false);
    key(WIN, false);
    wait(k.seconds as u64 * 700);
    shot("free");
    k.follow(&read);
    tap(SPACE);
    let t = settle(&read);
    println!("    {t}");
    check("free mode, ended with Space, which is not typed", t.contains(kan) && t == t.trim());

    // Esc takes it back
    k.tape("saspeech-375");
    key(CTRL, true);
    key(WIN, true);
    wait(3500);
    let there = read();
    tap(ESC);
    key(CTRL, false);
    key(WIN, false);
    wait(1500);
    println!("    {there} -> {}", read());
    check("Esc takes back what was written", there.len() > t.len() && read() == t);

    // another shortcut with the same keys: to the desktop on the left, where there is none
    key(CTRL, true);
    key(WIN, true);
    key(LEFT, true);
    let all = [CTRL, WIN, LEFT].iter().all(|k| unsafe { GetAsyncKeyState(*k as i32) } < 0);
    key(LEFT, false);
    wait(500);
    key(WIN, false);
    key(CTRL, false);
    wait(500);
    check("Ctrl+Win+another key still reaches Windows", all);
    check("and wrote nothing", read() == t && up());

    // a click in the middle: nothing is deleted, and the text is on the clipboard
    unsafe { SetWindowTextW(edit, w!("שורה ראשונה, שלא יימחק ממנה דבר. ")).unwrap() };
    tap(0x23);
    k.tape("saspeech-375");
    key(CTRL, true);
    key(WIN, true);
    wait(3000);
    click(edit, 400, 5);
    k.follow(&read);
    key(CTRL, false);
    key(WIN, false);
    let t = settle(&read);
    shot("moved");
    println!("    {t} | clipboard: {}", clipboard());
    check("a click in the middle deletes nothing", t.starts_with("שורה ראשונה, שלא יימחק ממנה דבר. ק"));
    check("and the whole text is on the clipboard", clipboard().contains("קשה לי לתאר") && clipboard().contains("הרנדומליים"));

    // nowhere to write
    front(button);
    copy_nothing();
    let (_, t) = k.dictate("hebrew_speech_kan-383", || text(button));
    shot("nowhere");
    check("on a button nothing is typed, and the text is copied", t.is_empty() && clipboard().contains(kan));

    // silence
    front(edit);
    clear();
    let (_, t) = k.dictate("silence", read);
    shot("silence");
    check("silence writes nothing", t.is_empty());

    // the settings
    wait(5000); // until the note about the silence is gone
    let _ = Command::new(env!("CARGO_BIN_EXE_kolmus")).spawn().unwrap().wait();
    wait(1500);
    shot("settings");
    let s = unsafe { FindWindowW(w!("KolmusSettings"), None) }.unwrap_or_default();
    check("a second start opens the settings", !s.is_invalid());
    unsafe {
        let _ = SetForegroundWindow(s);
        for (id, times) in [(110usize, 1), (120, 1), (204, 1)] {
            for _ in 0..times {
                SendMessageW(GetDlgItem(Some(s), id as i32).unwrap(), BM_CLICK, None, None);
            }
        }
        let words = GetDlgItem(Some(s), 206).unwrap();
        SendMessageW(words, 0xB1, Some(WPARAM(0)), Some(LPARAM(-1))); // select all, and type over
        SendMessageW(words, 0xC2, Some(WPARAM(1)), Some(LPARAM(wide("כרישים\r\nגיטהאב = GitHub").as_ptr() as isize)));
    }
    let order = || std::fs::read_to_string(k.home.join("settings.txt")).unwrap_or_default().lines().find_map(|l| l.strip_prefix("order=").map(String::from)).unwrap_or_default();
    let rows = || [100, 110, 120, 130].map(|id| text(unsafe { GetDlgItem(Some(s), id) }.unwrap())).join(" ");
    take(s, 2, -0.8);
    shot("settings-drag");
    check("nothing is saved before the button is up", order() == "he,en,ru,uk");
    mouse(MOUSEEVENTF_LEFTUP);
    wait(700);
    println!("    {} | {}", order(), rows());
    check("a language is dragged to another place", order() == "he,ru,en,uk" && rows() == "עברית רוסית אנגלית אוקראינית");
    tap(0x28);
    wait(200);
    let lower = order();
    tap(0x26);
    wait(200);
    check("and moved by the keyboard", lower == "he,en,ru,uk" && order() == "he,ru,en,uk");
    take(s, 0, 9.0);
    shot("settings-drag-last");
    tap(ESC);
    wait(500);
    mouse(MOUSEEVENTF_LEFTUP);
    wait(300);
    check("Esc puts it back", order() == "he,ru,en,uk" && unsafe { IsWindowVisible(s) }.as_bool());
    take(s, 0, 9.0);
    mouse(MOUSEEVENTF_LEFTUP);
    wait(700);
    let last = order();
    take(s, 3, -9.0);
    mouse(MOUSEEVENTF_LEFTUP);
    wait(700);
    println!("    {last} | {}", order());
    check("from end to end", last == "ru,en,uk,he" && order() == "he,ru,en,uk");
    wait(500);
    shot("settings-changed");
    let (saved, words) = (std::fs::read_to_string(k.home.join("settings.txt")).unwrap_or_default(), std::fs::read_to_string(k.home.join("dictionary.txt")).unwrap_or_default());
    println!("{saved}{words}");
    check("settings are saved", saved.contains("order=he,ru,en,uk") && saved.contains("languages=he,ru") && saved.contains("commands=no") && words.starts_with("כרישים\nגיטהאב"));
    unsafe {
        SendMessageW(GetDlgItem(Some(s), 110).unwrap(), BM_CLICK, None, None); // Russian off
        SendMessageW(GetDlgItem(Some(s), 120).unwrap(), BM_CLICK, None, None); // English on
    }

    // choosing a microphone
    let (list, heard) = unsafe { (GetDlgItem(Some(s), 210).unwrap(), GetDlgItem(Some(s), 212).unwrap()) };
    k.tape("silence");
    k.tape_of("b", "jfk");
    unsafe {
        SendMessageW(list, CB_SETCURSEL, Some(WPARAM(2)), None);
        SendMessageW(s, WM_COMMAND, Some(WPARAM(210 | (CBN_SELCHANGE as usize) << 16)), Some(LPARAM(list.0 as isize)));
    }
    wait(3000);
    shot("microphone-check");
    println!("    {} | {}", text(list), text(heard));
    check("the chosen microphone is listened to in the settings", text(list) == "USB Headset" && text(heard).contains("מקשיב ל-USB Headset"));
    wait(9000);
    println!("    {}", text(heard));
    check("and heard", text(heard).contains("נשמע קול מ-USB Headset"));

    // another language, from the internet
    let (more, says, press) = unsafe { (GetDlgItem(Some(s), 214).unwrap(), GetDlgItem(Some(s), 215).unwrap(), GetDlgItem(Some(s), 216).unwrap()) };
    unsafe {
        SendMessageW(more, CB_SETCURSEL, Some(WPARAM(1)), None);
        SendMessageW(s, WM_COMMAND, Some(WPARAM(214 | (CBN_SELCHANGE as usize) << 16)), Some(LPARAM(more.0 as isize)));
    }
    wait(500);
    let name = text(more);
    println!("    {name}: {} [{}]", text(says), text(press));
    shot("language");
    unsafe { SendMessageW(press, BM_CLICK, None, None) };
    wait(700);
    shot("language-coming");
    let added = || std::fs::read_to_string(k.home.join("settings.txt")).unwrap_or_default().lines().find_map(|l| l.strip_prefix("added=").map(String::from)).unwrap_or_default();
    for _ in 0..180 {
        if !added().is_empty() {
            break;
        }
        wait(500);
    }
    wait(1000);
    shot("language-added");
    // the window was filled anew
    let (row, press) = unsafe { (GetDlgItem(Some(s), 140).unwrap_or_default(), GetDlgItem(Some(s), 216).unwrap()) };
    check("a downloaded language has a row", added() == "or" && text(row) == name && text(press) == "להסיר");
    unsafe { SendMessageW(press, BM_CLICK, None, None) };
    wait(1000);
    let files = std::fs::read_dir(k.home.join("languages")).map_or(0, |d| d.count());
    check("and goes with its file", added().is_empty() && files == 0 && unsafe { GetDlgItem(Some(s), 140) }.is_err());

    // the licenses open in the program for text files, in front
    unsafe {
        let _ = SetForegroundWindow(s);
        SendMessageW(GetDlgItem(Some(s), 209).unwrap(), BM_CLICK, None, None);
    }
    wait(4000);
    shot("licenses");
    let front_one = unsafe { GetForegroundWindow() };
    println!("    {}", text(front_one));
    check("the licenses open", text(front_one).contains("licenses"));
    if front_one != s {
        unsafe { SendMessageW(front_one, WM_CLOSE, None, None) };
    }
    unsafe { SendMessageW(s, WM_CLOSE, None, None) };
    front(edit);
    clear();
    k.tape_of("b", "hebrew_speech_kan-383");
    let (_, t) = k.dictate("jfk", read);
    println!("    {t}");
    check("a dictation is from the chosen one", t.contains("אין חוק") && !t.contains("Americans"));
    std::fs::write(k.home.join("mics.txt"), "a=Microphone Array (Realtek(R) Audio)\n").unwrap();
    clear();
    k.tape("jfk");
    key(CTRL, true);
    key(WIN, true);
    wait(1500);
    shot("microphone-gone");
    k.follow(&read);
    key(WIN, false);
    key(CTRL, false);
    let t = settle(&read);
    println!("    {t}");
    check("when it is not connected, from the system's", t.contains("fellow Americans"));
    clear();
    let (_, t) = k.dictate("hebrew_speech_kan-383", read);
    println!("    {t}");
    check("the dictionary is heard", t.contains("כרישים"));

    // other programs
    let mut notepad = Command::new("notepad.exe").spawn().unwrap();
    wait(4000);
    let field = || unsafe {
        let mut found = HWND::default();
        extern "system" fn each(w: HWND, to: LPARAM) -> windows::core::BOOL {
            let mut c = [0u16; 64];
            let n = unsafe { GetClassNameW(w, &mut c) } as usize;
            let c = String::from_utf16_lossy(&c[..n]);
            if c == "Edit" || c.starts_with("RichEdit") {
                unsafe { *(to.0 as *mut HWND) = w };
            }
            true.into()
        }
        let _ = EnumChildWindows(Some(GetForegroundWindow()), Some(each), LPARAM(&mut found as *mut _ as isize));
        found
    };
    let (_, t) = k.dictate("hebrew_speech_kan-383", || text(field()));
    println!("    Notepad: {t}");
    shot("notepad");
    check("Notepad", t.contains("אין חוק"));
    let _ = notepad.kill();
    let _ = Command::new("taskkill").args(["/f", "/im", "notepad.exe"]).output();
    wait(1000);

    if let Some((during, t)) = browser(&mut k, "<textarea id=x rows=5 cols=60>קודם</textarea>", "textarea") {
        println!("    browser, text box: {} versions; {t}", during.len());
        check("a text box in a browser", t.contains("אין חוק") && during.len() > 2);
    }
    if let Some((_, t)) = browser(&mut k, "<div id=x contenteditable style='width:500px;height:100px;border:1px solid'></div>", "editable") {
        println!("    browser, editable: {t}");
        check("an editable box in a browser", t.contains("אין חוק"));
    }
    copy_nothing();
    if browser(&mut k, "<p>סתם דף</p>", "page").is_some() {
        check("a page with no field gets the text on the clipboard", clipboard().contains("אין חוק"));
    }

    let ps = format!("$p=Get-Process -Id {}; 'memory {{0:N0}} MB, processor time {{1:N1}} s' -f ($p.WorkingSet64/1MB), $p.CPU; Start-Sleep 5; $a=$p.CPU; $p=Get-Process -Id {}; 'at rest {{0:N3}} s in 5 s' -f ($p.CPU-$a)", k.program.id(), k.program.id());
    if let Ok(o) = Command::new("powershell").args(["-NoProfile", "-Command", &ps]).output() {
        println!("{}", String::from_utf8_lossy(&o.stdout));
    }
    check("still running", matches!(k.program.try_wait(), Ok(None)));
    drop(k);

    // the first time, it asks about the internet, and starts with Windows from now on
    let mut k = Kolmus::with("interface=he\nlanguages=he,en\n", &[]);
    wait(3000);
    shot("question");
    let q = unsafe { FindWindowW(w!("#32770"), w!("קולמוס")) }.unwrap_or_default();
    let saved = || std::fs::read_to_string(k.home.join("settings.txt")).unwrap_or_default();
    let before = saved();
    let _ = unsafe { PostMessageW(Some(q), WM_COMMAND, WPARAM(7), LPARAM(0)) }; // No
    wait(1500);
    check("asks once about new versions, and No is kept", !q.is_invalid() && !before.contains("updates=") && saved().contains("updates=no"));
    let line = || Command::new("reg").args(["query", r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run", "/v", "Kolmus"]).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
    println!("    {}", line().trim());
    check("it starts with Windows, by itself", line().contains("kolmus.exe\" --quiet"));
    // opened again, for its settings, and turned off there
    let _ = Command::new(env!("CARGO_BIN_EXE_kolmus")).spawn().unwrap().wait();
    wait(1500);
    unsafe {
        let s = FindWindowW(w!("KolmusSettings"), None).unwrap_or_default();
        let b = GetDlgItem(Some(s), 202).unwrap_or_default();
        println!("    {:?}, marked: {}", text(b), SendMessageW(b, BM_GETCHECK, None, None).0);
        // not BM_CLICK, which does nothing in a window that is not in front
        SendMessageW(b, BM_SETCHECK, Some(WPARAM(0)), None);
        SendMessageW(s, WM_COMMAND, Some(WPARAM(202)), Some(LPARAM(b.0 as isize)));
    }
    wait(500);
    let off = line().trim().is_empty();
    println!("    off: {off}, {}", saved().replace('\n', " "));
    let _ = (k.program.kill(), k.program.wait());
    k.program = Command::new(env!("CARGO_BIN_EXE_kolmus")).arg("--quiet").spawn().unwrap();
    wait(3000);
    println!("    after another start: {:?}, {:?}", line().trim(), k.program.try_wait());
    check("until it is turned off, and then it stays off", off && line().trim().is_empty() && matches!(k.program.try_wait(), Ok(None)));
    drop(k);

    // the interface in English, from left to right, and then in Hebrew again
    let k = Kolmus::with("interface=en\nlanguages=he,en\nupdates=no\n", &["--quiet"]);
    wait(4000);
    let _ = Command::new(env!("CARGO_BIN_EXE_kolmus")).spawn().unwrap().wait();
    wait(1500);
    shot("settings-english");
    let s = unsafe { FindWindowW(w!("KolmusSettings"), None) }.unwrap_or_default();
    let says = |id: i32| unsafe { GetDlgItem(Some(s), id) }.map(text).unwrap_or_default();
    // where the button that tries the microphone is, from the left of the window
    let place = || unsafe {
        let (mut all, mut one) = (RECT::default(), RECT::default());
        let _ = (GetWindowRect(s, &mut all), GetWindowRect(GetDlgItem(Some(s), 211).unwrap_or_default(), &mut one));
        (one.left - all.left) * 2 < all.right - all.left
    };
    println!("    {} | {} | {}", text(s), says(211), says(200));
    check("the settings in English, from the left", text(s) == "Kolmus" && says(211) == "Test" && says(200).contains("Only English") && place());
    unsafe {
        let list = GetDlgItem(Some(s), 213).unwrap_or_default();
        SendMessageW(list, CB_SETCURSEL, Some(WPARAM(1)), None);
        SendMessageW(s, WM_COMMAND, Some(WPARAM(213 | (CBN_SELCHANGE as usize) << 16)), Some(LPARAM(list.0 as isize)));
    }
    wait(1000);
    shot("settings-hebrew");
    println!("    {} | {} | {}", text(s), says(211), says(200));
    check("and in Hebrew once it is chosen, from the right", text(s) == "קולמוס" && says(211) == "בדיקה" && !place());
    check("the choice is saved", std::fs::read_to_string(k.home.join("settings.txt")).unwrap_or_default().contains("interface=he"));
    drop(k);
    assert!(bad.is_empty(), "{bad:#?}");
}
