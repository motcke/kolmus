//! The microphones, as PulseAudio has them, or PipeWire in its place. Either brings the sound to 16 kHz by itself.

use kolmus_core::mic::{Device, FRAME, Source, System};
use kolmus_core::speech::RATE;
use kolmus_core::ui::{fill, t};
use libpulse_binding::callbacks::ListResult;
use libpulse_binding::context::{Context, FlagSet, State};
use libpulse_binding::def::BufferAttr;
use libpulse_binding::mainloop::standard::{IterateResult, Mainloop};
use libpulse_binding::operation::State as Ran;
use libpulse_binding::sample::{Format, Spec};
use libpulse_binding::stream::Direction;
use libpulse_simple_binding::Simple;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

#[cfg(not(feature = "tape"))]
pub const SYSTEM: System = REAL;
#[cfg(feature = "tape")]
pub const SYSTEM: System = kolmus_core::mic::tape::SYSTEM;
#[cfg_attr(feature = "tape", allow(dead_code))]
const REAL: System = System { list, default, open };

/// All that are connected, and the name of the one that the system is set to.
fn ask() -> Option<(Vec<Device>, Option<String>)> {
    let mut run = Mainloop::new()?;
    let mut c = Context::new(&run, "Kolmus")?;
    c.connect(None, FlagSet::NOAUTOSPAWN, None).ok()?;
    let mut turn = || matches!(run.iterate(true), IterateResult::Success(_));
    loop {
        match c.get_state() {
            State::Ready => break,
            State::Failed | State::Terminated => return None,
            _ if !turn() => return None,
            _ => {}
        }
    }
    let (all, default) = (Rc::new(RefCell::new(Vec::new())), Rc::new(RefCell::new(None)));
    let (to, name) = (all.clone(), default.clone());
    let list = c.introspect().get_source_info_list(move |r| {
        // what comes out of the loudspeakers is a source too
        if let ListResult::Item(s) = r
            && s.monitor_of_sink.is_none()
            && let Some(id) = &s.name
        {
            to.borrow_mut().push(Device { id: id.to_string(), name: s.description.as_ref().unwrap_or(id).to_string() });
        }
    });
    let server = c.introspect().get_server_info(move |i| *name.borrow_mut() = i.default_source_name.as_ref().map(|n| n.to_string()));
    while list.get_state() == Ran::Running || server.get_state() == Ran::Running {
        if !turn() {
            return None;
        }
    }
    c.disconnect();
    Some((all.take(), default.take()))
}

fn list() -> Vec<Device> {
    ask().map_or(Vec::new(), |a| a.0)
}

fn default() -> Option<Device> {
    let (all, name) = ask()?;
    all.into_iter().find(|d| Some(&d.id) == name.as_ref())
}

/// Sound comes through a thread: reading it waits for good when the microphone is unplugged.
struct Heard(Receiver<Result<Vec<i16>, String>>);

fn open(id: Option<&str>) -> Result<Box<dyn Source>, String> {
    let spec = Spec { format: Format::S16NE, channels: 1, rate: RATE as u32 };
    let few = BufferAttr { maxlength: u32::MAX, tlength: u32::MAX, prebuf: u32::MAX, minreq: u32::MAX, fragsize: FRAME as u32 * 2 };
    let why = |e: libpulse_binding::error::PAErr| fill("linux.microphone.failed", &[("why", &e.to_string().unwrap_or_default())]);
    let s = Simple::new(None, "Kolmus", Direction::Record, id, "Dictation", &spec, None, Some(&few)).map_err(why)?;
    let (tell, heard) = channel();
    std::thread::spawn(move || {
        let mut b = [0u8; FRAME * 2];
        loop {
            let r = s.read(&mut b).map(|_| b.chunks_exact(2).map(|s| i16::from_ne_bytes([s[0], s[1]])).collect()).map_err(why);
            let over = r.is_err();
            if tell.send(r).is_err() || over {
                return;
            }
        }
    });
    Ok(Box::new(Heard(heard)))
}

impl Source for Heard {
    fn read(&mut self) -> Result<Vec<i16>, String> {
        self.0.recv_timeout(Duration::from_secs(3)).map_err(|_| t("microphone.stopped").to_string())?
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What there is depends on the computer, so this mostly tells.
    #[test]
    fn microphones() {
        println!("microphones: {:?}, the system's: {:?}", list(), default());
        for d in list() {
            assert!(!d.name.is_empty() && !d.id.is_empty(), "{d:?}");
            let r = open(Some(&d.id)).and_then(|mut m| m.read()).map(|p| p.len());
            println!("  {}: {r:?}", d.name);
            assert_eq!(r, Ok(FRAME));
        }
    }
}
