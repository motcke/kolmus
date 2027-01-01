//! From the Microsoft Store, or just Kolmus.exe. It is the same code in both, and it asks Windows which one it is. Only the
//! models are not inside the program of the Store, but beside it (the feature `store`).
//!
//! From the Store, Windows keeps what the program writes to %APPDATA% and to the registry where no other program sees it.
//! So the settings are in the package's own folder, and startup.rs asks Windows in another way. New versions come from
//! the Store.

use kolmus_core::prefs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use windows::Win32::Foundation::{CloseHandle, ERROR_SUCCESS, HANDLE, HWND};
use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VS_FIXEDFILEINFO, VerQueryValueW};
use windows::Win32::Storage::Packaging::Appx::GetCurrentPackageFamilyName;
use windows::Win32::System::Threading::{OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, QueryFullProcessImageNameW};
use windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId;
use windows::core::{PCWSTR, PWSTR, w};

/// The package's name, when there is one.
static FAMILY: LazyLock<Option<String>> = LazyLock::new(|| {
    let mut name = [0u16; 128]; // at most 64, with the zero
    let mut n = name.len() as u32;
    let r = unsafe { GetCurrentPackageFamilyName(&mut n, Some(PWSTR(name.as_mut_ptr()))) };
    // a program that came from the Store, as some browsers do, lends its package to what it starts
    let ours = std::env::current_exe().is_ok_and(|exe| exe.with_file_name("AppxManifest.xml").exists());
    (r == ERROR_SUCCESS && ours).then(|| String::from_utf16_lossy(&name[..(n as usize).saturating_sub(1)]))
});

pub fn inside() -> bool {
    FAMILY.is_some()
}

/// The first thing to do, before there are other threads: in a package, the settings go to its own folder. The first
/// time, they are those of Kolmus.exe, for whoever had it before.
pub fn settle() {
    let (Some(family), Some(local)) = (&*FAMILY, std::env::var_os("LOCALAPPDATA")) else { return };
    let (old, new) = (prefs::folder(), PathBuf::from(local).join("Packages").join(family).join("LocalState"));
    if !new.join("settings.txt").exists() {
        let _ = std::fs::create_dir_all(&new);
        for f in ["dictionary.txt", "recent.txt", "settings.txt"] {
            let _ = std::fs::copy(old.join(f), new.join(f));
        }
        // that Kolmus.exe starts with Windows says nothing of this one
        if let Ok(s) = std::fs::read_to_string(new.join("settings.txt")) {
            let _ = std::fs::write(new.join("settings.txt"), s.replace("at_login=set\n", ""));
        }
    }
    // SAFETY: nothing else runs yet
    unsafe { std::env::set_var("KOLMUS_HOME", new) };
}

/// The file of the program that has this window, and the program itself, to wait for. The handle is the caller's to close.
pub fn program(window: HWND) -> Option<(PathBuf, HANDLE)> {
    let (mut id, mut name, mut n) = (0, [0u16; 1024], 1024);
    unsafe {
        GetWindowThreadProcessId(window, Some(&mut id));
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE, false, id).ok()?;
        if QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(name.as_mut_ptr()), &mut n).is_err() {
            let _ = CloseHandle(p);
            return None;
        }
        Some((String::from_utf16_lossy(&name[..n as usize]).into(), p))
    }
}

pub fn from_store(program: &Path) -> bool {
    program.components().any(|c| c.as_os_str().eq_ignore_ascii_case("WindowsApps"))
}

/// The version that is written in the file. Kolmus has it from 1.3.3 on.
pub fn version(program: &Path) -> Option<String> {
    let path = crate::wide(&program.to_string_lossy());
    let path = PCWSTR(path.as_ptr());
    unsafe {
        let mut all = vec![0u8; GetFileVersionInfoSizeW(path, None) as usize];
        if all.is_empty() {
            return None;
        }
        GetFileVersionInfoW(path, None, all.len() as u32, all.as_mut_ptr().cast()).ok()?;
        let (mut at, mut n) = (std::ptr::null_mut(), 0);
        if !VerQueryValueW(all.as_ptr().cast(), w!("\\"), &mut at, &mut n).as_bool() || (n as usize) < size_of::<VS_FIXEDFILEINFO>() {
            return None;
        }
        let v = at.cast::<VS_FIXEDFILEINFO>().read_unaligned();
        Some(format!("{}.{}.{}", v.dwFileVersionMS >> 16, v.dwFileVersionMS & 0xFFFF, v.dwFileVersionLS >> 16))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn versions_of_files() {
        assert_eq!(super::version(&std::env::current_exe().unwrap().with_file_name("gone.exe")), None);
        let windows = std::env::var("SystemRoot").unwrap() + r"\System32\notepad.exe";
        assert!(super::version(windows.as_ref()).is_some_and(|v| v.starts_with("10.")));
        assert!(super::from_store(r"C:\Program Files\WindowsApps\Kolmus_1\Kolmus.exe".as_ref()) && !super::from_store(windows.as_ref()));
    }

    #[test]
    fn a_plain_program() {
        assert!(!super::inside());
    }
}
