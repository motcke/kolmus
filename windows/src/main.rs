//! Kolmus for Windows: hold Ctrl+Win and talk, and the words go in where the cursor is, correcting themselves on the
//! way. Everything happens on this computer.
#![cfg_attr(not(test), windows_subsystem = "windows")]
#![cfg_attr(not(windows), allow(dead_code))]

mod chord;

#[cfg(windows)]
mod field;
#[cfg(windows)]
mod http;
#[cfg(windows)]
mod keys;
#[cfg(windows)]
mod mic;
#[cfg(windows)]
mod package;
#[cfg(windows)]
mod pill;
#[cfg(windows)]
mod rows;
#[cfg(windows)]
mod settings;
#[cfg(windows)]
mod startup;
#[cfg(windows)]
mod update;

#[cfg(windows)]
mod app;
#[cfg(windows)]
use app::{WM_KEY, main_window, wide, with};

fn main() {
    #[cfg(windows)]
    app::run();
}
