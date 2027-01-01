//! What happens to the words between the engine and the text field. The rules of polish and context are the same as in
//! android/src/dev/mordechai/kolmus/Text.java; plan is only here, because here the text goes into the field while it still changes.

use crate::lang;
use regex::{Regex, escape};
use std::sync::LazyLock;
use tinyasr::{Event, Word};

/// What was heard so far: finished sentences, and the open one, still being corrected.
#[derive(Default)]
pub struct Live {
    done: String,
    all: String,
    kept: usize,
}

impl Live {
    /// Takes the engine's events. True if the text changed.
    pub fn accept(&mut self, events: &[Event]) -> bool {
        let mut changed = false;
        for e in events {
            match e {
                Event::Commit(words) => {
                    append(&mut self.done, words);
                    self.all.clone_from(&self.done);
                }
                Event::Partial { open, tail } => {
                    self.all.clone_from(&self.done);
                    append(&mut self.all, open);
                    append(&mut self.all, tail);
                }
                _ => continue,
            }
            changed = true;
        }
        changed
    }
    /// Everything finished so far stays for good.
    pub fn keep(&mut self) {
        self.kept = self.done.len();
    }
    /// Forgets what came after keep(): another language will write it again.
    pub fn rewind(&mut self) {
        self.done.truncate(self.kept);
        self.all.clone_from(&self.done);
    }
    pub fn all(&self) -> &str {
        &self.all
    }
    /// The part that stays for good.
    pub fn sure(&self) -> &str {
        &self.done[..self.kept.min(self.done.len())]
    }
}

fn append(out: &mut String, words: &[Word]) {
    for w in words {
        if w.text.is_empty() {
            continue;
        }
        if !w.join && !out.is_empty() && !out.ends_with(char::is_whitespace) && !w.text.starts_with(char::is_whitespace) {
            out.push(' ');
        }
        out.push_str(&w.text);
    }
}

/// The time (s) the last finished word in these events ends at, when a sentence ended.
pub fn ended(events: &[Event]) -> Option<f32> {
    events.iter().rev().find_map(|e| match e {
        Event::Commit(w) => w.last().map(|w| w.end),
        _ => None,
    })
}

fn re(s: &str) -> Regex {
    Regex::new(s).unwrap()
}
// the engine's mark for "stopped in mid-thought"; nobody dictates it
static DOTS: LazyLock<Regex> = LazyLock::new(|| re(r"\s*(?:\.{3}|…)"));
// the engine adds its own to a full stop of another writing
static STOPS: LazyLock<Regex> = LazyLock::new(|| re(r"([。？！።။։])\."));
static WORD: LazyLock<Regex> = LazyLock::new(|| re(r"([\p{L}\p{N}]+)([,.…]*\s*)"));
static FILLER: LazyLock<Regex> = LazyLock::new(|| re(r"^(?:א+מ{2,}|אמ{2,}ם|אה{2,}|אהמ+|ה?מ{3,})$"));
static ENGLISH_FILLER: LazyLock<Regex> = LazyLock::new(|| re(r"^(?:[Uu]m+|[Uu]h+|[Hh]mm+)$"));
// only when said on its own, between pauses: "add a new line to the table" stays as it is
static NEW_LINE: LazyLock<Regex> = LazyLock::new(|| re(r"(^|[.,?!:;])\s*(?:שורה חדשה|[Nn]ew line)\s*(?:[.,!]+\s*|$)"));
static SPACES: LazyLock<Regex> = LazyLock::new(|| re(r"[ \t]{2,}"));

/// `choice`: the languages it was said in.
pub fn polish(s: &str, dictionary: &str, fillers: bool, commands: bool, choice: &str) -> String {
    let mut s = STOPS.replace_all(&DOTS.replace_all(s, ""), "$1").into_owned();
    if fillers {
        // "um" is a word in German and Portuguese, and maybe in others that are not in the app
        let own = lang::split(choice).into_iter().all(lang::own);
        s = WORD.replace_all(&s, |c: &regex::Captures| if FILLER.is_match(&c[1]) || own && ENGLISH_FILLER.is_match(&c[1]) { String::new() } else { c[0].to_string() }).into_owned();
    }
    if commands {
        s = NEW_LINE.replace_all(&s, |c: &regex::Captures| format!("{}\n", if &c[1] == "," { "" } else { &c[1] })).into_owned();
    }
    for line in dictionary.lines() {
        let Some((from, to)) = line.split_once('=') else { continue };
        let (from, to) = (from.trim(), to.trim());
        if from.is_empty() {
            continue;
        }
        let Ok(r) = Regex::new(&format!("(?i){}", escape(from))) else { continue };
        let (mut out, mut at) = (String::new(), 0);
        for m in r.find_iter(&s) {
            // a letter or digit on either side means we are inside a word
            if s[..m.start()].ends_with(char::is_alphanumeric) || s[m.end()..].starts_with(char::is_alphanumeric) {
                continue;
            }
            out.push_str(&s[at..m.start()]);
            out.push_str(to);
            at = m.end();
        }
        out.push_str(&s[at..]);
        s = out;
    }
    SPACES.replace_all(&s, " ").trim().to_string()
}

/// The dictionary's words for the engine to listen for: plain lines, and the right side of "heard = written".
pub fn context(dictionary: &str) -> String {
    let words = dictionary.lines().map(|l| l.split_once('=').map_or(l, |(_, w)| w).trim()).filter(|w| !w.is_empty());
    words.collect::<Vec<_>>().join(", ")
}

/// Whether a space is due between the character before the cursor and the text.
pub fn spaced(before: Option<char>, text: &str) -> bool {
    let (Some(b), Some(t)) = (before, text.chars().next()) else { return false };
    !(dense(b) && dense(t) || b.is_whitespace() || b.is_control() || "([{\"'«“‘@#/־-".contains(b) || ".,?!;:)\n".contains(t))
}

