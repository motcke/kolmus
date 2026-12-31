//! Starting with Windows: a line in the user's own part of the registry.

use crate::wide;
use windows::Win32::System::Registry::*;
use windows::core::{PCWSTR, w};

const RUN: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const NAME: PCWSTR = w!("Kolmus");
/// Says nothing when it starts.
pub const QUIET: &str = "--quiet";

pub fn is_on() -> bool {
    unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN, NAME, RRF_RT_REG_SZ, None, None, None) }.is_ok()
}

pub fn set(on: bool) {
    unsafe {
        if on {
            let exe = std::env::current_exe().unwrap_or_default();
            let line = wide(&format!("\"{}\" {QUIET}", exe.display()));
            let _ = RegSetKeyValueW(HKEY_CURRENT_USER, RUN, NAME, REG_SZ.0, Some(line.as_ptr().cast()), line.len() as u32 * 2);
        } else {
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, NAME);
        }
    }
}
