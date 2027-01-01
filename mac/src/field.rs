//! What is around the cursor, as macOS' accessibility tells it.

use kolmus_core::dictation::Field;
use objc2_app_kit::NSWorkspace;
use objc2_application_services::{AXError, AXUIElement, AXValue, AXValueType};
use objc2_core_foundation::{CFBoolean, CFRange, CFRetained, CFString, CFType};
use std::ptr::{NonNull, null};
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

/// Where letters are commands.
const COMMANDS: [&str; 16] = [
    "AXButton", "AXCheckBox", "AXImage", "AXIncrementor", "AXLink", "AXList", "AXMenu", "AXMenuBar", "AXMenuItem", "AXOutline", "AXPopUpButton", "AXRadioButton", "AXRow", "AXTabGroup", "AXToolbar",
    "AXWebArea",
];

/// Asks on another thread, since the program in front may take its time to answer.
pub fn look() -> Receiver<Field> {
    let (tell, answer) = channel();
    let front = NSWorkspace::sharedWorkspace().frontmostApplication().map(|a| a.processIdentifier());
    std::thread::spawn(move || {
        if let Some(p) = front {
            wake(p);
        }
        let mut f = ask();
        // a browser starts to tell about its pages only once it is asked, and at first says there is no field
        for _ in 0..4 {
            if f.is_some_and(|f| f.takes_text) {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
            f = ask();
        }
        let _ = tell.send(f.unwrap_or_default());
    });
    answer
}

/// Browsers, and programs made of one, tell nothing about their pages until someone seems to need it: Chrome once it is
/// asked what it is, Electron programs once this is set. To others it means nothing.
fn wake(process: i32) {
    let app = unsafe { AXUIElement::new_application(process) };
    unsafe { app.set_messaging_timeout(0.3) };
    get(&app, "AXRole");
    if get(&app, "AXFocusedUIElement").is_none() {
        unsafe { app.set_attribute_value(&CFString::from_str("AXManualAccessibility"), CFBoolean::new(true)) };
    }
}

pub fn get(e: &AXUIElement, what: &str) -> Option<CFRetained<CFType>> {
    let mut v: *const CFType = null();
    let r = unsafe { e.copy_attribute_value(&CFString::from_str(what), NonNull::from(&mut v)) };
    // SAFETY: a copy is ours to release
    (r == AXError::Success).then(|| NonNull::new(v.cast_mut())).flatten().map(|v| unsafe { CFRetained::from_raw(v) })
}

fn ask() -> Option<Field> {
    let system = unsafe { AXUIElement::new_system_wide() };
    unsafe { system.set_messaging_timeout(0.3) };
    let e = get(&system, "AXFocusedUIElement")?.downcast::<AXUIElement>().ok()?;
    let role = get(&e, "AXRole").and_then(|r| r.downcast::<CFString>().ok()).map(|r| r.to_string()).unwrap_or_default();
    let range = get(&e, "AXSelectedTextRange").and_then(|r| r.downcast::<AXValue>().ok());
    let writable = range.is_some() && role != "AXWebArea";
    let secret = get(&e, "AXSubrole").and_then(|r| r.downcast::<CFString>().ok()).is_some_and(|r| r.to_string() == "AXSecureTextField");
    Some(Field { takes_text: writable || !COMMANDS.contains(&role.as_str()), before: range.and_then(|r| before(&e, &r)), secret })
}

fn before(e: &AXUIElement, selected: &AXValue) -> Option<Option<char>> {
    let mut r = CFRange { location: 0, length: 0 };
    if !unsafe { selected.value(AXValueType::CFRange, NonNull::from(&mut r).cast()) } {
        return None;
    }
    if r.location <= 0 {
        return (r.location == 0).then_some(None);
    }
    let mut one = CFRange { location: r.location - 1, length: 1 };
    let one = unsafe { AXValue::new(AXValueType::CFRange, NonNull::from(&mut one).cast()) }?;
    let mut v: *const CFType = null();
    let r = unsafe { e.copy_parameterized_attribute_value(&CFString::from_str("AXStringForRange"), &one, NonNull::from(&mut v)) };
    let v = (r == AXError::Success).then(|| NonNull::new(v.cast_mut())).flatten().map(|v| unsafe { CFRetained::from_raw(v) })?;
    v.downcast::<CFString>().ok()?.to_string().chars().next().map(Some)
}
