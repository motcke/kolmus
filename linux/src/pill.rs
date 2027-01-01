//! The small dark strip at the bottom of the screen: that it listens, how loud, and what there is to say. It never takes
//! the focus, and clicks go through it. It is a window of X11 also on Wayland, where GNOME lets no other be over the rest.

use crate::x11;
use gtk4::cairo::{Context, Format, ImageSurface};
use gtk4::pango;
use kolmus_core::ui::{rtl, t};
use kolmus_core::{dictation::Show, mic};
use std::f64::consts::PI;
use x11rb::connection::{Connection, RequestConnection};
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::shape::{ConnectionExt as _, SK, SO};
use x11rb::protocol::xproto::*;
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

type Color = [f64; 3];
const INK: Color = [29.0, 26.0, 19.0];
const SUN: Color = [255.0, 207.0, 51.0];
const RED: Color = [255.0, 90.0, 77.0];
const WHITE: Color = [255.0, 255.0, 255.0];
const BARS: usize = 36;
/// From one line of the wave to the next.
const STEP: f64 = 3.2;
const HIGH: f64 = 30.0;
/// Milliseconds between ticks.
pub const TICK: u32 = 33;

/// The end of a long text, from the start of a word.
fn tail(t: &str, most: usize) -> String {
    let t = t.replace('\n', " ");
    let skip = t.chars().count().saturating_sub(most);
    if skip == 0 {
        return t;
    }
    let end: String = t.chars().skip(skip).collect();
    format!("…{}", end.split_once(' ').map_or(end.as_str(), |(_, e)| e))
}

fn bar(c: &Context, [x0, y0, x1, y1]: [f64; 4], r: f64, color: Color, a: f64) {
    c.set_source_rgba(color[0] / 255.0, color[1] / 255.0, color[2] / 255.0, a);
    c.new_sub_path();
    c.arc(x1 - r, y0 + r, r, -PI / 2.0, 0.0);
    c.arc(x1 - r, y1 - r, r, 0.0, PI / 2.0);
    c.arc(x0 + r, y1 - r, r, PI / 2.0, PI);
    c.arc(x0 + r, y0 + r, r, PI, PI * 1.5);
    c.close_path();
    let _ = c.fill();
}

fn words(c: &Context, text: &str) -> (pango::Layout, f64, f64) {
    let l = pangocairo::functions::create_layout(c);
    let mut f = pango::FontDescription::from_string("sans-serif 600");
    f.set_absolute_size(13.5 * pango::SCALE as f64);
    l.set_font_description(Some(&f));
    l.set_auto_dir(false);
    l.context().set_base_dir(if rtl() { pango::Direction::Rtl } else { pango::Direction::Ltr });
    l.context_changed();
    l.set_single_paragraph_mode(true);
    l.set_text(text);
    let (w, h) = l.size();
    let one = pango::SCALE as f64;
    (l, w as f64 / one, h as f64 / one)
}

pub struct Look {
    show: Show,
    wave: [f64; BARS],
    ticks: u32,
}

impl Look {
    fn text(&self) -> String {
        match &self.show {
            Show::Listen { text, .. } if !text.is_empty() => tail(text, 64),
            Show::Listen { free: true, .. } => t("strip.free").into(),
            Show::Listen { tell: true, .. } => t("strip.space").into(),
            Show::Note(t) => t.clone(),
            _ => String::new(),
        }
    }

    fn width(&self, c: &Context) -> f64 {
        let t = self.text();
        let text = if t.is_empty() { 0.0 } else { words(c, &t).1.ceil() + 16.0 };
        text + if matches!(self.show, Show::Listen { .. }) { BARS as f64 * STEP + 48.0 } else if t.is_empty() { 80.0 } else { 24.0 }
    }

