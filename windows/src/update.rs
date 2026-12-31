//! Asks GitHub for the newest version. When and whether to ask is in core/src/update.rs.

use kolmus_core::update::{RELEASES, newest};
use windows::Win32::System::Com::{IBindStatusCallback, Urlmon::URLOpenBlockingStreamW};
use windows::core::{IUnknown, PCWSTR};

pub const PAGE: &str = "https://github.com/motcke/kolmus/releases?q=windows&expanded=true";

/// Takes its time: not for the main thread.
pub fn ask() -> Option<String> {
    newest(&fetch(RELEASES)?, "windows")
}

fn fetch(url: &str) -> Option<String> {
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

    #[test]
    fn reaches_the_internet() {
        let at = "https://raw.githubusercontent.com/dkaraush/tinyasr/c2e03f26442ab2e4b9e14c3919a85eede2f86d84/";
        assert!(fetch(&format!("{at}LICENSE")).unwrap().contains("Apache License"));
        assert!(!fetch(&format!("{at}no-such-file")).unwrap_or_default().contains("Apache"));
    }
}
