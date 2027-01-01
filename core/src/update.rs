//! Whether there is a newer version. It uses the internet only for those who said yes: one request a day to
//! GitHub, that says nothing about the user or the computer. (The only other use is in download.rs.)
//! The same rules as android/src/dev/mordechai/kolmus/Update.java.

use crate::prefs::Prefs;
use regex::Regex;
use std::time::{SystemTime, UNIX_EPOCH};

/// GitHub's list of releases, of all the apps.
pub const RELEASES: &str = "https://api.github.com/repos/motcke/kolmus/releases?per_page=50";
const DAY: u64 = 24 * 60 * 60;

fn numbers(v: &str) -> Vec<u32> {
    let mut n: Vec<u32> = v.split('.').map(|p| p.parse().unwrap_or(0)).collect();
    n.resize(4, 0);
    n
}

pub fn newer(a: &str, than: &str) -> bool {
    numbers(a) > numbers(than)
}

/// The newest version in GitHub's list, of the app with this name there: "windows", "mac" or "linux".
pub fn newest(releases: &str, app: &str) -> Option<String> {
    let tag = Regex::new(&format!(r#""tag_name"\s*:\s*"{app}-v([0-9]+(?:\.[0-9]+)*)""#)).unwrap();
    tag.captures_iter(releases).map(|c| c[1].to_string()).max_by_key(|v| numbers(v))
}

fn seconds() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Whether it is time to look: once a day, if the user wants it.
pub fn due(p: &Prefs) -> bool {
    let now = seconds();
    p.updates == Some(true) && !(now >= p.looked && now - p.looked < DAY)
}

/// The newer version, when one was found.
pub fn waiting<'a>(p: &'a Prefs, current: &str) -> Option<&'a str> {
    (p.updates == Some(true) && newer(&p.newest, current)).then_some(&*p.newest)
}

/// Remembers the answer. Tells of a newer version, the first time.
pub fn found(p: &mut Prefs, newest: String, current: &str) -> Option<String> {
    let news = newest != p.newest;
    (p.looked, p.newest) = (seconds(), newest);
    p.save();
    waiting(p, current).filter(|_| news).map(String::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        let list = r#"[{"tag_name":"android-v2.0"},{"tag_name": "windows-v1.0.9"},{"tag_name":"windows-v1.0.10","name":"x"},{"tag_name":"windows-v1.0"}]"#;
        assert_eq!(newest(list, "windows").as_deref(), Some("1.0.10"));
        assert_eq!(newest(r#"{"message":"Not Found"}"#, "mac"), None);
        assert!(newer("1.1", "1.0.10") && newer("1.0.10", "1.0.9") && !newer("1.0", "1.0.0") && !newer("1.0.1", "1.1"));
    }
}
