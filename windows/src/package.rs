//! From the Microsoft Store, or just Kolmus.exe. It is the same code in both, and it asks Windows which one it is. Only the
//! models are not inside the program of the Store, but beside it (the feature `store`).
//!
//! From the Store, Windows keeps what the program writes to %APPDATA% and to the registry where no other program sees it.
//! So the settings are in the package's own folder, and startup.rs asks Windows in another way. New versions come from
//! the Store.

use kolmus_core::prefs;
use std::path::PathBuf;
use std::sync::LazyLock;
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::Storage::Packaging::Appx::GetCurrentPackageFamilyName;
use windows::core::PWSTR;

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

#[cfg(test)]
mod tests {
    #[test]
    fn a_plain_program() {
        assert!(!super::inside());
    }
}
