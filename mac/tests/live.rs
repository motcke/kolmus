//! The whole program on a real Mac: real keys, real windows, and recordings in place of the microphone.
//!   CLIPS=folder cargo test --release --features tape --test live
//! CLIPS is a folder that clips.sh filled. Leaves pictures of the screen in SHOTS, when it is set. What runs it (such as
//! Terminal) has to be allowed under Accessibility. It takes over the keyboard for a few minutes.

#[cfg(not(all(target_os = "macos", feature = "tape")))]
fn main() {}

#[cfg(all(target_os = "macos", feature = "tape"))]
fn main() {
    live::main();
}

#[cfg(all(target_os = "macos", feature = "tape"))]
#[path = "../src/field.rs"]
mod field;

#[cfg(all(target_os = "macos", feature = "tape"))]
mod live {
    use objc2::rc::Retained;
    use objc2::{MainThreadMarker, MainThreadOnly};
    use objc2_app_kit::*;
    use objc2_application_services::{AXIsProcessTrusted, AXUIElement, AXValue, AXValueType};
    use objc2_core_foundation::{CFArray, CFRetained, CFString, CGPoint, CGRect, CGSize};
    use objc2_core_graphics::*;
    use objc2_foundation::*;
    use std::path::PathBuf;
    use std::process::{Child, Command, Stdio};
    use std::ptr::NonNull;
    use std::time::{Duration, Instant};

    const CTRL: (u16, CGEventFlags) = (59, CGEventFlags::MaskControl);
    const COMMAND: (u16, CGEventFlags) = (55, CGEventFlags::MaskCommand);
    const SPACE: u16 = 49;
    const ESC: u16 = 53;
    const END: u16 = 119;
    const MICROPHONES: &str = "a=MacBook Pro Microphone\nb=USB Headset\n";

    fn app() -> Retained<NSApplication> {
        NSApplication::sharedApplication(MainThreadMarker::new().unwrap())
    }

    /// Lets windows of this thread live, for so long.
    fn wait(ms: u64) {
        let end = Instant::now() + Duration::from_millis(ms);
        while Instant::now() < end {
            let until = NSDate::dateWithTimeIntervalSinceNow(0.01);
            if let Some(e) = app().nextEventMatchingMask_untilDate_inMode_dequeue(NSEventMask::Any, Some(&until), unsafe { NSDefaultRunLoopMode }, true) {
                app().sendEvent(&e);
            }
        }
    }

