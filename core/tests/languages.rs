//! Adding a language: the download against a server here, with all that can go wrong, and the whole way through the
//! settings. With `CLIPS` also the real files from the internet, in the real engine.

use kolmus_core::curl::fetch;
use kolmus_core::download::{Download, Shelf};
use kolmus_core::pack::{self, Pack};
use kolmus_core::prefs::Prefs;
use kolmus_core::speech::Speech;
use sha2::{Digest, Sha256};
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Server {
    Good,
    /// Stops after so many bytes of the answer.
    Cut(usize),
    /// Does not go on from the middle.
    Whole,
    /// A page instead of the file.
    Page,
    Missing,
    /// The right length, and another file.
    Wrong,
    Slow,
    /// Leads to another address, as GitHub does.
    Moved,
}

/// Serves the file, each time as `how` says. Returns its address, and what was asked of it: from which byte.
fn serve(file: Vec<u8>, how: Arc<Mutex<Server>>) -> (String, Arc<Mutex<Vec<usize>>>) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let (at, asked) = (format!("http://{}/", l.local_addr().unwrap()), Arc::new(Mutex::new(Vec::new())));
    let log = asked.clone();
    std::thread::spawn(move || {
        for s in l.incoming() {
            let mut s = s.unwrap();
            let mut from = 0;
            let mut there = false;
            for line in BufReader::new(s.try_clone().unwrap()).lines().map_while(Result::ok).take_while(|l| !l.is_empty()) {
                there |= line.contains("/there/");
                if let Some(r) = line.to_lowercase().strip_prefix("range: bytes=") {
                    from = r.trim_end_matches('-').parse().unwrap();
                }
            }
            log.lock().unwrap().push(from);
            let how = *how.lock().unwrap();
            let (head, body) = match how {
                Server::Moved if !there => (format!("302 Found\r\nLocation: /there/test.tzf.gz"), b"over there".to_vec()),
                Server::Missing => ("404 Not Found".to_string(), b"no".to_vec()),
                Server::Page => ("200 OK".into(), b"<html>blocked".to_vec()),
                Server::Wrong => ("200 OK".into(), vec![7; file.len()]),
                Server::Whole => ("200 OK".into(), file.clone()),
                _ if from > 0 => (format!("206 Partial Content\r\nContent-Range: bytes {from}-{}/{}", file.len() - 1, file.len()), file[from..].to_vec()),
                _ => ("200 OK".into(), file.clone()),
            };
            let _ = write!(s, "HTTP/1.1 {head}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
            match how {
                Server::Cut(n) => drop(s.write_all(&body[..n.min(body.len())])),
                Server::Slow => {
                    for b in body.chunks(1000) {
                        if s.write_all(b).is_err() {
                            break;
                        }
                        std::thread::sleep(Duration::from_millis(50));
                    }
                }
                _ => drop(s.write_all(&body)),
            }
        }
    });
    (at, asked)
}