    fn draw(&self, c: &Context, w: f64) {
        let h = HIGH;
        // places are counted from the right, and are turned over when the interface runs from the left
        let bar = |x0: f64, y0, x1: f64, y1, r, color, a| bar(c, if rtl() { [x0, y0, x1, y1] } else { [w - x1, y0, w - x0, y1] }, r, color, a);
        bar(0.0, 0.0, w, h, h / 2.0, INK, 0.95);
        let mut right = w - 16.0;
        if let Show::Listen { free, .. } = self.show {
            let r = 4.5;
            bar(right - 2.0 * r, h / 2.0 - r, right, h / 2.0 + r, r, if free { SUN } else { RED }, 1.0);
            right -= 2.0 * r + 9.0;
            for v in self.wave.iter().rev() {
                let tall = 1.3 + v * 8.7;
                bar(right - 1.6, h / 2.0 - tall, right, h / 2.0 + tall, 0.8, WHITE, 1.0);
                right -= STEP;
            }
            right -= 6.0;
        }
        if self.show == Show::Busy {
            for i in 0..3 {
                let t = (self.ticks as f64 * 0.25 - i as f64 * 0.8).sin() * 0.5 + 0.5;
                let (x, r) = (w / 2.0 + (1 - i) as f64 * 14.0, 4.0);
                bar(x - r, h / 2.0 - r, x + r, h / 2.0 + r, r, SUN, 0.35 + 0.65 * t);
            }
        }
        let t = self.text();
        if !t.is_empty() {
            let (l, tw, th) = words(c, &t);
            c.set_source_rgb(1.0, 1.0, 1.0);
            c.move_to(if rtl() { right - tw } else { w - right }, (h - th) / 2.0);
            pangocairo::functions::show_layout(c, &l);
        }
    }
}

/// The window. There is none when the desktop has no X11 at all.
struct Strip {
    x: RustConnection,
    root: Window,
    window: Window,
    gc: Gcontext,
    scale: f64,
    area: Atom,
    active: Atom,
    /// For measuring, before its size is known.
    small: Context,
    shown: bool,
    place: [i32; 4],
}

impl Strip {
    fn new() -> Option<Strip> {
        let (x, n) = x11rb::connect(None).ok()?;
        let screen = x.setup().roots[n].clone();
        // with a channel for how much is seen through, when there is such a kind
        let clear = screen.allowed_depths.iter().find(|d| d.depth == 32).and_then(|d| d.visuals.iter().find(|v| v.class == VisualClass::TRUE_COLOR)).map(|v| v.visual_id)?;
        let (window, colors, gc) = (x.generate_id().ok()?, x.generate_id().ok()?, x.generate_id().ok()?);
        x.create_colormap(ColormapAlloc::NONE, colors, screen.root, clear).ok()?;
        let how = CreateWindowAux::new().override_redirect(1).colormap(colors).border_pixel(0).background_pixel(0);
        x.create_window(32, window, screen.root, 0, 0, 80, HIGH as u16, 0, WindowClass::INPUT_OUTPUT, clear, &how).ok()?.check().ok()?;
        x.create_gc(gc, window, &CreateGCAux::new()).ok()?;
        x.shape_rectangles(SO::SET, SK::INPUT, ClipOrdering::UNSORTED, window, 0, 0, &[]).ok()?; // clicks go through
        let atom = |s: &str| Some(x.intern_atom(false, s.as_bytes()).ok()?.reply().ok()?.atom);
        x.change_property32(PropMode::REPLACE, window, atom("_NET_WM_WINDOW_TYPE")?, AtomEnum::ATOM, &[atom("_NET_WM_WINDOW_TYPE_NOTIFICATION")?]).ok()?;
        x.change_property8(PropMode::REPLACE, window, AtomEnum::WM_NAME, AtomEnum::STRING, b"Kolmus strip").ok()?;
        let dpi = x11rb::resource_manager::new_from_default(&x).ok().and_then(|r| r.get_value::<f64>("Xft.dpi", "").ok().flatten());
        let scale = dpi.map_or(1.0, |d| d / 96.0).clamp(1.0, 4.0);
        let (area, active) = (atom("_NET_WORKAREA")?, atom("_NET_ACTIVE_WINDOW")?);
        let small = Context::new(ImageSurface::create(Format::ARgb32, 1, 1).ok()?).ok()?;
        Some(Strip { root: screen.root, window, gc, scale, area, active, small, shown: false, place: [0; 4], x })
    }

