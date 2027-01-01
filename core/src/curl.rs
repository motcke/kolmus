//! Downloads through curl, which every Mac has, and the packages for Linux ask for. (Not on Windows: the app in its Store is not to start programs.)

use crate::download::Piece;
use std::io::{BufRead, BufReader, Read};
use std::process::{Child, Command, Stdio};

/// However it ends, curl does too.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

pub fn fetch(address: &str, from: u64, take: &mut dyn FnMut(Piece) -> bool) -> Result<(), String> {
    let mut c = Command::new(if cfg!(target_os = "macos") { "/usr/bin/curl" } else { "curl" });
    // what comes is given at once (N). Not the user's own settings of curl, and not what a proxy says on the way. 15 seconds with nothing coming are a broken connection
    c.args(["-q", "-siLN", "--suppress-connect-headers", "--connect-timeout", "15", "--speed-limit", "1", "--speed-time", "15", "-A", "kolmus"]);
    if from > 0 {
        c.args(["-r", &format!("{from}-")]);
    }
    let mut run = Running(c.arg(address).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|e| e.to_string())?);
    let mut out = BufReader::with_capacity(1 << 16, run.0.stdout.take().unwrap());
    // the head of each answer on the way, until one that does not lead on
    loop {
        let (mut status, mut length, mut range, mut line) = (None, None, None, String::new());
        while out.read_line(&mut line).map_err(|e| e.to_string())? > 0 && !line.trim_end().is_empty() {
            if let Some((k, v)) = line.split_once(':') {
                match k.to_lowercase().as_str() {
                    "content-length" => length = v.trim().parse().ok(),
                    "content-range" => range = Some(v.trim().to_string()),
                    _ => {}
                }
            } else {
                status = line.split(' ').nth(1).and_then(|s| s.trim_end().parse().ok());
            }
            line.clear();
        }
        let Some(status) = status else { return Err("no answer".into()) };
        if matches!(status, 100..=199 | 301 | 302 | 303 | 307 | 308) || line.is_empty() {
            continue;
        }
        if !take(Piece::Answer { status, length, range }) {
            return Ok(());
        }
        break;
    }
    let mut b = vec![0; 1 << 16];
    loop {
        match out.read(&mut b).map_err(|e| e.to_string())? {
            0 => break,
            n if !take(Piece::Bytes(&b[..n])) => return Ok(()),
            _ => {}
        }
    }
    let end = run.0.wait().map_err(|e| e.to_string())?;
    if end.success() { Ok(()) } else { Err(end.to_string()) }
}
