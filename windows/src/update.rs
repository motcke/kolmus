//! Whether there is a newer version. The only thing here that uses the internet, and only for those who said yes: one
//! request a day to GitHub, that says nothing about the user or the computer.
//! The same rules as android/src/il/kolmus/Update.java.

use regex::Regex;

#[cfg(windows)]
const RELEASES: &str = "https://api.github.com/repos/motcke/kolmus/releases?per_page=50";
pub const PAGE: &str = "https://github.com/motcke/kolmus/releases?q=windows&expanded=true";
pub const DAY: u64 = 24 * 60 * 60;

fn numbers(v: &str) -> Vec<u32> {
    let mut n: Vec<u32> = v.split('.').map(|p| p.parse().unwrap_or(0)).collect();
    n.resize(4, 0);
    n
}

pub fn newer(a: &str, than: &str) -> bool {
    numbers(a) > numbers(than)
}

/// From GitHub's list of releases, of both apps.
fn newest(releases: &str) -> Option<String> {
    let tag = Regex::new(r#""tag_name"\s*:\s*"windows-v([0-9]+(?:\.[0-9]+)*)""#).unwrap();
    tag.captures_iter(releases).map(|c| c[1].to_string()).max_by_key(|v| numbers(v))
}

/// The newest released version. Takes its time: not for the main thread.
#[cfg(windows)]
pub fn ask() -> Option<String> {
    newest(&fetch(RELEASES)?)
}

#[cfg(windows)]
fn fetch(url: &str) -> Option<String> {
    use windows::Win32::System::Com::{IBindStatusCallback, Urlmon::URLOpenBlockingStreamW};
    use windows::core::{IUnknown, PCWSTR};
    let (mut stream, mut all, mut b) = (None, Vec::new(), [0u8; 8192]);
    unsafe {
        URLOpenBlockingStreamW(None::<&IUnknown>, PCWSTR(crate::wide(url).as_ptr()), &mut stream, 0, None::<&IBindStatusCallback>).ok()?;
        let stream = stream?;
        while all.len() < 2_000_000 {
            let mut n = 0;
            let _ = stream.Read(b.as_mut_ptr().cast(), b.len() as u32, Some(&mut n));
            if n == 0 {
                break;
            }
            all.extend_from_slice(&b[..n as usize]);
        }
    }
    Some(String::from_utf8_lossy(&all).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn reaches_the_internet() {
        let at = "https://raw.githubusercontent.com/dkaraush/tinyasr/c2e03f26442ab2e4b9e14c3919a85eede2f86d84/";
        assert!(fetch(&format!("{at}LICENSE")).unwrap().contains("Apache License"));
        assert!(newest(&fetch(&format!("{at}no-such-file")).unwrap_or_default()).is_none());
    }

    #[test]
    fn versions() {
        let list = r#"[{"tag_name":"android-v2.0"},{"tag_name": "windows-v1.0.9"},{"tag_name":"windows-v1.0.10","name":"x"},{"tag_name":"windows-v1.0"}]"#;
        assert_eq!(newest(list).as_deref(), Some("1.0.10"));
        assert_eq!(newest(r#"{"message":"Not Found"}"#), None);
        assert!(newer("1.1", "1.0.10") && newer("1.0.10", "1.0.9") && !newer("1.0", "1.0.0") && !newer("1.0.1", "1.1"));
    }
}