fn end(d: &Download) -> Result<bool, &'static str> {
    for _ in 0..1200 {
        if let Some(e) = d.end() {
            return e;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    panic!("it does not end");
}

fn downloads() {
    let file: Vec<u8> = (0..300_000u32).map(|i| (i * i >> 7) as u8).collect();
    let sha = Sha256::digest(&file).iter().map(|x| format!("{x:02x}")).collect::<String>();
    let pack: &'static Pack = Box::leak(Box::new(Pack { file: "test", size: file.len() as u64, sha256: sha.leak(), languages: &[("xx", "language.xx")] }));
    let how = Arc::new(Mutex::new(Server::Good));
    let (from, asked) = serve(file.clone(), how.clone());
    let get = |h| {
        *how.lock().unwrap() = h;
        asked.lock().unwrap().clear();
        let e = end(&Download::start(pack, "xx", std::slice::from_ref(&from), fetch));
        println!("{h:?}: {e:?}, asked from {:?}, {} came, ready: {}", asked.lock().unwrap(), pack.came(), pack.ready());
        e
    };
    let forget = || drop(std::fs::remove_file(pack.path()));
    let problem = |h, why: &str| assert!(get(h) == Err(why) && !pack.ready(), "{why}");

    assert_eq!(get(Server::Good), Ok(true));
    assert!(std::fs::read(pack.path()).unwrap() == file && pack.came() == 0);
    assert!(get(Server::Good) == Ok(true) && asked.lock().unwrap().is_empty(), "it is here, so nothing is asked");
    forget();
    // it breaks, and goes on
    problem(Server::Cut(100_000), "more.cut");
    let came = pack.came() as usize;
    assert!((1..=100_000).contains(&came));
    problem(Server::Missing, "more.unavailable");
    assert_eq!(pack.came() as usize, came, "what came is kept");
    assert!(get(Server::Good) == Ok(true) && *asked.lock().unwrap() == [came] && std::fs::read(pack.path()).unwrap() == file);
    forget();
    problem(Server::Cut(100_000), "more.cut");
    assert!(get(Server::Whole) == Ok(true) && *asked.lock().unwrap() == [came] && std::fs::read(pack.path()).unwrap() == file);
    forget();
    problem(Server::Page, "more.wrong");
    problem(Server::Wrong, "more.damaged");
    assert_eq!(pack.came(), 0);
    // the first place does not have it, or breaks: the second one goes on
    *how.lock().unwrap() = Server::Cut(100_000);
    let (other, second) = serve(file.clone(), Arc::new(Mutex::new(Server::Good)));
    assert_eq!(end(&Download::start(pack, "xx", &[from.clone(), other.clone()], fetch)), Ok(true));
    assert!(*second.lock().unwrap() == [100_000] && std::fs::read(pack.path()).unwrap() == file);
    forget();
    *how.lock().unwrap() = Server::Page;
    assert!(end(&Download::start(pack, "xx", &[from.clone(), other], fetch)) == Ok(true) && std::fs::read(pack.path()).unwrap() == file);
    forget();
    *how.lock().unwrap() = Server::Moved;
    assert!(end(&Download::start(pack, "xx", std::slice::from_ref(&from), fetch)) == Ok(true) && std::fs::read(pack.path()).unwrap() == file);
    forget();
    // a part that is longer than the file
    std::fs::write(pack.part(), vec![1; file.len() + 5]).unwrap();
    assert!(get(Server::Good) == Ok(true) && std::fs::read(pack.path()).unwrap() == file);
    forget();
    *how.lock().unwrap() = Server::Slow;
    let d = Download::start(pack, "xx", std::slice::from_ref(&from), fetch);
    for _ in 0..50 {
        if pack.came() > 0 {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    println!("slow: {:?}, {} came", d.end(), pack.came());
    assert!(d.end().is_none() && pack.came() > 0);
    d.cancel();
    assert!(end(&d) == Ok(false) && pack.came() == 0 && !pack.ready());
    assert!(end(&Download::start(pack, "xx", &["http://127.0.0.1:9/".into()], fetch)) == Err("more.offline"));
}

fn load() -> Prefs {
    Prefs::load(&["a"])
}

fn pick(s: &mut Shelf, p: &Prefs, name: &str) {
    let at = s.view(p).names.iter().position(|n| n.trim_end_matches(" ✓") == name).unwrap();
    s.choose(at);
    assert_eq!(s.view(p).at, at);
}

/// The settings, with files that are only the right length.
fn shelf() {
    let (mut s, mut p) = (Shelf::new(fetch), load());
    let fake = |code| {
        std::fs::create_dir_all(pack::folder()).unwrap();
        let f = std::fs::File::create(pack::of(code).unwrap().path()).unwrap();
        f.set_len(pack::of(code).unwrap().size).unwrap();
    };
    let v = s.view(&p);
    assert!(v.names.len() == 75 && v.at == 0 && v.button.is_none() && v.says.contains("כ-70 שפות"), "{} {}", v.names.len(), v.says);
    pick(&mut s, &p, "ספרדית");
    let v = s.view(&p);
    assert_eq!((v.says.as_str(), v.button), ("32 מ״ב, מ-GitHub. הקובץ משותף לאיטלקית, פורטוגלית.", Some("להוריד")));
    fake("es");
    assert_eq!(s.view(&p).button, Some("להוסיף"));
    assert!(s.press(&mut p) && p.added == ["es"] && p.on == ["he", "en", "es"] && p.choice() == "he,en,es");
    assert!(s.view(&p).names.contains(&"ספרדית ✓".to_string()) && s.view(&p).button == Some("להסיר"));
    pick(&mut s, &p, "איטלקית");
    assert!(s.press(&mut p));
    p.save();
    let q = load();
    assert!(q.added == ["es", "it"] && q.order == ["he", "en", "ru", "uk", "es", "it"] && q.on == p.on);
    // the file stays as long as one of its languages does
    assert!(s.press(&mut p) && pack::of("es").unwrap().ready());
    pick(&mut s, &p, "ספרדית");
    assert!(s.press(&mut p) && !pack::of("es").unwrap().ready() && p.order.len() == 4);
    // a file that is gone
    let q = load();
    assert!(q.added.is_empty() && q.on == ["he", "en"]);
    for (name, code) in [("צרפתית", "fr"), ("גרמנית", "de"), ("יפנית", "ja"), ("קוריאנית", "ko")] {
        fake(code);
        pick(&mut s, &p, name);
        assert!(s.press(&mut p));
    }
    pick(&mut s, &p, "ספרדית");
    assert!(s.view(&p).button.is_none() && s.view(&p).says.contains("אפשר עד 8 שפות") && !s.press(&mut p));
    for (interface, first) in [("en", "Afrikaans"), ("he", "אודיה")] {
        kolmus_core::ui::set(interface, "");
        pick(&mut s, &p, kolmus_core::lang::name("es"));
        let v = s.view(&p);
        assert!(v.names[1] == first && v.says.contains(&v.names[v.at]), "{v:?}");
        every_line(&mut s, &p);
    }
    for c in ["fr", "de", "ja", "ko"] {
        p.remove(c);
    }
    kolmus_core::ui::set("en", "");
    every_line(&mut s, &p);
    kolmus_core::ui::set("he", "");
    std::fs::remove_dir_all(pack::folder()).unwrap();
}

fn every_line(s: &mut Shelf, p: &Prefs) {
    for l in s.view(p).names.iter().skip(1).map(|n| n.trim_end_matches(" ✓").to_string()).collect::<Vec<_>>() {
        pick(s, p, &l);
        assert!(s.view(p).says.chars().count() < 135, "too long for its place: {}", s.view(p).says);
    }

}

/// The share of letters that are wrong.
fn wrong(got: &str, want: &str) -> f32 {
    let letters = |s: &str| s.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect::<Vec<_>>();
    let (a, b) = (letters(got), letters(want));
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut old = std::mem::replace(&mut row[0], i + 1);
        for (j, y) in b.iter().enumerate() {
            let best = (row[j + 1].min(row[j]) + 1).min(old + (x != y) as usize);
            old = std::mem::replace(&mut row[j + 1], best);
        }
    }
    row[b.len()] as f32 / b.len() as f32
}

const SAID: [(&str, &str, &str); 3] = [
    ("es", "ספרדית", "Las arenas son blanquecinas de grano medio y tiene muy poca asistencia"),
    ("fr", "צרפתית", "Sous le consulat il devient conservateur des eaux et forêts et conseiller général"),
    ("de", "גרמנית", "Der hinter diesem Portal liegenden Raum wurde als Leichenhalle genutzt"),
];

fn real() {
    let Ok(clips) = std::env::var("CLIPS") else { return };
    let said = |choice: &str, clip: &str| {
        let b = std::fs::read(format!("{clips}/{clip}.pcm")).unwrap();
        let pcm: Vec<f32> = b.chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0).collect();
        let mut s = Speech::new(choice, "")?;
        pcm.chunks(800).try_for_each(|p| s.push(p).map(drop))?;
        s.finish()?;
        println!("{choice} / {clip}: {}", s.all());
        Ok::<String, String>(s.all().into())
    };
    assert_eq!(said("fr", "fr").unwrap_err(), "חסר קובץ של צרפתית");
    let (mut s, mut p) = (Shelf::new(fetch), load());
    for (code, name, _) in SAID {
        pick(&mut s, &p, name);
        let mut changed = s.press(&mut p); // German comes with French
        while s.busy() {
            std::thread::sleep(Duration::from_millis(500));
            println!("{}", s.view(&p).says);
            changed = s.tick(&mut p).is_some();
        }
        assert!(changed && p.on.contains(&code), "{}", s.view(&p).says);
    }
    for (code, _, want) in SAID {
        // alone, and told apart from all the others
        for choice in [code.to_string(), p.choice()] {
            let got = said(&choice, code).unwrap();
            assert!(wrong(&got, want) < 0.2, "{choice}: {got}");
        }
    }
    assert!(said(&p.choice(), "hebrew_speech_kan-383").unwrap().contains("אין חוק"));
    assert!(said(&p.choice(), "jfk").unwrap().contains("your country"));
}

/// One test: they share the folder.
#[test]
fn languages() {
    let dir = std::env::temp_dir().join(format!("kolmus-languages-{}", std::process::id()));
    // SAFETY: nothing else runs yet
    unsafe { std::env::set_var("KOLMUS_HOME", &dir) };
    downloads();
    shelf();
    real();
    let _ = std::fs::remove_dir_all(dir);
}
