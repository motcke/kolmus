//! Wayland, where a program can type only if the desktop has a door for it. Here are two: a keyboard of our own, which Sway,
//! Hyprland, Niri, labwc and others allow, and pressing keys of the user's keyboard, which KDE allows to programs that say
//! so in their .desktop file. The second knows only the keys of the layout in use, so there the text is pasted.

use crate::hands::Hands;
use std::collections::HashMap;
use std::io::Write;
use std::os::fd::AsFd;
use std::sync::atomic::{AtomicIsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use wayland_client::backend::ObjectId;
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_registry::WlRegistry, wl_seat::WlSeat};
use wayland_client::{Connection, Dispatch, EventQueue, Proxy, QueueHandle, delegate_noop, event_created_child};
use wayland_protocols_misc::zwp_virtual_keyboard_v1::client::{zwp_virtual_keyboard_manager_v1::ZwpVirtualKeyboardManagerV1, zwp_virtual_keyboard_v1::ZwpVirtualKeyboardV1};
use wayland_protocols_plasma::fake_input::client::org_kde_kwin_fake_input::OrgKdeKwinFakeInput;
use wayland_protocols_wlr::foreign_toplevel::v1::client::{
    zwlr_foreign_toplevel_handle_v1::{self as handle, ZwlrForeignToplevelHandleV1},
    zwlr_foreign_toplevel_manager_v1::{self as manager, ZwlrForeignToplevelManagerV1},
};

const BACKSPACE: u32 = 14;
const ENTER: u32 = 28;
const SHIFT: u32 = 42;
const INSERT: u32 = 110;
/// Shift, as programs know it.
const SHIFTED: u32 = 1;

/// What the thread that hears from Wayland keeps.
struct State {
    front: Arc<AtomicIsize>,
    /// Windows by a number of our own, and whether each is in front.
    windows: HashMap<ObjectId, (isize, bool)>,
    count: isize,
}