    /// Everything held, as the keyboard would say it.
    fn hold(keys: &[(u16, CGEventFlags)], changed: u16) {
        let e = CGEvent::new_keyboard_event(None, changed, true).unwrap();
        CGEvent::set_type(Some(&e), CGEventType::FlagsChanged);
        CGEvent::set_flags(Some(&e), keys.iter().fold(CGEventFlags(0), |f, k| f | k.1));
        CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&e));
        wait(40);
    }
    fn down() {
        hold(&[CTRL], CTRL.0);
        hold(&[CTRL, COMMAND], COMMAND.0);
    }
    fn up() {
        hold(&[CTRL], COMMAND.0);
        hold(&[], CTRL.0);
    }
    fn tap(key: u16, flags: CGEventFlags) {
        for down in [true, false] {
            let e = CGEvent::new_keyboard_event(None, key, down).unwrap();
            CGEvent::set_flags(Some(&e), flags);
            CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&e));
            wait(30);
        }
    }
    fn click(x: f64, y: f64) {
        for t in [CGEventType::LeftMouseDown, CGEventType::LeftMouseUp] {
            let e = CGEvent::new_mouse_event(None, t, CGPoint::new(x, y), CGMouseButton::Left).unwrap();
            CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&e));
        }
        wait(120); // not in between: a text view waits for the button to come up, on this very thread
    }

    fn clipboard() -> String {
        NSPasteboard::generalPasteboard().stringForType(unsafe { NSPasteboardTypeString }).map(|s| s.to_string()).unwrap_or_default()
    }

    fn shot(name: &str) {
        if let Some(d) = std::env::var_os("SHOTS") {
            let _ = Command::new("screencapture").arg("-x").arg(PathBuf::from(d).join(format!("{name}.png"))).status();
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
            let home = std::env::temp_dir().join("kolmus-live");
            let _ = std::fs::remove_dir_all(&home);
            std::fs::create_dir_all(&home).unwrap();
            if let Some(s) = settings {
                std::fs::write(home.join("settings.txt"), s).unwrap();
            }
            std::fs::write(home.join("mics.txt"), MICROPHONES).unwrap();
            let program = Command::new(env!("CARGO_BIN_EXE_kolmus")).args(args).env("KOLMUS_HOME", &home).spawn().unwrap();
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
        fn dictate(&mut self, clip: &str, read: &impl Fn() -> String) -> (Vec<String>, String) {
            self.tape(clip);
            down();
            let during = self.follow(read);
            up();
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

    /// The text of the field that has the keyboard, in whatever program.
    fn focused() -> String {
        let system = unsafe { AXUIElement::new_system_wide() };
        let field = super::field::get(&system, "AXFocusedUIElement").and_then(|e| e.downcast::<AXUIElement>().ok());
        field.and_then(|e| super::field::get(&e, "AXValue")).and_then(|v| v.downcast::<CFString>().ok()).map(|v| v.to_string()).unwrap_or_default()
    }

    /// All that is in the first window of a program: roles, names and texts.
    fn inside(process: i32) -> Vec<(CFRetained<AXUIElement>, String, String)> {
        let app = unsafe { AXUIElement::new_application(process) };
        unsafe { app.set_messaging_timeout(1.0) };
        let all = |e: &AXUIElement, what: &str| -> Vec<CFRetained<AXUIElement>> {
            let a = super::field::get(e, what).and_then(|a| a.downcast::<CFArray>().ok());
            // SAFETY: windows and children are arrays of elements
            a.map(|a| unsafe { a.cast_unchecked::<AXUIElement>() }.iter().collect()).unwrap_or_default()
        };
        let text = |e: &AXUIElement, what: &str| super::field::get(e, what).and_then(|t| t.downcast::<CFString>().ok()).map(|t| t.to_string()).unwrap_or_default();
        all(&app, "AXWindows").iter().take(1).flat_map(|w| all(w, "AXChildren")).map(|e| (e.clone(), text(&e, "AXRole"), text(&e, "AXTitle") + &text(&e, "AXValue"))).collect()
    }
    fn press(process: i32, role: &str, name: &str) -> bool {
        let e = inside(process).into_iter().find(|e| e.1 == role && e.2.contains(name));
        println!("    pressing {name}: {}", e.is_some());
        e.map(|e| unsafe { e.0.perform_action(&CFString::from_str("AXPress")) }).is_some()
    }
    /// The handles of the languages, from the top: the middle of each.
    fn handles(process: i32) -> Vec<(CFRetained<AXUIElement>, CGPoint)> {
        let mut all: Vec<_> = inside(process).into_iter().filter(|e| e.1 == "AXIncrementor").map(|e| {
            let value = |what: &str| super::field::get(&e.0, what).and_then(|v| v.downcast::<AXValue>().ok());
            let (mut p, mut s) = (CGPoint::new(0.0, 0.0), CGSize::new(0.0, 0.0));
            unsafe {
                value("AXPosition").map(|v| v.value(AXValueType::CGPoint, NonNull::from(&mut p).cast()));
                value("AXSize").map(|v| v.value(AXValueType::CGSize, NonNull::from(&mut s).cast()));
            }
            (e.0, CGPoint::new(p.x + s.width / 2.0, p.y + s.height / 2.0))
        }).collect();
        all.sort_by(|a, b| a.1.y.total_cmp(&b.1.y));
        all
    }
    fn mouse(what: CGEventType, at: CGPoint) {
        let e = CGEvent::new_mouse_event(None, what, at, CGMouseButton::Left).unwrap();
        CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&e));
        wait(25);
    }
    /// Takes a language by its handle, and goes so many rows up or down. Gives where the mouse is; its button stays down.
    fn take(process: i32, row: usize, by: f64) -> CGPoint {
        let all = handles(process);
        if all.len() < 2 {
            println!("    no handles: {:?}", inside(process).iter().map(|e| &e.1).collect::<Vec<_>>());
            return CGPoint::new(0.0, 0.0);
        }
        let (from, high) = (all[row].1, all[1].1.y - all[0].1.y);
        let at = |part: f64| CGPoint::new(from.x, from.y + high * by * part);
        mouse(CGEventType::MouseMoved, from);
        mouse(CGEventType::LeftMouseDown, from);
        for i in 1..=12 {
            mouse(CGEventType::LeftMouseDragged, at(i as f64 / 12.0));
        }
        wait(500);
        at(1.0)
    }
    fn says(process: i32, what: &str) -> bool {
        let all = inside(process);
        let yes = all.iter().any(|e| e.2.contains(what));
        if !yes {
            println!("    not there: {what}, in {:?}", all.iter().map(|e| &e.2).collect::<Vec<_>>());
        }
        yes
    }

    /// Starts a program, and waits until it is in front and has a field for text, or not, as it should.
    fn open(name: &str, program: &str, args: &[&str], field: bool) {
        println!("  {name}");
        let _ = Command::new(program).args(args).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
        for _ in 0..40 {
            wait(1000);
            let front = NSWorkspace::sharedWorkspace().frontmostApplication().and_then(|a| a.localizedName()).map(|n| n.to_string());
            let look = super::field::look().recv_timeout(Duration::from_secs(3));
            println!("    in front: {front:?}, {look:?}");
            if front.as_deref() == Some(name) && look.is_ok_and(|f| if field { f.before == Some(None) } else { !f.takes_text }) {
                break;
            }
        }
        wait(1000);
    }

    pub fn main() {
        let mtm = MainThreadMarker::new().unwrap();
        std::thread::spawn(|| {
            std::thread::sleep(Duration::from_secs(540));
            shot("stuck");
            println!("FAILED: stuck");
            std::process::exit(1);
        });
        println!("allowed under Accessibility: {}", unsafe { AXIsProcessTrusted() });
        let mut bad: Vec<String> = Vec::new();
        let mut check = |what: &str, ok: bool| {
            println!("{} {what}", if ok { "ok  " } else { "BAD " });
            if !ok {
                bad.push(what.into());
            }
        };
        app().setActivationPolicy(NSApplicationActivationPolicy::Regular);
        app().finishLaunching();
        let frame = CGRect::new(CGPoint::new(60.0, 300.0), CGSize::new(800.0, 300.0));
        let style = NSWindowStyleMask::Titled | NSWindowStyleMask::Closable;
        let window = unsafe { NSWindow::initWithContentRect_styleMask_backing_defer(NSWindow::alloc(mtm), frame, style, NSBackingStoreType::Buffered, false) };
        let scroll = NSTextView::scrollableTextView(mtm);
        scroll.setFrame(CGRect::new(CGPoint::new(0.0, 60.0), CGSize::new(800.0, 240.0)));
        let edit = scroll.documentView().unwrap().downcast::<NSTextView>().unwrap();
        edit.setFont(Some(&NSFont::systemFontOfSize(16.0)));
        let content = window.contentView().unwrap();
        content.addSubview(&scroll);
        let front = || {
            app().activate();
            #[allow(deprecated)]
            app().activateIgnoringOtherApps(true);
            window.makeKeyAndOrderFront(None);
            window.makeFirstResponder(Some(&edit));
            wait(700);
        };
        let read = || edit.string().to_string();
        let clear = || {
            edit.setString(&NSString::from_str(""));
            tap(END, CGEventFlags(0)); // the cursor may have moved
        };

        let mut k = Kolmus::with(Some("interface=he\nlanguages=he,en\nupdates=no\n"), &["--quiet"]);
        wait(6000);
        front();
        println!("    {:?}", super::field::look().recv_timeout(Duration::from_secs(3)));
        let kan = "בעיקרון אין חוק שאוסר לדוג פה";

        k.tape("hebrew_speech_kan-383");
        down();
        wait(k.seconds as u64 * 700);
        shot("listening");
        let during = k.follow(&read);
        up();
        let first = settle(&read);
        println!("    {first}");
        check("the text was there while talking", during.iter().filter(|t| !t.is_empty()).count() > 1);
        check("and is right in the end", first.contains(kan));

        let (_, both) = k.dictate("saspeech-375", &read);
        println!("    {both}");
        check("a second one goes on after a space", both.starts_with(&format!("{first} ")) && both.contains("קשה לי לתאר") && !both.contains("  "));

        clear();
        let (during, t) = k.dictate("mix1", &read);
        println!("    {} versions while talking; {t}", during.len());
        check("two languages", t.contains(kan) && t.contains("your country") && t.contains("קשה לי לתאר"));

        // without holding
        clear();
        k.tape("hebrew_speech_kan-383");
        down();
        tap(SPACE, CTRL.1 | COMMAND.1);
        up();
        wait(k.seconds as u64 * 700);
        shot("free");
        k.follow(&read);
        tap(SPACE, CGEventFlags(0));
        let t = settle(&read);
        println!("    {t}");
        check("free mode, ended with Space, which is not typed", t.contains(kan) && t == t.trim());

        // Esc takes it back
        k.tape("saspeech-375");
        down();
        wait(3500);
        let there = read();
        tap(ESC, CTRL.1 | COMMAND.1);
        up();
        wait(1500);
        println!("    {there} -> {}", read());
        check("Esc takes back what was written", there.len() > t.len() && read() == t);

        // a click in the middle: nothing is deleted, and the text is on the clipboard
        edit.setString(&NSString::from_str("שורה ראשונה, שלא יימחק ממנה דבר. "));
        tap(END, CGEventFlags(0));
        k.tape("saspeech-375");
        down();
        wait(3000);
        let screen = NSScreen::mainScreen(mtm).unwrap().frame().size.height;
        click(400.0, screen - 420.0);
        k.follow(&read);
        up();
        let t = settle(&read);
        shot("moved");
        println!("    {t} | clipboard: {}", clipboard());
        check("a click in the middle deletes nothing", t.starts_with("שורה ראשונה, שלא יימחק ממנה דבר. ק"));
        check("and the whole text is on the clipboard", clipboard().contains("הרנדומליים"));

        // new lines and the dictionary come from the shared code; here only that a new line is one
        front();
        clear();
        let (_, t) = k.dictate("silence", &read);
        shot("silence");
        check("silence writes nothing", t.is_empty());

        // other programs
        let page = |name: &str, body: &str| {
            let f = std::env::temp_dir().join(name);
            std::fs::write(&f, format!("<!doctype html><meta charset=utf-8><title>{name}</title>{body}")).unwrap();
            f.to_str().unwrap().to_string()
        };
        let note = std::env::temp_dir().join("kolmus-note.txt");
        std::fs::write(&note, "").unwrap();
        let field = page("field.html", "<textarea id=a rows=9 cols=60></textarea><script>onfocus=onload=()=>a.focus()</script>");
        let bare = page("bare.html", "<p>שום שדה");
        const CHROME: &str = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
        let own = format!("--user-data-dir={}", std::env::temp_dir().join("kolmus-chrome").display());
        for (name, program, args) in [
            ("TextEdit", "open", vec!["-a", "TextEdit", note.to_str().unwrap()]),
            ("Safari", "open", vec!["-a", "Safari", &field]),
            ("Google Chrome", CHROME, vec!["--no-first-run", "--no-default-browser-check", &own, &field]),
        ] {
            open(name, program, &args, true);
            k.tape("hebrew_speech_kan-383");
            down();
            k.follow(&focused);
            shot(name);
            up();
            let t = settle(&focused);
            println!("    {t}");
            check(name, t.contains(kan));
        }
        open("Google Chrome", CHROME, &["--no-first-run", "--no-default-browser-check", &own, &bare], false);
        NSPasteboard::generalPasteboard().clearContents();
        k.dictate("hebrew_speech_kan-383", &clipboard);
        shot("bare");
        check("a page with no field gets the text on the clipboard", clipboard().contains("אין חוק"));
        for name in ["TextEdit", "Safari", "Google Chrome"] {
            let _ = Command::new("pkill").args(["-x", name]).status();
        }

        let ps = |what: &str| Command::new("ps").args(["-o", what, "-p", &k.program.id().to_string()]).output().map(|o| String::from_utf8_lossy(&o.stdout).split_whitespace().last().unwrap_or("").to_string()).unwrap_or_default();
        println!("memory {} KB, processor time {}", ps("rss="), ps("time="));
        check("still running", matches!(k.program.try_wait(), Ok(None)));
        drop(k);

        // the first time: the settings, and a question about the internet. In English, as the system is said to be
        let mut k = Kolmus::with(None, &["-AppleLanguages", "(en)"]);
        wait(4000);
        shot("first");
        tap(36, CGEventFlags(0)); // Return: the default answer, no
        wait(1500);
        shot("settings");
        let saved = std::fs::read_to_string(k.home.join("settings.txt")).unwrap_or_default();
        println!("{saved}");
        check("asks once about new versions, and No is kept", saved.contains("updates=no"));

        // the interface in English, and then in Hebrew
        let app = k.program.id() as i32;
        check("the settings are in English", says(app, "Interface language") && says(app, "Only English") && !says(app, "שפת הממשק"));
        press(app, "AXPopUpButton", "System");
        wait(700);
        tap(125, CGEventFlags(0)); // down
        tap(36, CGEventFlags(0));
        wait(1500);
        shot("settings-hebrew");
        check("and in Hebrew once it is chosen", says(app, "שפת הממשק") && !says(app, "Interface language"));
        let saved = std::fs::read_to_string(k.home.join("settings.txt")).unwrap_or_default();
        check("the choice of language is saved", saved.contains("interface=he"));

        // the order of the languages
        let order = || std::fs::read_to_string(k.home.join("settings.txt")).unwrap_or_default().lines().find_map(|l| l.strip_prefix("order=").map(String::from)).unwrap_or_default();
        let at = take(app, 2, -0.8);
        shot("settings-drag");
        check("nothing is saved before the button is up", order() == "he,en,ru,uk");
        mouse(CGEventType::LeftMouseUp, at);
        wait(900);
        shot("settings-dragged");
        println!("    {}", order());
        check("a language is dragged to another place", order() == "he,ru,en,uk");
        tap(125, CGEventFlags(0)); // down
        wait(500);
        let lower = order();
        tap(126, CGEventFlags(0)); // up
        wait(500);
        println!("    {lower} | {}", order());
        check("and moved by the keyboard", lower == "he,en,ru,uk" && order() == "he,ru,en,uk");
        let at = take(app, 0, 9.0);
        shot("settings-drag-last");
        tap(ESC, CGEventFlags(0));
        wait(300);
        mouse(CGEventType::LeftMouseUp, at);
        wait(600);
        check("Esc puts it back", order() == "he,ru,en,uk");
        let at = take(app, 0, 9.0);
        mouse(CGEventType::LeftMouseUp, at);
        wait(900);
        let last = order();
        let at = take(app, 3, -9.0);
        mouse(CGEventType::LeftMouseUp, at);
        wait(900);
        println!("    {last} | {}", order());
        check("from end to end", last == "ru,en,uk,he" && order() == "he,ru,en,uk");
        let second = handles(app).get(1).map(|h| unsafe { h.0.perform_action(&CFString::from_str("AXDecrement")) });
        wait(500);
        println!("    {second:?} {}", order());
        check("and by VoiceOver", order() == "he,en,ru,uk");

        // choosing a microphone
        k.tape("silence");
        k.tape_of("b", "jfk");
        press(app, "AXPopUpButton", "לפי המערכת");
        wait(700);
        shot("microphones");
        tap(125, CGEventFlags(0)); // down, twice
        tap(125, CGEventFlags(0));
        tap(36, CGEventFlags(0));
        wait(3000);
        shot("microphone-check");
        check("the chosen one is listened to in the settings", says(app, "מקשיב ל-USB Headset"));
        wait(9500);
        check("and heard", says(app, "נשמע קול מ-USB Headset"));
        let saved = std::fs::read_to_string(k.home.join("settings.txt")).unwrap_or_default();
        check("the choice is saved", saved.contains("microphone=b\nmicrophone_name=USB Headset"));
        press(app, "AXButton", "בדיקה");

        // another language, from the internet
        press(app, "AXPopUpButton", "עוד שפות");
        wait(700);
        shot("languages");
        tap(125, CGEventFlags(0));
        tap(36, CGEventFlags(0));
        wait(700);
        shot("language");
        press(app, "AXButton", "להוריד");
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
        check("a downloaded language is in the list", added() == "or" && says(app, "ברשימה שלמעלה"));
        press(app, "AXButton", "להסיר");
        wait(1000);
        let files = std::fs::read_dir(k.home.join("languages")).map_or(0, |d| d.count());
        check("and goes with its file", added().is_empty() && files == 0);
        front();
        clear();
        k.tape("jfk"); // for its length
        k.tape_of("b", "jfk");
        std::fs::write(k.home.join("tape.txt"), "").unwrap();
        down();
        k.follow(&read);
        up();
        let t = settle(&read);
        println!("    {t}");
        check("a dictation is from the chosen one", t.contains("fellow Americans"));
        std::fs::write(k.home.join("mics.txt"), "a=MacBook Pro Microphone\n").unwrap();
        clear();
        k.tape("hebrew_speech_kan-383");
        down();
        wait(1500);
        shot("microphone-gone");
        k.follow(&read);
        up();
        let t = settle(&read);
        println!("    {t}");
        check("when it is not connected, from the system's", t.contains(kan));
        check("and the settings tell", says(app, "USB Headset (לא מחובר)"));
        check("still running", matches!(k.program.try_wait(), Ok(None)));
        drop(k);
        if !bad.is_empty() {
            println!("FAILED: {bad:#?}");
            std::process::exit(1);
        }
        println!("test result: ok");
    }
}