    /// At the bottom of the screen that has the window in front: x and y of its middle, and how wide it is.
    fn middle(&self) -> Option<[i32; 3]> {
        let mut all = self.x.randr_get_monitors(self.root, true).ok()?.reply().ok()?.monitors;
        let at = x11::front(&self.x, self.root, self.active).and_then(|w| {
            let g = self.x.get_geometry(w).ok()?.reply().ok()?;
            let p = self.x.translate_coordinates(w, self.root, g.width as i16 / 2, g.height as i16 / 2).ok()?.reply().ok()?;
            Some((p.dst_x, p.dst_y))
        });
        all.sort_by_key(|m| !m.primary);
        let inside = |m: &&x11rb::protocol::randr::MonitorInfo| at.is_some_and(|(x, y)| (m.x..m.x + m.width as i16).contains(&x) && (m.y..m.y + m.height as i16).contains(&y));
        let m = all.iter().find(inside).or(all.first())?;
        let (top, mut bottom) = (m.y as i32, m.y as i32 + m.height as i32);
        // above a panel that is there
        let area = self.x.get_property(false, self.root, self.area, AtomEnum::CARDINAL, 0, 4).ok()?.reply().ok()?;
        if let Some([_, y, _, h]) = area.value32().and_then(|v| <[u32; 4]>::try_from(v.collect::<Vec<_>>()).ok()) {
            let end = (y + h) as i32;
            if end > top + m.height as i32 / 2 && end < bottom {
                bottom = end;
            }
        }
        Some([m.x as i32 + m.width as i32 / 2, bottom, m.width as i32])
    }

    fn draw(&mut self, look: &Look, place: bool) -> Option<()> {
        if place || !self.shown {
            let [x, bottom, wide] = self.middle()?;
            let w = ((look.width(&self.small) * self.scale).ceil() as i32).min(wide - 40).max(1);
            let h = (HIGH * self.scale).round() as i32;
            self.place = [x - w / 2, bottom - h - (24.0 * self.scale) as i32, w, h];
            let [x, y, w, h] = self.place;
            self.x.configure_window(self.window, &ConfigureWindowAux::new().x(x).y(y).width(w as u32).height(h as u32).stack_mode(StackMode::ABOVE)).ok()?;
        }
        let [_, _, w, h] = self.place;
        let mut s = ImageSurface::create(Format::ARgb32, w, h).ok()?;
        {
            let c = Context::new(&s).ok()?;
            c.scale(self.scale, self.scale);
            look.draw(&c, w as f64 / self.scale);
        }
        s.flush();
        if !self.shown {
            self.x.map_window(self.window).ok()?;
            self.shown = true;
        }
        let row = s.stride() as usize;
        let data = s.data().ok()?;
        // as many rows at a time as X11 takes
        let most = (self.x.maximum_request_bytes() - 64) / row;
        for (i, part) in data.chunks(most.max(1) * row).enumerate() {
            let y = (i * most.max(1)) as i16;
            self.x.put_image(ImageFormat::Z_PIXMAP, self.window, self.gc, w as u16, (part.len() / row) as u16, 0, y, 0, 32, part).ok()?;
        }
        self.x.flush().ok()
    }

    fn hide(&mut self) {
        self.shown = false;
        let _ = self.x.unmap_window(self.window);
        let _ = self.x.flush();
    }
}

pub struct Pill {
    strip: Option<Strip>,
    look: Look,
    left: u32, // ticks until a note goes away
}

impl Pill {
    pub fn new() -> Pill {
        Pill { strip: Strip::new(), look: Look { show: Show::Nothing, wave: [0.0; BARS], ticks: 0 }, left: 0 }
    }

    /// True while tick() is needed.
    pub fn show(&mut self, s: Show) -> bool {
        if let Show::Note(t) = &s {
            self.left = 60 + t.chars().count() as u32 * 2;
        }
        if matches!(s, Show::Listen { .. }) && !matches!(self.look.show, Show::Listen { .. }) {
            self.look.wave = [0.0; BARS];
        }
        self.look.show = s;
        let nothing = self.look.show == Show::Nothing;
        match &mut self.strip {
            Some(s) if nothing => s.hide(),
            Some(s) => drop(s.draw(&self.look, true)),
            None => {}
        }
        !nothing
    }

    pub fn tick(&mut self) -> bool {
        let l = &mut self.look;
        l.ticks = l.ticks.wrapping_add(1);
        match &l.show {
            Show::Nothing => return false,
            Show::Note(_) => {
                self.left = self.left.saturating_sub(1);
                if self.left == 0 {
                    return self.show(Show::Nothing);
                }
            }
            Show::Listen { .. } if l.ticks % 2 == 0 => {
                l.wave.rotate_left(1);
                l.wave[BARS - 1] = mic::level() as f64;
            }
            _ => {}
        }
        if let Some(s) = &mut self.strip {
            s.draw(&self.look, false);
        }
        true
    }
}
