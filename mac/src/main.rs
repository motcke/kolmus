//! Kolmus for the Mac: hold Control+Command and talk, and the words go in where the cursor is, correcting themselves on
//! the way. Everything happens on this computer.
#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

mod chord;

#[cfg(target_os = "macos")]
mod app;
#[cfg(target_os = "macos")]
mod field;
#[cfg(target_os = "macos")]
mod keys;
#[cfg(target_os = "macos")]
mod mic;
#[cfg(target_os = "macos")]
mod pill;
#[cfg(target_os = "macos")]
mod rows;
#[cfg(target_os = "macos")]
mod settings;
#[cfg(target_os = "macos")]
mod startup;

fn main() {
    #[cfg(target_os = "macos")]
    app::run();
}
