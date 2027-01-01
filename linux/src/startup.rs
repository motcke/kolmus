//! Opening at login: a file in the user's own autostart folder, which every desktop reads.

use std::path::PathBuf;

/// Says nothing when it starts.
pub const QUIET: &str = "--quiet";

fn file() -> PathBuf {
    let base = std::env::var_os("KOLMUS_HOME").or_else(|| std::env::var_os("XDG_CONFIG_HOME")).map(PathBuf::from);
    base.unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config")).join("autostart/il.kolmus.desktop")
}

pub fn is_on() -> bool {
    file().exists()
}

pub fn set(on: bool) {
    let f = file();
    if !on {
        let _ = std::fs::remove_file(f);
        return;
    }
    let Ok(program) = std::env::current_exe() else { return };
    let program = program.to_string_lossy().replace('\\', r"\\\\").replace('"', r#"\\""#).replace('$', r"\\$").replace('`', r"\\`").replace('%', "%%");
    let text = format!("[Desktop Entry]\nType=Application\nName=Kolmus\nIcon=il.kolmus\nExec=\"{program}\" {QUIET}\nX-GNOME-Autostart-enabled=true\n");
    let _ = std::fs::create_dir_all(f.parent().unwrap()).and_then(|_| std::fs::write(f, text));
}
