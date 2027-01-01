//! The languages, and what a choice of them means for the engine. A choice is a list of codes in the user's order,
//! "he,en": one language, or several together, which are then told apart sentence by sentence.
//! ALL is what the app comes with; the languages of pack.rs are downloaded. The same rules as android/src/dev/mordechai/kolmus/Lang.java.

use crate::{pack, ui::t};

pub const ALL: [&str; 4] = ["he", "en", "ru", "uk"];

/// Most that can be in the list at once: each has a row in the settings, and a model in memory once it was used.
pub const MOST: usize = 8;

/// Whether the app comes with it.
pub fn own(code: &str) -> bool {
    ALL.contains(&code)
}

fn known(code: &str) -> Option<&'static str> {
    ALL.into_iter().chain(pack::languages().map(|l| l.0)).find(|c| *c == code)
}

pub fn split(choice: &str) -> Vec<&'static str> {
    let mut l = Vec::new();
    for s in choice.split(',') {
        if let Some(c) = known(s)
            && !l.contains(&c)
        {
            l.push(c);
        }
    }
    l
}

/// In the language of the interface.
pub fn name(code: &str) -> &'static str {
    match code {
        "he" => t("language.he"),
        "en" => t("language.en"),
        "ru" => t("language.ru"),
        "uk" => t("language.uk"),
        _ => pack::languages().find(|l| l.0 == code).map_or("", |l| t(l.1)),
    }
}

pub fn names(choice: &str) -> String {
    split(choice).into_iter().map(name).collect::<Vec<_>>().join(", ")
}

/// All the languages there are, in the user's order; `added` are the downloaded ones.
pub fn order(saved: &str, added: &[&'static str]) -> Vec<&'static str> {
    let all: Vec<&'static str> = ALL.iter().chain(added).copied().collect();
    let mut l = split(saved);
    l.retain(|c| all.contains(c));
    l.extend(all.iter().filter(|c| !l.contains(c)).copied().collect::<Vec<_>>());
    l
}

/// What can be chosen in the menu, for the languages that are on: nothing on is everything, by detection.
pub fn circle(order: &[&'static str], on: &[&'static str]) -> Vec<String> {
    let mut l = Vec::new();
    if on.len() != 1 {
        l.push(if on.is_empty() { order.join(",") } else { on.join(",") });
    }
    l.extend(on.iter().map(|s| s.to_string()));
    l
}

/// The engine's code for one language of a choice. The Hebrew model also writes English, in the same sentence, so with
/// both in the choice they are one; alone, Hebrew is kept to Hebrew letters (patches/hebrew-only.patch).
pub fn engine(code: &str, choice: &str) -> &'static str {
    let l = split(choice);
    match code {
        "he" if l.contains(&"en") => "he",
        "he" => "he-Hebr",
        "en" if l.contains(&"he") => "he",
        c => known(c).unwrap_or("he"),
    }
}

/// Whether the engine has to be told which language of the choice is being spoken.
pub fn detect(choice: &str) -> bool {
    let l = split(choice);
    l.iter().any(|c| engine(c, choice) != engine(l[0], choice))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choices() {
        assert_eq!(circle(&ALL, &[]), ["he,en,ru,uk"]);
        assert_eq!(circle(&ALL, &["en"]), ["en"]);
        assert_eq!(circle(&ALL, &["en", "he"]), ["en,he", "en", "he"]);
        assert!(!detect("he,en") && !detect("he") && detect("he,ru") && detect("ru,en"));
        assert_eq!([engine("he", "he"), engine("he", "ru,he,en"), engine("en", "en,he"), engine("en", "en,ru")], ["he-Hebr", "he", "he", "en"]);
        assert_eq!(split("he,xx,he,uk"), ["he", "uk"]);
    }

    #[test]
    fn added() {
        assert_eq!((split("fr,xx,he"), names("fr,he")), (vec!["fr", "he"], "צרפתית, עברית".to_string()));
        assert_eq!(order("fr,en,de", &["fr", "es"]), ["fr", "en", "he", "ru", "uk", "es"]);
        assert!(detect("fr,de") && detect("he,en,fr") && !detect("fr"));
        assert_eq!([engine("fr", "he,fr"), engine("he", "he,fr"), engine("en", "he,en,fr"), engine("en", "en,fr")], ["fr", "he-Hebr", "he", "en"]);
        assert!(own("uk") && !own("fr"));
    }
}
