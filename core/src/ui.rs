//! The texts of the interface, in the language that it is in. They are in core/lang, a file for each language
//! (docs/translating.md). What is said and typed has its own languages, in lang.rs.

use std::collections::HashMap;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

include!(concat!(env!("OUT_DIR"), "/files.rs"));
const HEBREW: usize = 0;
const ENGLISH: usize = 1;
/// Written from the right.
const RIGHT: [&str; 10] = ["ar", "ckb", "dv", "fa", "he", "ps", "sd", "ug", "ur", "yi"];

type Texts = HashMap<&'static str, String>;
static TEXTS: LazyLock<Vec<Texts>> = LazyLock::new(|| FILES.iter().map(|f| parse(f.1)).collect());
/// The one of FILES that is in use.
static NOW: AtomicUsize = AtomicUsize::new(HEBREW);

/// key=text in each line, with \n for a new line; # starts a comment.
fn parse(file: &'static str) -> Texts {
    let lines = file.lines().map(str::trim_start).filter(|l| !l.starts_with(['#', '!']));
    lines.filter_map(|l| l.split_once('=')).map(|(k, v)| (k.trim_end(), unescape(v.trim_start()))).collect()
}

fn unescape(s: &str) -> String {
    let (mut out, mut it) = (String::new(), s.chars());
    while let Some(c) = it.next() {
        out.extend(if c != '\\' { Some(c) } else {
            match it.next() {
                Some('n') => Some('\n'),
                Some('t') => Some('\t'),
                Some('u') => u32::from_str_radix(&it.by_ref().take(4).collect::<String>(), 16).ok().and_then(char::from_u32),
                c => c,
            }
        });
    }
    out
}

/// `choice`: a code out of languages(), or nothing, for the system's language. `system`: that one, such as en-US.
pub fn set(choice: &str, system: &str) {
    NOW.store(pick(&FILES.iter().map(|f| f.0).collect::<Vec<_>>(), choice, system), Relaxed);
}

/// The system's has English for a language that has no file.
fn pick(codes: &[&str], choice: &str, system: &str) -> usize {
    let plain = |s: &str| s.replace('_', "-").to_lowercase() + "-";
    let fits = (0..codes.len()).filter(|i| plain(system).starts_with(&plain(codes[*i])));
    codes.iter().position(|c| *c == choice).or_else(|| fits.max_by_key(|i| codes[*i].len())).unwrap_or(ENGLISH)
}

/// The codes of the languages, and what each calls itself.
pub fn languages() -> impl Iterator<Item = (&'static str, &'static str)> {
    FILES.iter().zip(&*TEXTS).map(|(f, t)| (f.0, t.get("language").map_or(f.0, |s| s)))
}

/// Whether the interface runs from right to left.
pub fn rtl() -> bool {
    RIGHT.contains(&FILES[NOW.load(Relaxed)].0.split(['_', '-']).next().unwrap())
}

/// What is not translated yet is in English, and if not there, in Hebrew.
fn find<'a>(all: &'a [Texts], now: usize, key: &'a str) -> &'a str {
    [now, ENGLISH, HEBREW].iter().find_map(|i| all[*i].get(key).filter(|s| !s.is_empty())).map_or(key, |s| s)
}

pub fn t(key: &'static str) -> &'static str {
    find(&TEXTS, NOW.load(Relaxed), key)
}

/// With what goes in place of each {name}.
pub fn fill(key: &'static str, with: &[(&str, &str)]) -> String {
    with.iter().fold(t(key).into(), |s, (name, v)| s.replace(&format!("{{{name}}}"), v))
}

#[cfg(test)]
mod tests {
    use super::*;
    use regex::Regex;
    use std::collections::BTreeSet;

    fn all(r: &str, s: &str) -> BTreeSet<String> {
        Regex::new(r).unwrap().captures_iter(s).map(|c| c[1].to_string()).collect()
    }

    #[test]
    fn the_same_in_every_language() {
        assert_eq!((FILES[HEBREW].0, FILES[ENGLISH].0), ("he", "en"));
        let he = &TEXTS[HEBREW];
        for ((code, file), texts) in FILES.iter().zip(&*TEXTS) {
            let lines = file.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')).count();
            assert_eq!(lines, texts.len(), "{code}: a key twice, or a line that is not key=text");
            // volunteers translate bit by bit, and what is missing shows in English; only Hebrew and English must be whole
            let whole = *code == "he" || *code == "en";
            let keys = |t: &Texts| t.keys().copied().collect::<BTreeSet<_>>();
            assert_eq!(keys(texts).difference(&keys(he)).collect::<Vec<_>>(), [&""; 0], "{code}: keys that Hebrew does not have");
            if whole { assert_eq!(keys(he).difference(&keys(texts)).collect::<Vec<_>>(), [&""; 0], "{code}: not translated"); }
            for (key, text) in texts {
                if text.trim().is_empty() { assert!(!whole, "{code}: {key} is empty"); continue; }
                assert_eq!(all(r"(\{\w*\})", text), all(r"(\{\w*\})", &he[key]), "{code}: {key}");
            }
        }
    }

    /// Every key in the code has a text, and every text is used.
    #[test]
    fn keys_of_the_code() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let sources = ["core/src", "windows/src", "mac/src", "linux/src"].iter().flat_map(|d| std::fs::read_dir(root.join(d)).unwrap()).map(|f| f.unwrap().path()).filter(|f| f.is_file());
        let code: String = sources.chain([root.join("mac/build.sh"), root.join("linux/build.sh")]).map(|f| std::fs::read_to_string(f).unwrap()).collect();
        let used = all(r#"\b(?:t|fill|with_text)\(\s*"([\w.]+)""#, &code);
        assert_eq!(used.iter().filter(|k| !TEXTS[HEBREW].contains_key(&***k)).collect::<Vec<_>>(), [""; 0], "no such text");
        assert_eq!(TEXTS[HEBREW].keys().filter(|k| !code.contains(&format!("\"{k}\""))).collect::<Vec<_>>(), [&""; 0], "never used");
    }

    #[test]
    fn falls_back() {
        let all = ["a=א\nb=ב\nc=ג", "a=A\nb=B", "a=Ä\nb="].map(parse);
        assert_eq!(["a", "b", "c", "d"].map(|k| find(&all, 2, k)), ["Ä", "B", "ג", "d"]);
    }

    #[test]
    fn files() {
        let p = parse("# x=y\n\n k = a = b\\nc \\u05d0\\\\\n!no=1");
        assert_eq!((p.len(), &*p["k"]), (1, "a = b\nc א\\"));
        assert_eq!(languages().take(2).collect::<Vec<_>>(), [("he", "עברית"), ("en", "English")]);
    }

    #[test]
    fn the_right_language() {
        let at = |choice, system| { let c = ["he", "en", "pt", "pt_BR"]; c[pick(&c, choice, system)] };
        assert_eq!(["he-IL", "he", "en-GB", "fr-FR", "", "pt-PT", "pt-BR", "hen"].map(|s| at("", s)), ["he", "he", "en", "en", "en", "pt", "pt_BR", "en"]);
        assert_eq!([at("he", "en-US"), at("en", "he-IL"), at("gone", "he-IL")], ["he", "en", "he"]);
    }
}
