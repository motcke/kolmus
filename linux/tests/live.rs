//! The whole program on a real desktop: real keys, real windows, and recordings in place of the microphone.
//!   CLIPS=folder cargo test --release --features tape --test live
//! CLIPS is a folder that clips.sh filled. Leaves pictures of the screen in SHOTS, when it is set. tests/desktops.sh runs it
//! on each kind of desktop, without a screen. Keys reach the desktop as from a keyboard (X11, GNOME), and kolmus-keys reads
//! them from a keyboard of the kernel's (uinput), or where there is none, from a file.

#[cfg(not(all(target_os = "linux", feature = "tape")))]
fn main() {}

#[cfg(all(target_os = "linux", feature = "tape"))]
fn main() {
    live::main();
}

#[cfg(all(target_os = "linux", feature = "tape"))]
mod live {
    use gtk4::gio::{BusType, Cancellable, DBusCallFlags, DBusConnection, bus_get_sync};
    use gtk4::glib::{MainContext, Variant, prelude::*};
    use gtk4::prelude::*;
    use gtk4::{ScrolledWindow, TextView, Window, WrapMode, gdk};
    use std::cell::RefCell;
    use std::fs::File;
    use std::io::Write;
    use std::os::fd::AsRawFd;
    use std::path::PathBuf;
    use std::process::{Child, Command, Stdio};
    use std::rc::Rc;
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    use std::time::{Duration, Instant};
    use x11rb::connection::Connection;
    use x11rb::protocol::xinput::{ConnectionExt as _, DeviceId};
    use x11rb::protocol::xproto::ConnectionExt as _;
    use x11rb::protocol::xtest::ConnectionExt as _;
    use x11rb::rust_connection::RustConnection;

    const CTRL: u16 = 29;
    const SUPER: u16 = 125;
    const SPACE: u16 = 57;
    const ESC: u16 = 1;
    const A: u16 = 30;
    const RIGHT: u16 = 106;
    const END: u16 = 107;
    const MICROPHONES: &str = "a=Built-in Microphone\nb=USB Headset\n";

    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Kind {
        X11,
        Gnome,
        Kde,
        /// Sway and the like.
        Other,
    }

    /// Lets windows of this thread live, for so long.
    fn wait(ms: u64) {
        let end = Instant::now() + Duration::from_millis(ms);
        while Instant::now() < end {
            while MainContext::default().iteration(false) {}
            std::thread::sleep(Duration::from_millis(3));
        }
    }

    /// How a desktop gets keys.
    enum Way {
        X11(RustConnection, DeviceId, u8),
        Gnome(DBusConnection, String),
        None,
    }

    struct Hand {
        way: Way,
        /// What kolmus-keys reads.
        keyboard: Option<File>,
    }

    fn call(c: &DBusConnection, name: &str, path: &str, interface: &str, method: &str, with: Variant) -> Option<Variant> {
        c.call_sync(Some(name), path, interface, method, Some(&with), None, DBusCallFlags::NONE, 5000, Cancellable::NONE).map_err(|e| println!("    {method}: {e}")).ok()
    }
    const REMOTE: &str = "org.gnome.Mutter.RemoteDesktop";
    const REMOTE_SESSION: &str = "org.gnome.Mutter.RemoteDesktop.Session";

    /// A keyboard of the kernel's, with a mouse button. None without /dev/uinput.
    fn uinput() -> Option<File> {
        let f = File::options().write(true).open("/dev/uinput").ok()?;
        let set = |ask: u64, n: libc::c_ulong| unsafe { libc::ioctl(f.as_raw_fd(), ask as _, n) } >= 0;
        const EVBIT: u64 = 0x4004_5564;
        const KEYBIT: u64 = 0x4004_5565;
        let ok = set(EVBIT, 1) && (1..=127).chain([0x110]).all(|k| set(KEYBIT, k));
        // struct uinput_user_dev: a name, the numbers of the device, and ranges that it does not have
        let mut d = vec![0u8; 80 + 8 + 4 + 64 * 4 * 4];
        d[..11].copy_from_slice(b"Kolmus test");
        (&f).write_all(&d).ok()?;
        (ok && set(0x5501, 0)).then_some(f)
    }