impl Dispatch<WlRegistry, GlobalListContents> for State {
    fn event(_: &mut Self, _: &WlRegistry, _: <WlRegistry as Proxy>::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}
delegate_noop!(State: ignore WlSeat);
delegate_noop!(State: ZwpVirtualKeyboardManagerV1);
delegate_noop!(State: ZwpVirtualKeyboardV1);
delegate_noop!(State: OrgKdeKwinFakeInput);

impl Dispatch<ZwlrForeignToplevelManagerV1, ()> for State {
    fn event(s: &mut Self, _: &ZwlrForeignToplevelManagerV1, e: manager::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let manager::Event::Toplevel { toplevel } = e {
            s.count += 1;
            s.windows.insert(toplevel.id(), (s.count, false));
        }
    }
    event_created_child!(State, ZwlrForeignToplevelManagerV1, [manager::EVT_TOPLEVEL_OPCODE => (ZwlrForeignToplevelHandleV1, ())]);
}

impl Dispatch<ZwlrForeignToplevelHandleV1, ()> for State {
    fn event(s: &mut Self, h: &ZwlrForeignToplevelHandleV1, e: handle::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match e {
            handle::Event::State { state } => {
                let on = state.chunks_exact(4).any(|b| u32::from_ne_bytes([b[0], b[1], b[2], b[3]]) == handle::State::Activated as u32);
                if let Some(w) = s.windows.get_mut(&h.id()) {
                    w.1 = on;
                }
            }
            handle::Event::Closed => {
                s.windows.remove(&h.id());
                h.destroy();
            }
            handle::Event::Done => {}
            _ => return,
        }
        s.front.store(s.windows.values().find(|w| w.1).map_or(0, |w| w.0), Relaxed);
    }
}

fn start() -> Option<(Connection, wayland_client::globals::GlobalList, EventQueue<State>, State)> {
    let c = Connection::connect_to_env().ok()?;
    let (globals, queue) = registry_queue_init::<State>(&c).ok()?;
    Some((c, globals, queue, State { front: Arc::default(), windows: HashMap::new(), count: 0 }))
}

/// Hears what Wayland tells, from now on.
fn hear(mut queue: EventQueue<State>, mut state: State) {
    std::thread::spawn(move || while queue.blocking_dispatch(&mut state).is_ok() {});
}

/// Keys that are letters on any keyboard: some programs look at which key it was too, and not only at what it says.
fn letters() -> impl Iterator<Item = u32> {
    (2..=13).chain(16..=27).chain(30..=41).chain(43..=53).chain(183..=194).chain(200..=239)
}

/// A keyboard of our own. What its keys say is ours to set, so it does not matter which layout is in use, nor what the user
/// holds on the real one.
struct Keyboard {
    wayland: Connection,
    it: ZwpVirtualKeyboardV1,
    says: Mutex<Vec<char>>,
    front: Option<Arc<AtomicIsize>>,
    start: Instant,
}

pub fn keyboard() -> Option<Box<dyn Hands>> {
    let (wayland, globals, mut queue, mut state) = start()?;
    let q = queue.handle();
    let seat: WlSeat = globals.bind(&q, 1..=1, ()).ok()?;
    let it = globals.bind::<ZwpVirtualKeyboardManagerV1, _, _>(&q, 1..=1, ()).ok()?.create_virtual_keyboard(&seat, &q, ());
    let front = globals.bind::<ZwlrForeignToplevelManagerV1, _, _>(&q, 1..=3, ()).ok().map(|_| state.front.clone());
    let k = Keyboard { wayland, it, says: Mutex::default(), front, start: Instant::now() };
    k.set(&[]);
    queue.roundtrip(&mut state).ok()?; // it may be refused
    queue.roundtrip(&mut state).ok()?;
    hear(queue, state);
    Some(Box::new(k))
}

impl Keyboard {
    fn set(&self, says: &[char]) {
        let (mut codes, mut symbols) = (String::new(), String::new());
        for (i, (c, k)) in says.iter().zip(letters()).enumerate() {
            codes += &format!("<K{i}> = {};\n", k + 8);
            symbols += &format!("key <K{i}> {{ type = \"ONE_LEVEL\", [U{:04X}] }};\n", *c as u32);
        }
        let map = format!(
            "xkb_keymap {{\nxkb_keycodes \"kolmus\" {{ minimum = 8; maximum = 255;\n<BKSP> = {};\n<RTRN> = {};\n<LFSH> = {};\n{codes}}};\n\
             xkb_types \"kolmus\" {{ include \"complete\" }};\nxkb_compatibility \"kolmus\" {{ include \"complete\" }};\n\
             xkb_symbols \"kolmus\" {{\nkey <BKSP> {{ [BackSpace] }};\nkey <RTRN> {{ [Return] }};\nkey <LFSH> {{ [Shift_L] }};\n{symbols}}};\n}};\0",
            BACKSPACE + 8,
            ENTER + 8,
            SHIFT + 8,
        );
        if let Some(mut f) = memory()
            && f.write_all(map.as_bytes()).is_ok()
        {
            self.it.keymap(1, f.as_fd(), map.len() as u32);
        }
    }
    fn press(&self, key: u32, down: bool) {
        self.it.key(self.start.elapsed().as_millis() as u32, key, down as u32);
    }
    fn tap(&self, key: u32) {
        self.press(key, true);
        self.press(key, false);
        let _ = self.wayland.flush();
        std::thread::sleep(Duration::from_micros(600));
    }
}

/// A file with no name, in memory.
fn memory() -> Option<std::fs::File> {
    use std::os::fd::FromRawFd;
    // SAFETY: a plain call, and the number is ours
    let fd = unsafe { libc::memfd_create(c"kolmus".as_ptr(), libc::MFD_CLOEXEC) };
    (fd >= 0).then(|| unsafe { std::fs::File::from_raw_fd(fd) })
}

/// The key goes to the program in front first, and then what takes it back.
const SOON: Duration = Duration::from_millis(40);

impl Hands for Keyboard {
    fn undo(&self, letter: bool) -> bool {
        if letter {
            std::thread::sleep(SOON);
            self.tap(BACKSPACE);
        }
        letter
    }
    fn front(&self) -> Option<isize> {
        self.front.as_ref().map_or(Some(0), |f| Some(f.load(Relaxed)).filter(|w| *w != 0))
    }

