//! Kolmus for Linux: hold Ctrl+Super and talk, and the words go in where the cursor is, correcting themselves on the way.
//! Everything happens on this computer.
#![cfg_attr(not(target_os = "linux"), allow(dead_code))]

mod chord;

#[cfg(target_os = "linux")]
mod app;
#[cfg(target_os = "linux")]
mod field;
#[cfg(target_os = "linux")]
mod hands;
#[cfg(target_os = "linux")]
mod ibus;
#[cfg(target_os = "linux")]
mod keys;
#[cfg(target_os = "linux")]
mod menu;
#[cfg(target_os = "linux")]
mod mic;
#[cfg(target_os = "linux")]
mod pill;
#[cfg(target_os = "linux")]
mod rows;
#[cfg(target_os = "linux")]
mod settings;
#[cfg(target_os = "linux")]
mod startup;
#[cfg(target_os = "linux")]
mod wayland;
#[cfg(target_os = "linux")]
mod x11;

fn main() {
    #[cfg(target_os = "linux")]
    app::run();
}