    impl Hand {
        fn new(kind: Kind) -> Hand {
            let way = match kind {
                Kind::X11 => {
                    let (x, _) = x11rb::connect(None).unwrap();
                    x.xtest_get_version(2, 2).unwrap().reply().unwrap();
                    let all = x.xinput_list_input_devices().unwrap().reply().unwrap();
                    let names: Vec<String> = all.names.iter().map(|n| String::from_utf8_lossy(&n.name).into_owned()).collect();
                    let i = names.iter().position(|n| n.contains("keyboard") && !n.contains("core")).expect("a keyboard");
                    println!("  keys are from {:?}", names[i]);
                    let id = all.devices[i].device_id;
                    x.xinput_open_device(id).unwrap().reply().unwrap();
                    let first = x.query_extension(b"XInputExtension").unwrap().reply().unwrap().first_event;
                    Way::X11(x, id as DeviceId, first)
                }
                Kind::Gnome => {
                    let c = bus_get_sync(BusType::Session, Cancellable::NONE).unwrap();
                    let path = call(&c, REMOTE, "/org/gnome/Mutter/RemoteDesktop", REMOTE, "CreateSession", ().to_variant()).unwrap().child_value(0).str().unwrap().to_string();
                    call(&c, REMOTE, &path, REMOTE_SESSION, "Start", ().to_variant());
                    Way::Gnome(c, path)
                }
                _ => Way::None,
            };
            let keyboard = if kind == Kind::X11 { None } else { uinput().or_else(|| {
                let f = std::env::temp_dir().join("kolmus-keyboard");
                let _ = std::fs::remove_file(&f);
                assert!(Command::new("mkfifo").arg(&f).status().unwrap().success());
                // SAFETY: nothing else runs yet
                unsafe { std::env::set_var("KOLMUS_KEYBOARD", &f) };
                File::options().read(true).write(true).open(f).ok()
            }) };
            println!("  kolmus-keys reads {}", if kind == Kind::X11 { "nothing" } else if std::env::var_os("KOLMUS_KEYBOARD").is_some() { "a file" } else { "a keyboard of the kernel's" });
            Hand { way, keyboard }
        }

        fn kernel(&mut self, key: u16, down: bool) {
            if let Some(f) = &mut self.keyboard {
                let mut b = Vec::new();
                for (kind, code, value) in [(1u16, key, down as i32), (0, 0, 0)] {
                    b.extend([0u8; size_of::<libc::input_event>() - 8]);
                    b.extend(kind.to_ne_bytes());
                    b.extend(code.to_ne_bytes());
                    b.extend(value.to_ne_bytes());
                }
                f.write_all(&b).unwrap();
            }
        }
        fn key(&mut self, key: u16, down: bool) {
            match &self.way {
                Way::X11(x, id, first) => {
                    // an extension's event, from this very device
                    x.xtest_fake_input(first + if down { 1 } else { 2 }, key as u8 + 8, 0, 0, 0, 0, *id as u8).unwrap();
                    x.flush().unwrap();
                }
                Way::Gnome(c, path) => drop(call(c, REMOTE, path, REMOTE_SESSION, "NotifyKeyboardKeycode", (key as u32, down).to_variant())),
                // only letters, by wtype, where it is
                Way::None if key == A && down => drop(Command::new("wtype").arg("a").stderr(Stdio::null()).status()),
                Way::None => {}
            }
            self.kernel(key, down);
            wait(40);
        }
        fn down(&mut self) {
            self.key(CTRL, true);
            self.key(SUPER, true);
        }
        fn up(&mut self) {
            self.key(SUPER, false);
            self.key(CTRL, false);
        }
        fn tap(&mut self, key: u16) {
            self.key(key, true);
            self.key(key, false);
        }
        /// False when this desktop has no way for it.
        fn click(&mut self, x: i16, y: i16) -> bool {
            match &self.way {
                Way::X11(c, ..) => {
                    let root = c.setup().roots[0].root;
                    c.xtest_fake_input(6, 0, 0, root, x, y, 0).unwrap();
                    c.xtest_fake_input(4, 1, 0, root, 0, 0, 0).unwrap();
                    c.xtest_fake_input(5, 1, 0, root, 0, 0, 0).unwrap();
                    c.flush().unwrap();
                }
                Way::Gnome(c, path) => {
                    let to = |x: f64, y: f64| call(c, REMOTE, path, REMOTE_SESSION, "NotifyPointerMotionRelative", (x, y).to_variant());
                    to(5000.0, 5000.0); // in the first corner GNOME shows all the windows
                    to(x as f64 - 1280.0, y as f64 - 800.0);
                    for down in [true, false] {
                        call(c, REMOTE, path, REMOTE_SESSION, "NotifyPointerButton", (0x110i32, down).to_variant());
                    }
                }
                Way::None => return false,
            }
            self.kernel(0x110, true);
            self.kernel(0x110, false);
            wait(150);
            true
        }
    }

