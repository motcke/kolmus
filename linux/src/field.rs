//! What is around the cursor, as the accessibility of Linux (AT-SPI) tells it. Programs tell it when the keyboard moves from
//! one thing to another, so Kolmus listens to that and remembers the last. Many tell nothing.

use gtk4::gio::{BusType, Cancellable, DBusCallFlags, DBusConnection, DBusConnectionFlags, DBusSignalFlags, bus_get_sync};
use gtk4::glib::{self, Variant, prelude::*};
use kolmus_core::dictation::Field;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Mutex, OnceLock};

const ACCESSIBLE: &str = "org.a11y.atspi.Accessible";
const TEXT: &str = "org.a11y.atspi.Text";
const EDITABLE: u32 = 7;
/// The role of a field for a password.
const PASSWORD: u32 = 40;
/// Where letters are commands: buttons and things to mark, pictures, links, lists, menus, tabs, tables, trees, and pages.
const COMMANDS: [u32; 24] = [7, 8, 26, 27, 31, 32, 33, 34, 35, 37, 38, 43, 44, 45, 55, 56, 62, 63, 65, 66, 82, 88, 91, 95];

static BUS: OnceLock<DBusConnection> = OnceLock::new();
/// The program and the thing in it that has the keyboard.
static FOCUS: Mutex<Option<(String, String)>> = Mutex::new(None);

pub fn listen() {
    std::thread::spawn(|| {
        let run = glib::MainLoop::new(Some(&glib::MainContext::new()), false);
        let _ = run.context().with_thread_default(|| {
            let c = connect()?;
            let c = BUS.get_or_init(|| c);
            #[allow(deprecated)] // the new way ends with the value it returns, and this is for good
            c.signal_subscribe(None, Some("org.a11y.atspi.Event.Object"), Some("StateChanged"), None, Some("focused"), DBusSignalFlags::NONE, |_, sender, path, _, _, v| {
                let on = v.try_child_value(1).and_then(|o| o.get::<i32>()) == Some(1);
                let it = (sender.to_string(), path.to_string());
                let mut focus = FOCUS.lock().unwrap();
                if on {
                    *focus = Some(it);
                } else if *focus == Some(it) {
                    *focus = None;
                }
            });
            let at = ("org.a11y.atspi.Registry", "/org/a11y/atspi/registry");
            let what = "object:state-changed:focused";
            // older ones take only the name
            let r = call(c, at, at.0, "RegisterEvent", &(what, Vec::<String>::new(), "").to_variant());
            r.or_else(|| call(c, at, at.0, "RegisterEvent", &(what,).to_variant()))?;
            run.run();
            Some(())
        });
    });
}

fn connect() -> Option<DBusConnection> {
    let session = bus_get_sync(BusType::Session, Cancellable::NONE).ok()?;
    let address = call(&session, ("org.a11y.Bus", "/org/a11y/bus"), "org.a11y.Bus", "GetAddress", &().to_variant())?.child_value(0).get::<String>()?;
    DBusConnection::for_address_sync(&address, DBusConnectionFlags::AUTHENTICATION_CLIENT | DBusConnectionFlags::MESSAGE_BUS_CONNECTION, None, Cancellable::NONE).ok()
}

fn call(c: &DBusConnection, (name, path): (&str, &str), interface: &str, method: &str, with: &Variant) -> Option<Variant> {
    c.call_sync(Some(name), path, interface, method, Some(with), None, DBusCallFlags::NONE, 250, Cancellable::NONE).ok()
}

/// Asks on another thread, since the program in front may take its time to answer.
pub fn look() -> Receiver<Field> {
    let (tell, answer) = channel();
    std::thread::spawn(move || {
        let _ = tell.send(ask().unwrap_or_default());
    });
    answer
}

fn ask() -> Option<Field> {
    let (name, path) = FOCUS.lock().unwrap().clone()?;
    let (c, at) = (BUS.get()?, (name.as_str(), path.as_str()));
    let role = call(c, at, ACCESSIBLE, "GetRole", &().to_variant())?.child_value(0).get::<u32>()?;
    let states = call(c, at, ACCESSIBLE, "GetState", &().to_variant())?.child_value(0).get::<Vec<u32>>()?;
    let editable = states.first().is_some_and(|s| s >> EDITABLE & 1 == 1);
    Some(Field { takes_text: editable || !COMMANDS.contains(&role), before: before(c, at).filter(|_| editable), secret: role == PASSWORD })
}

fn before(c: &DBusConnection, at: (&str, &str)) -> Option<Option<char>> {
    let caret = call(c, at, "org.freedesktop.DBus.Properties", "Get", &(TEXT, "CaretOffset").to_variant())?.child_value(0).as_variant()?.get::<i32>()?;
    if caret <= 0 {
        return (caret == 0).then_some(None);
    }
    call(c, at, TEXT, "GetText", &(caret - 1, caret).to_variant())?.child_value(0).get::<String>()?.chars().next().map(Some)
}