/// Of a writing without spaces between words: Chinese, Japanese, Thai, Lao, Burmese, Khmer.
fn dense(c: char) -> bool {
    matches!(c, '\u{0E00}'..='\u{0EFF}' | '\u{1000}'..='\u{109F}' | '\u{1780}'..='\u{17FF}' | '\u{3000}'..='\u{30FF}' | '\u{3400}'..='\u{9FFF}' | '\u{FF00}'..='\u{FFEF}')
}

/// What the field should say now, given what was typed into it, and the text before and now. Going back over many words
/// is a flicker and a risk, so while a sentence is open only its last words follow every guess: a comma that comes and
/// goes further back waits for the end of the sentence, and another word there waits until it is heard twice in a row.
/// `sure`: how many words from the start will not change any more.
pub fn plan(typed: &str, before: &str, now: &str, sure: usize) -> String {
    const NEAR: usize = 3;
    let (t, p, n): (Vec<&str>, Vec<&str>, Vec<&str>) = (typed.split(' ').collect(), before.split(' ').collect(), now.split(' ').collect());
    let same = |a: &str, b: &str| a == b || a.contains('\n') == b.contains('\n') && a.chars().filter(|c| c.is_alphanumeric()).eq(b.chars().filter(|c| c.is_alphanumeric()));
    let mut out: Vec<&str> = Vec::with_capacity(n.len());
    let mut i = 0;
    while i < t.len() && i < n.len() && same(t[i], n[i]) {
        out.push(if i < sure || i + NEAR > t.len() { n[i] } else { t[i] });
        i += 1;
    }
    let far = i >= sure && i + NEAR < t.len();
    if far && !(i < n.len() && p.get(i).is_some_and(|w| same(w, n[i]))) {
        return typed.to_string();
    }
    out.extend_from_slice(&n[i.min(n.len())..]);
    out.join(" ")
}

/// How to turn one text into the other from its end: how many characters to delete, and what to type.
pub fn edit<'a>(from: &str, to: &'a str) -> (usize, &'a str) {
    let same: usize = from.chars().zip(to.chars()).take_while(|(a, b)| a == b).map(|(a, _)| a.len_utf8()).sum();
    (from[same..].chars().count(), &to[same..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn polishing() {
        let p = |s: &str, d: &str| polish(s, d, true, true, "he,en");
        assert_eq!(p("אממ, אני אהה חושב שכן...", ""), "אני חושב שכן");
        assert_eq!(p("אמא אמרה לי. Umm, hmm yes um.", ""), "אמא אמרה לי. yes");
        assert_eq!(p("שלום, שורה חדשה. מה נשמע?", ""), "שלום\nמה נשמע?");
        assert_eq!(p("Hello. New line. Bye", ""), "Hello.\nBye");
        assert_eq!(p("תוסיף שורה חדשה לטבלה", ""), "תוסיף שורה חדשה לטבלה");
        assert_eq!(p("העליתי לגיטהאב את גיטהאב.", "גיטהאב = GitHub\nכרישים"), "העליתי לגיטהאב את GitHub.");
        assert_eq!(polish("אממ, כן", "", false, false, "he"), "אממ, כן");
        assert_eq!(polish("Um zehn Uhr, אממ, hmm.", "", true, true, "he,de"), "Um zehn Uhr, hmm.");
        assert_eq!(polish("你好。.", "", true, true, "zh-Hans"), "你好。");
        assert_eq!(context("כרישים\n\nגיטהאב = GitHub\nא ="), "כרישים, GitHub");
    }

    #[test]
    fn spaces() {
        assert!(!spaced(Some('好'), "你") && spaced(Some('a'), "你"));
        assert!(spaced(Some('א'), "ב") && spaced(Some('.'), "ב"));
        assert!(!spaced(Some(' '), "ב") && !spaced(None, "ב") && !spaced(Some('('), "ב") && !spaced(Some('א'), ", ב") && !spaced(Some('\r'), "ב"));
    }

    #[test]
    fn edits() {
        assert_eq!(edit("שלום עולם", "שלום לכולם"), (4, "לכולם"));
        assert_eq!(edit("", "אב"), (0, "אב"));
        assert_eq!(edit("אב", ""), (2, ""));
    }

    #[test]
    fn typing_plan() {
        let t = "אחת שתיים שלוש ארבע חמש שש";
        // more words, and the last ones corrected at once
        assert_eq!(plan(t, t, "אחת שתיים שלוש ארבע חמש שבע שמונה", 0), "אחת שתיים שלוש ארבע חמש שבע שמונה");
        // a comma far back waits, and the new word does not
        assert_eq!(plan(t, t, "אחת, שתיים שלוש ארבע חמש שש שבע", 0), "אחת שתיים שלוש ארבע חמש שש שבע");
        // until the sentence is finished
        assert_eq!(plan(t, t, "אחת, שתיים שלוש ארבע חמש שש שבע", 7), "אחת, שתיים שלוש ארבע חמש שש שבע");
        // another word far back: when heard twice
        let n = "אחד שתיים שלוש ארבע חמש שש";
        assert_eq!(plan(t, t, n, 0), t);
        assert_eq!(plan(t, n, n, 0), n);
        assert_eq!(plan(t, t, n, 1), n);
        // the text got shorter
        assert_eq!(plan(t, t, "אחת", 0), t);
        assert_eq!(plan(t, t, "אחת שתיים שלוש ארבע חמש", 0), "אחת שתיים שלוש ארבע חמש");
        assert_eq!(plan("", "", "שלום לך", 0), "שלום לך");
        assert_eq!(plan("אחת שתיים", "", "", 0), "");
    }
}
