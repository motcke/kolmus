//! How the text gets into the program in front. Linux has no one way: each kind of desktop has its own.

use crate::{field, ibus, wayland, x11};
use kolmus_core::dictation::Field;
use std::sync::OnceLock;
use std::sync::mpsc::Receiver;

/// How the user talks now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Talk {
    No,
    /// Holding the shortcut.
    Hold,
    Free,
}

pub trait Hands: Send + Sync {
    /// A dictation starts.
    fn begin(&self) {}
    /// No dictation is left, and none waits for its last words.
    fn rest(&self) {}
    /// Keys that are an order to Kolmus now, such as the one that ends it, do not go to the program in front.
    fn talk(&self, _: Talk) {}
    /// A key ended the dictation, and it went to the program in front too: `letter` if it typed something. Takes that back.
    /// False: it cannot be, and the cursor may have moved.
    fn undo(&self, letter: bool) -> bool {
        letter
    }
    /// The window in front, by a number. None: there is nowhere to type.
    fn front(&self) -> Option<isize>;
    /// Whether text can go in while the user talks.
    fn live(&self) -> bool {
        true
    }
    /// Deletes so many characters before the cursor, and types.
    fn type_text(&self, delete: usize, text: &str);
    /// How many of the characters that were typed last may still change.
    fn unsure(&self, _: usize) {}
    fn look(&self) -> Receiver<Field> {
        field::look()
    }
}

/// Only the clipboard: the desktop lets no program type.
struct None_;

impl Hands for None_ {
    fn front(&self) -> Option<isize> {
        None
    }
    fn type_text(&self, _: usize, _: &str) {}
}

static HANDS: OnceLock<Box<dyn Hands>> = OnceLock::new();
static TIED: OnceLock<bool> = OnceLock::new();

/// Whether this is Wayland, where programs know nothing of each other.
pub fn on_wayland() -> bool {
    std::env::var_os("WAYLAND_DISPLAY").is_some_and(|w| !w.is_empty())
}

pub fn get() -> &'static dyn Hands {
    &**HANDS.get_or_init(|| {
        let way: Option<Box<dyn Hands>> = if on_wayland() {
            // a keyboard of our own (Sway, Hyprland, Niri and the like); IBus (GNOME); or pasting (KDE)
            wayland::keyboard().or_else(|| if wayland::kde() { None } else { ibus::hands() }).or_else(wayland::paste)
        } else {
            x11::hands()
        };
        let _ = TIED.set(way.is_none());
        way.unwrap_or(Box::new(None_))
    })
}

/// There is no way to type here.
pub fn tied() -> bool {
    get();
    TIED.get() == Some(&true)
}
