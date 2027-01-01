//! Opening at login: a file in the user's own LaunchAgents, that opens the app.

use std::path::PathBuf;

/// Says nothing when it starts.
pub const QUIET: &str = "--quiet";

/// Kolmus.app, when that is what runs.
pub fn bundle() -> Option<PathBuf> {
    let program = std::env::current_exe().ok()?;
    program.ancestors().find(|p| p.extension().is_some_and(|e| e == "app")).map(PathBuf::from)
}

/// Whether it still sits where it was downloaded. macOS then runs a copy of it from a folder that changes every time, and
/// what the user allowed is lost.
pub fn misplaced() -> bool {
    bundle().is_some_and(|b| b.to_string_lossy().contains("/AppTranslocation/") || b.starts_with("/Volumes"))
}

fn file() -> PathBuf {
    let home = std::env::var_os("KOLMUS_HOME").or_else(|| std::env::var_os("HOME")).unwrap_or_default();
    PathBuf::from(home).join("Library/LaunchAgents/il.kolmus.plist")
}

/// Whether the app is where it will stay.
pub fn settled() -> bool {
    bundle().is_some() && !misplaced()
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
    let Some(app) = bundle() else { return };
    let app = app.to_string_lossy().replace('&', "&amp;").replace('<', "&lt;");
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>Label</key><string>il.kolmus</string>
  <key>ProgramArguments</key><array>
    <string>/usr/bin/open</string><string>-g</string><string>{app}</string><string>--args</string><string>{QUIET}</string>
  </array>
  <key>RunAtLoad</key><true/>
</dict></plist>
"#
    );
    let _ = std::fs::create_dir_all(f.parent().unwrap()).and_then(|_| std::fs::write(f, text));
}