    fn type_text(&self, delete: usize, text: &str) {
        let mut says = self.says.lock().unwrap();
        for _ in 0..delete {
            self.tap(BACKSPACE);
        }
        let (most, text) = (letters().count(), text.chars().collect::<Vec<_>>());
        let mut rest = &text[..];
        while !rest.is_empty() {
            // as many as there are keys for, and those that are there stay, so that the keyboard is seldom set anew
            let new = |says: &[char], rest: &[char]| {
                let mut n: Vec<char> = Vec::new();
                n.extend(rest.iter().filter(|c| **c != '\n' && !says.contains(c)));
                n.sort();
                n.dedup();
                n
            };
            let mut part = rest;
            let mut add = new(&says, part);
            if says.len() + add.len() > most {
                says.clear();
                part = &rest[..rest.len().min(most)];
                add = new(&says, part);
            }
            if !add.is_empty() {
                says.extend(add);
                self.set(&says);
            }
            for c in part {
                if *c == '\n' {
                    // with Shift: a new line also where Enter alone would send the message
                    self.press(SHIFT, true);
                    self.it.modifiers(SHIFTED, 0, 0, 0);
                    self.tap(ENTER);
                    self.press(SHIFT, false);
                    self.it.modifiers(0, 0, 0, 0);
                } else if let Some(k) = says.iter().position(|s| s == c).and_then(|i| letters().nth(i)) {
                    self.tap(k);
                }
            }
            rest = &rest[part.len()..];
        }
        let _ = self.wayland.flush();
    }
}

/// On KDE: the text is put on the clipboard, and pasted.
struct Paste {
    wayland: Connection,
    keys: OrgKdeKwinFakeInput,
}

fn plasma() -> Option<&'static (Connection, OrgKdeKwinFakeInput)> {
    static IT: OnceLock<Option<(Connection, OrgKdeKwinFakeInput)>> = OnceLock::new();
    IT.get_or_init(|| {
        let (c, globals, queue, state) = start()?;
        let keys: OrgKdeKwinFakeInput = globals.bind(&queue.handle(), 4..=5, ()).ok()?;
        keys.authenticate("Kolmus".into(), "Dictation".into());
        c.flush().ok()?;
        hear(queue, state);
        Some((c, keys))
    })
    .as_ref()
}

pub fn kde() -> bool {
    plasma().is_some() || std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|d| d.contains("KDE"))
}

pub fn paste() -> Option<Box<dyn Hands>> {
    plasma().map(|(c, k)| Box::new(Paste { wayland: c.clone(), keys: k.clone() }) as Box<dyn Hands>)
}

impl Hands for Paste {
    /// Nothing is in the field yet, so after another key the text goes to where the cursor is then.
    fn undo(&self, letter: bool) -> bool {
        if letter {
            std::thread::sleep(SOON);
            self.press(&[(BACKSPACE, true), (BACKSPACE, false)]);
        }
        true
    }
    /// KDE does not tell, and a key or a click is known from kolmus-keys.
    fn front(&self) -> Option<isize> {
        Some(0)
    }
    /// The user holds the shortcut, and with it a paste would be another one. So only at the end.
    fn live(&self) -> bool {
        false
    }
    fn type_text(&self, _: usize, text: &str) {
        if text.is_empty() || !copy(text, true) {
            return;
        }
        // Shift+Insert pastes everywhere, in terminals too: there it is from the other clipboard, so the text is in both
        self.press(&[(SHIFT, true), (INSERT, true), (INSERT, false), (SHIFT, false)]);
    }
}

impl Paste {
    fn press(&self, keys: &[(u32, bool)]) {
        for (k, down) in keys {
            self.keys.keyboard_key(*k, *down as u32);
            let _ = self.wayland.flush();
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

/// Puts text on the clipboard without a window in front, where the desktop has a door for that (not GNOME).
pub fn copy(text: &str, both: bool) -> bool {
    use wl_clipboard_rs::copy::{ClipboardType, MimeType, Options, Source};
    let mut o = Options::new();
    o.clipboard(if both { ClipboardType::Both } else { ClipboardType::Regular });
    o.copy(Source::Bytes(text.as_bytes().into()), MimeType::Text).is_ok()
}
