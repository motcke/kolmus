//! Opening at login: a file in the user's own autostart folder, which every desktop reads.

use std::path::PathBuf;

/// Says nothing when it starts.
pub const QUIET: &str = "--quiet";

fn file() -> PathBuf {
    let base = std::env::var_os("KOLMUS_HOME").or_else(|| std::env::var_os("XDG_CONFIG_HOME")).map(PathBuf::from);
    base.unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config")).join("autostart/il.kolmus.desktop")
}

/// The program that is now where this one was, when a new version was installed since this one started.
pub fn replaced() -> Option<PathBuf> {
    let now = std::fs::read_link("/proc/self/exe").ok()?;
    now.to_str()?.strip_suffix(" (deleted)").map(PathBuf::from).filter(|p| p.exists())
}

/// The settings of a desktop turn it off with a line in the file.
pub fn is_on() -> bool {
    std::fs::read_to_string(file()).is_ok_and(|s| !s.lines().any(|l| matches!(l.trim(), "Hidden=true" | "X-GNOME-Autostart-enabled=false")))
}

pub fn set(on: bool) {
    let f = file();
    if !on {
        let _ = std::fs::remove_file(f);
        return;
    }
    let Ok(program) = std::env::current_exe() else { return };
    let plain = program.display().to_string();
    let program = plain.replace('\\', r"\\\\").replace('"', r#"\\""#).replace('$', r"\\$").replace('`', r"\\`").replace('%', "%%");
    let text = format!("[Desktop Entry]\nType=Application\nName=Kolmus\nIcon=il.kolmus\nTryExec={plain}\nExec=\"{program}\" {QUIET}\nX-GNOME-Autostart-enabled=true\n");
    let _ = std::fs::create_dir_all(f.parent().unwrap()).and_then(|_| std::fs::write(f, text));
}
