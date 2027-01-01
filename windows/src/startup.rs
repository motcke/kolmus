//! Starting with Windows: a line in the user's own part of the registry. In a package it is a task that Windows keeps,
//! and the package's AppxManifest.xml has its name.

use crate::{package, wide};
use windows::ApplicationModel::Activation::ActivationKind;
use windows::ApplicationModel::{AppInstance, StartupTask, StartupTaskState};
use windows::Win32::Foundation::E_FAIL;
use windows::Win32::System::Registry::*;
use windows::core::{PCWSTR, Result, h, w};

const RUN: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const NAME: PCWSTR = w!("Kolmus");
/// Says nothing when it starts.
const QUIET: &str = "--quiet";

/// Asks Windows about the task, on a thread of its own: while a window answers a click that another program sent, as a
/// screen reader does, Windows refuses such calls (RPC_E_CANTCALLOUT_ININPUTSYNCCALL).
fn task(ask: impl FnOnce(StartupTask) -> Result<StartupTaskState> + Send + 'static) -> Result<StartupTaskState> {
    let call = move || ask(StartupTask::GetAsync(h!("Kolmus"))?.join()?);
    std::thread::spawn(call).join().unwrap_or_else(|_| Err(E_FAIL.into()))
}

/// Windows started it, and not the user.
pub fn quiet() -> bool {
    let kind = || AppInstance::GetActivatedEventArgs()?.Kind();
    std::env::args().any(|a| a == QUIET) || package::inside() && kind().is_ok_and(|k| k == ActivationKind::StartupTask)
}

pub fn is_on() -> bool {
    if package::inside() {
        return task(|t| t.State()).is_ok_and(|s| matches!(s, StartupTaskState::Enabled | StartupTaskState::EnabledByPolicy));
    }
    unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN, NAME, RRF_RT_REG_SZ, None, None, None) }.is_ok()
}

/// Turns it on by itself, the first time. If Windows refuses, so be it.
pub fn begin() {
    if package::inside() {
        let _ = task(|t| t.RequestEnableAsync()?.join());
    } else {
        set(true);
    }
}

pub fn set(on: bool) {
    if package::inside() {
        let asked = task(move |t| {
            if on {
                return t.RequestEnableAsync()?.join();
            }
            t.Disable()?;
            t.State()
        });
        if on && !is_on() {
            // what Windows answered, for a report: see StartupTaskState
            let why = format!("{} start with Windows: {asked:?}\n", env!("CARGO_PKG_VERSION"));
            let _ = std::fs::write(kolmus_core::prefs::folder().join("startup.txt"), why);
            // the user turned it off there, and then only the user can turn it on
            crate::app::launch("ms-settings:startupapps");
        }
        return;
    }
    unsafe {
        if on {
            let exe = std::env::current_exe().unwrap_or_default();
            let line = wide(&format!("\"{}\" {QUIET}", exe.display()));
            let _ = RegSetKeyValueW(HKEY_CURRENT_USER, RUN, NAME, REG_SZ.0, Some(line.as_ptr().cast()), line.len() as u32 * 2);
        } else {
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, NAME);
        }
    }
}