    fn shot(kind: Kind, name: &str) {
        let Some(d) = std::env::var_os("SHOTS") else { return };
        let f = PathBuf::from(d).join(format!("{}-{name}.png", format!("{kind:?}").to_lowercase()));
        match kind {
            Kind::X11 => drop(Command::new("import").args(["-window", "root"]).arg(f).status()),
            Kind::Gnome => {
                let c = bus_get_sync(BusType::Session, Cancellable::NONE).unwrap();
                call(&c, "org.gnome.Shell.Screenshot", "/org/gnome/Shell/Screenshot", "org.gnome.Shell.Screenshot", "Screenshot", (false, false, f.to_str().unwrap()).to_variant());
            }
            Kind::Kde => drop(Command::new("spectacle").args(["-b", "-n", "-f", "-o"]).arg(f).stderr(Stdio::null()).status()),
            Kind::Other => drop(Command::new("grim").arg(f).status()),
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
            let _ = self.program.wait();
            if let Ok(e) = std::fs::read_to_string(self.home.join("error.txt")) {
                println!("PANIC in kolmus: {e}");
            }
        }
    }

    impl Kolmus {
        fn with(settings: Option<&str>, args: &[&str]) -> Kolmus {
            let home = std::env::temp_dir().join(format!("kolmus-live-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&home);
            std::fs::create_dir_all(&home).unwrap();
            if let Some(s) = settings {
                std::fs::write(home.join("settings.txt"), s).unwrap();
            }
            std::fs::write(home.join("mics.txt"), MICROPHONES).unwrap();
            let program = std::env::var_os("KOLMUS").unwrap_or(env!("CARGO_BIN_EXE_kolmus").into());
            let program = Command::new(program).args(args).env("KOLMUS_HOME", &home).spawn().unwrap();
            Kolmus { home, program, seconds: 0.0 }
        }
        fn tape(&mut self, clip: &str) {
            let f = PathBuf::from(std::env::var("CLIPS").expect("CLIPS")).join(format!("{clip}.pcm"));
            self.seconds = std::fs::metadata(&f).expect("clip").len() as f64 / 32000.0;
            std::fs::write(self.home.join("tape.txt"), f.to_str().unwrap()).unwrap();
        }
        /// Holds the keys for the length of the clip. What `read` said meanwhile, and in the end.
        fn dictate(&mut self, h: &mut Hand, clip: &str, read: &impl Fn() -> String) -> (Vec<String>, String) {
            self.tape(clip);
            h.down();
            let during = self.follow(read);
            h.up();
            (during, settle(read))
        }
        fn follow(&self, read: &impl Fn() -> String) -> Vec<String> {
            let (start, end) = (Instant::now(), Instant::now() + Duration::from_secs_f64(self.seconds + 0.2));
            let mut seen: Vec<String> = Vec::new();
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
        fn saved(&self) -> String {
            std::fs::read_to_string(self.home.join("settings.txt")).unwrap_or_default()
        }
    }

    /// Where the text comes only at the end, there is more to wait for.
    static WAIT: AtomicU64 = AtomicU64::new(2500);

    /// The text once it has stopped changing.
    fn settle(read: &impl Fn() -> String) -> String {
        let start = Instant::now();
        let (mut t, mut since) = (read(), Instant::now());
        while since.elapsed() < Duration::from_millis(WAIT.load(Relaxed)) && start.elapsed() < Duration::from_secs(20) {
            wait(20);
            let now = read();
            if now != t {
                (t, since) = (now, Instant::now());
            }
        }
        println!("    last change {} ms after the keys went up", (since - start).as_millis());
        t
    }

    fn clipboard() -> String {
        let got = Rc::new(RefCell::new(None));
        let to = got.clone();
        gdk::Display::default().unwrap().clipboard().read_text_async(Cancellable::NONE, move |r| *to.borrow_mut() = Some(r.ok().flatten().map(|s| s.to_string()).unwrap_or_default()));
        for _ in 0..40 {
            if got.borrow().is_some() {
                break;
            }
            wait(50);
        }
        got.take().unwrap_or_default()
    }

    pub fn main() {
        std::thread::spawn(|| {
            std::thread::sleep(Duration::from_secs(420));
            println!("FAILED: stuck");
            std::process::exit(1);
        });
        let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
        let kind = match () {
            _ if std::env::var_os("WAYLAND_DISPLAY").is_none() => Kind::X11,
            _ if desktop.contains("GNOME") => Kind::Gnome,
            _ if desktop.contains("KDE") => Kind::Kde,
            _ => Kind::Other,
        };
        println!("on {kind:?}");
        let mut bad: Vec<String> = Vec::new();
        let mut check = |what: &str, ok: bool| {
            println!("{} {what}", if ok { "ok  " } else { "BAD " });
            if !ok {
                bad.push(what.into());
            }
        };
        let mut h = Hand::new(kind);
        gtk4::init().unwrap();
        let edit = TextView::builder().wrap_mode(WrapMode::WordChar).build();
        let window = Window::builder().title("Kolmus test").default_width(800).default_height(300).child(&ScrolledWindow::builder().child(&edit).build()).build();
        let shown = Rc::new(RefCell::new(String::new()));
        let to = shown.clone();
        edit.connect_preedit_changed(move |_, s| *to.borrow_mut() = s.to_string());
        window.present();
        wait(1500);
        if kind == Kind::Gnome {
            h.tap(ESC); // out of the view of all windows, where GNOME starts
            wait(1000);
        }
        edit.grab_focus();
        let buffer = edit.buffer();
        // with what the input method only shows, where it is shown
        let read = || {
            let (at, end) = (buffer.iter_at_mark(&buffer.get_insert()), buffer.end_iter());
            format!("{}{}{}", buffer.text(&buffer.start_iter(), &at, false), shown.borrow(), buffer.text(&at, &end, false))
        };
        let live = kind != Kind::Kde;
        if !live {
            WAIT.store(6000, Relaxed);
        }
        let clear = |h: &mut Hand| {
            buffer.set_text("");
            h.tap(END); // the cursor may have moved
            wait(200);
        };

        let mut k = Kolmus::with(Some("interface=he\nlanguages=he,en\nupdates=no\n"), &["--quiet"]);
        wait(6000);
        let kan = "בעיקרון אין חוק שאוסר לדוג פה";

        k.tape("hebrew_speech_kan-383");
        h.down();
        wait(k.seconds as u64 * 700);
        shot(kind, "listening");
        let during = k.follow(&read);
        h.up();
        let first = settle(&read);
        println!("    {first}");
        check("the text was there while talking", !live || during.iter().filter(|t| !t.is_empty()).count() > 1);
        check("and is right in the end", first.contains(kan));
        check("nothing is left only shown", shown.borrow().is_empty());

        let (_, both) = k.dictate(&mut h, "saspeech-375", &read);
        println!("    {both}");
        check("a second one goes on after a space", both.starts_with(&format!("{first} ")) && both.contains("קשה לי לתאר") && !both.contains("  "));

        clear(&mut h);
        let (during, t) = k.dictate(&mut h, "mix1", &read);
        println!("    {} versions while talking; {t}", during.len());
        check("two languages", t.starts_with(kan) && t.contains("your country") && t.contains("קשה לי לתאר"));

        // the keyboard still writes as before, and nothing is held
        clear(&mut h);
        h.tap(A);
        wait(300);
        let typed = read();
        check("the keyboard is as it was", typed == "a" || matches!(h.way, Way::None));

        // without holding
        clear(&mut h);
        k.tape("hebrew_speech_kan-383");
        h.down();
        h.tap(SPACE);
        h.up();
        wait(k.seconds as u64 * 700);
        shot(kind, "free");
        k.follow(&read);
        h.tap(A);
        let t = settle(&read);
        println!("    {t}");
        check("free mode, ended with a letter, which is not typed", t.contains(kan) && t == t.trim() && !t.contains('a'));

        // Esc takes it back
        k.tape("saspeech-375");
        h.down();
        wait(3500);
        let there = read();
        h.tap(ESC);
        h.up();
        wait(1500);
        println!("    {there} -> {}", read());
        check("Esc takes back what was written", (!live || there.len() > t.len()) && read() == t);

        // another shortcut with the same keys is left alone
        h.down();
        h.tap(RIGHT);
        h.up();
        wait(1000);
        check("another shortcut writes nothing", read() == t);

        // a click in the middle: nothing is deleted, and the text is on the clipboard
        buffer.set_text("שורה ראשונה, שלא יימחק ממנה דבר. ");
        h.tap(END);
        wait(300);
        k.tape("saspeech-375");
        h.down();
        wait(3000);
        let b = window.surface().map(|s| (s.width(), s.height())).unwrap_or_default();
        println!("    the window is {b:?}");
        if live && h.click(640, 300) {
            k.follow(&read);
            h.up();
            let t = settle(&read);
            shot(kind, "moved");
            let c = clipboard();
            println!("    {t} | clipboard: {c}");
            check("a click in the middle deletes nothing", t.starts_with("שורה ראשונה, שלא יימחק ממנה דבר. קשה"));
            check("and the whole text is on the clipboard", c.contains("הרנדומליים"));
        } else {
            h.up();
            wait(3000);
        }

        clear(&mut h);
        let (_, t) = k.dictate(&mut h, "silence", &read);
        shot(kind, "silence");
        check("silence writes nothing", t.is_empty());

        // a terminal
        let out = std::env::temp_dir().join("kolmus-terminal.txt");
        let _ = std::fs::remove_file(&out);
        let cat = format!("stty -icanon; cat > {}", out.display());
        for (name, args) in match kind {
            Kind::X11 => vec![("xterm", vec!["-u8", "-e", "sh", "-c", &cat])],
            Kind::Other => vec![("foot", vec!["sh", "-c", &cat])],
            Kind::Kde => vec![("konsole", vec!["-e", "sh", "-c", &cat])],
            Kind::Gnome => vec![("kgx", vec!["--", "sh", "-c", &cat])],
        } {
            let Ok(mut c) = Command::new(name).args(args).stderr(Stdio::null()).spawn() else { continue };
            wait(3500);
            k.tape("hebrew_speech_kan-383");
            h.down();
            k.follow(&|| String::new());
            h.up();
            wait(3000);
            shot(kind, name);
            // what was deleted comes as it is
            let t = std::fs::read_to_string(&out).unwrap_or_default().chars().fold(String::new(), |mut t, c| {
                if c == '\u{7f}' { drop(t.pop()) } else { t.push(c) }
                t
            });
            println!("    {name}: {t}");
            check(name, t.contains(kan));
            let _ = c.kill();
            let _ = c.wait();
            wait(700);
        }

        // a window with no field
        let bare = Window::builder().title("Bare").child(&gtk4::Button::with_label("שום שדה")).default_width(400).default_height(200).build();
        bare.present();
        wait(1500);
        k.tape("hebrew_speech_kan-383");
        h.down();
        k.follow(&|| String::new());
        h.up();
        wait(3000);
        shot(kind, "bare");
        if matches!(kind, Kind::X11 | Kind::Gnome) {
            let c = clipboard();
            println!("    clipboard: {c}");
            check("a window with no field gets the text on the clipboard", c.contains("אין חוק"));
        }
        bare.close();
        wait(500);

        let status = std::fs::read_to_string(format!("/proc/{}/status", k.program.id())).unwrap_or_default();
        println!("memory: {}", status.lines().find(|l| l.starts_with("VmRSS")).unwrap_or(""));
        check("still running", matches!(k.program.try_wait(), Ok(None)));
        drop(k);

        // the first time: the settings, and a question about the internet
        let mut k = Kolmus::with(None, &[]);
        wait(4000);
        let login = k.home.join("autostart/il.kolmus.desktop");
        let line = || std::fs::read_to_string(&login).unwrap_or_default().lines().find_map(|l| l.strip_prefix("Exec=").map(String::from));
        println!("    at login: {:?}", line());
        check("it opens at login, by itself", line().is_some_and(|l| l.ends_with("--quiet")));
        shot(kind, "first");
        check("no settings are decided before the answer", !k.saved().contains("updates="));
        if !matches!(h.way, Way::None) {
            h.tap(SPACE); // on the default answer, no
            wait(1500);
            shot(kind, "settings");
            check("asks once about new versions, and No is kept", k.saved().contains("updates=no"));
        }
        check("still running", matches!(k.program.try_wait(), Ok(None)));
        // the next login, as the desktop does it
        let again = |k: &mut Kolmus, line: &str| {
            let _ = (k.program.kill(), k.program.wait());
            k.program = Command::new("sh").args(["-c", &format!("exec {line}")]).env("KOLMUS_HOME", &k.home).spawn().unwrap();
            wait(3000);
            matches!(k.program.try_wait(), Ok(None))
        };
        let l = line().unwrap_or_default();
        check("and the line for it works", again(&mut k, &l));
        let _ = std::fs::write(&login, std::fs::read_to_string(&login).unwrap_or_default() + "Hidden=true\n");
        check("turned off by the desktop, it stays off", again(&mut k, &l) && std::fs::read_to_string(&login).is_ok_and(|s| s.contains("Hidden=true")));
        let _ = std::fs::remove_file(&login);
        check("and in the settings too", again(&mut k, &l) && !login.exists());
        drop(k);
        let mut k = Kolmus::with(Some("interface=he\nlanguages=he,en\nupdates=no\n"), &[]);
        wait(2500);
        let again = Command::new(env!("CARGO_BIN_EXE_kolmus")).env("KOLMUS_HOME", &k.home).status();
        wait(2000);
        shot(kind, "settings-hebrew");
        check("opened again, it only shows its settings", again.is_ok_and(|s| s.success()) && matches!(k.program.try_wait(), Ok(None)));
        drop(k);
        if !bad.is_empty() {
            println!("FAILED: {bad:#?}");
            std::process::exit(1);
        }
        println!("test result: ok");
    }
}
