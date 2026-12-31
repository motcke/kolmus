//! The small dark strip at the bottom of the screen: that it listens, how loud, and what there is to say. It never takes
//! the focus, and clicks go through it.

use crate::{mic, wide};
use std::sync::atomic::Ordering::Relaxed;
use windows::Win32::Foundation::{COLORREF, HWND, POINT, RECT, SIZE};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::w;

const INK: [f32; 3] = [29.0, 26.0, 19.0];
const SUN: [f32; 3] = [255.0, 207.0, 51.0];
const RED: [f32; 3] = [255.0, 90.0, 77.0];
const WHITE: [f32; 3] = [255.0, 255.0, 255.0];
const BARS: usize = 36;
/// From one line of the wave to the next.
const STEP: f32 = 3.2;
const HIGH: f32 = 30.0;

#[derive(Clone, PartialEq)]
pub enum Show {
    Nothing,
    /// Listening. `free`: without holding the keys. `tell`: that Space does it. `text`: what was heard, when it cannot
    /// go into a field.
    Listen { free: bool, tell: bool, text: String },
    Busy,
    Note(String),
}

pub struct Pill {
    window: HWND,
    show: Show,
    wave: [f32; BARS],
    ticks: u32,
    left: u32, // ticks until a note goes away
}

pub const TICK: u32 = 33; // ms

impl Pill {
    pub fn new() -> Pill {
        let style = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_TOOLWINDOW;
        let window = unsafe { CreateWindowExW(style, w!("Static"), w!("Kolmus pill"), WS_POPUP, 0, 0, 0, 0, None, None, None, None) }.unwrap_or_default();
        Pill { window, show: Show::Nothing, wave: [0.0; BARS], ticks: 0, left: 0 }
    }

    /// True while tick() is needed.
    pub fn show(&mut self, s: Show) -> bool {
        if let Show::Note(t) = &s {
            self.left = (60 + t.chars().count() as u32 * 2) * 33 / TICK;
        }
        if matches!(s, Show::Listen { .. }) && !matches!(self.show, Show::Listen { .. }) {
            self.wave = [0.0; BARS];
        }
        let was = std::mem::replace(&mut self.show, s);
        if self.show == Show::Nothing {
            let _ = unsafe { ShowWindow(self.window, SW_HIDE) };
        } else {
            self.draw();
            if was == Show::Nothing {
                let _ = unsafe { ShowWindow(self.window, SW_SHOWNOACTIVATE) };
            }
        }
        self.show != Show::Nothing
    }

    pub fn tick(&mut self) -> bool {
        self.ticks = self.ticks.wrapping_add(1);
        match &self.show {
            Show::Nothing => return false,
            Show::Note(_) => {
                self.left = self.left.saturating_sub(1);
                return self.left > 0 || self.show(Show::Nothing);
            }
            Show::Listen { .. } if self.ticks % 2 == 0 => {
                self.wave.rotate_left(1);
                self.wave[BARS - 1] = f32::from_bits(mic::LEVEL.load(Relaxed));
            }
            _ => {}
        }
        self.draw();
        true
    }

    fn draw(&self) {
        // on the screen of the window in front
        let (mut m, mut dpi, mut same) = (MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() }, 96, 0);
        unsafe {
            let screen = MonitorFromWindow(GetForegroundWindow(), MONITOR_DEFAULTTOPRIMARY);
            let _ = GetMonitorInfoW(screen, &mut m);
            let _ = GetDpiForMonitor(screen, MDT_EFFECTIVE_DPI, &mut dpi, &mut same);
        }
        let s = dpi as f32 / 96.0;
        let text = match &self.show {
            Show::Listen { text, .. } if !text.is_empty() => tail(text, 64),
            Show::Listen { free: true, .. } => "כל מקש מסיים, Esc מבטל".into(),
            Show::Listen { tell: true, .. } => "רווח: להמשיך בלי להחזיק".into(),
            Show::Note(t) => t.clone(),
            _ => String::new(),
        };
        let words = (!text.is_empty()).then(|| Words::new(&text, s, (m.rcWork.right - m.rcWork.left) as f32 - 260.0 * s));
        let bars = matches!(self.show, Show::Listen { .. });
        let wide = words.as_ref().map_or(0.0, |w| w.w as f32 / s + 16.0) + if bars { BARS as f32 * STEP + 48.0 } else if words.is_some() { 24.0 } else { 80.0 };
        let mut c = Canvas::new((wide * s).ceil() as i32, (HIGH * s).ceil() as i32);
        let (w, h) = (c.w as f32, c.h as f32);
        c.bar(0.0, 0.0, w, h, h / 2.0, INK, 0.95);
        let mut right = w - 16.0 * s;
        if let Show::Listen { free, .. } = self.show {
            let r = 4.5 * s;
            c.bar(right - 2.0 * r, h / 2.0 - r, right, h / 2.0 + r, r, if free { SUN } else { RED }, 1.0);
            right -= 2.0 * r + 9.0 * s;
            for v in self.wave.iter().rev() {
                let tall = (1.3 + v * 8.7) * s;
                c.bar(right - 1.6 * s, h / 2.0 - tall, right, h / 2.0 + tall, 0.8 * s, WHITE, 1.0);
                right -= STEP * s;
            }
            right -= 6.0 * s;
        }
        if self.show == Show::Busy {
            for i in 0..3 {
                let t = (self.ticks as f32 * 0.25 - i as f32 * 0.8).sin() * 0.5 + 0.5;
                let (x, r) = (w / 2.0 + (1 - i) as f32 * 14.0 * s, 4.0 * s);
                c.bar(x - r, h / 2.0 - r, x + r, h / 2.0 + r, r, SUN, 0.35 + 0.65 * t);
            }
        }
        if let Some(t) = &words {
            c.words(t, (right - t.w as f32) as i32, (c.h - t.h) / 2);
        }
        let at = POINT { x: (m.rcWork.left + m.rcWork.right - c.w) / 2, y: m.rcWork.bottom - c.h - (24.0 * s) as i32 };
        c.put(self.window, at);
    }
}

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

/// A picture in memory that GDI can write on. 32 bits a pixel, from the top.
struct Dib {
    dc: HDC,
    old: HGDIOBJ,
    bitmap: HBITMAP,
    bits: *mut u32,
    n: usize,
}

impl Dib {
    fn new(w: i32, h: i32) -> Dib {
        let head = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() };
        let mut bits = std::ptr::null_mut();
        unsafe {
            let dc = CreateCompatibleDC(None);
            let bitmap = CreateDIBSection(None, &BITMAPINFO { bmiHeader: head, ..Default::default() }, DIB_RGB_COLORS, &mut bits, None, 0).unwrap_or_default();
            let n = if bits.is_null() { 0 } else { (w * h) as usize };
            Dib { dc, old: SelectObject(dc, bitmap.into()), bitmap, bits: bits.cast(), n }
        }
    }
    fn pixels(&mut self) -> &mut [u32] {
        if self.n == 0 {
            return &mut [];
        }
        // SAFETY: Windows made the picture this big, and it lives as long as self
        unsafe {
            let _ = GdiFlush();
            std::slice::from_raw_parts_mut(self.bits, self.n)
        }
    }
}

impl Drop for Dib {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            let _ = DeleteObject(self.bitmap.into());
            let _ = DeleteDC(self.dc);
        }
    }
}

/// A line of text, white on black: how white is how much ink.
struct Words {
    w: i32,
    h: i32,
    ink: Vec<u32>,
}

impl Words {
    fn new(text: &str, s: f32, most: f32) -> Words {
        let mut t = wide(text);
        t.pop();
        let format = DT_SINGLELINE | DT_NOPREFIX | DT_RTLREADING;
        unsafe {
            let font = CreateFontW(-(15.0 * s) as i32, 0, 0, 0, 600, 0, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, ANTIALIASED_QUALITY, 0, w!("Segoe UI"));
            let ruler = Dib::new(1, 1);
            let old = SelectObject(ruler.dc, font.into());
            let mut r = RECT::default();
            DrawTextW(ruler.dc, &mut t, &mut r, format | DT_CALCRECT);
            SelectObject(ruler.dc, old);
            let (w, h) = ((r.right + 2).min(most as i32).max(1), r.bottom.max(1));
            let mut d = Dib::new(w, h);
            let old = SelectObject(d.dc, font.into());
            SetBkMode(d.dc, TRANSPARENT);
            SetTextColor(d.dc, COLORREF(0xFFFFFF));
            DrawTextW(d.dc, &mut t, &mut RECT { left: 0, top: 0, right: w, bottom: h }, format | DT_RIGHT | DT_END_ELLIPSIS);
            SelectObject(d.dc, old);
            let _ = DeleteObject(font.into());
            Words { w, h, ink: d.pixels().to_vec() }
        }
    }
}

struct Canvas {
    w: i32,
    h: i32,
    /// Blue, green, red, all times alpha; alpha 0 to 1.
    px: Vec<[f32; 4]>,
}

impl Canvas {
    fn new(w: i32, h: i32) -> Canvas {
        Canvas { w, h, px: vec![[0.0; 4]; (w * h) as usize] }
    }

    fn blend(&mut self, x: i32, y: i32, [r, g, b]: [f32; 3], a: f32) {
        if a > 0.0 && (0..self.w).contains(&x) && (0..self.h).contains(&y) {
            let p = &mut self.px[(y * self.w + x) as usize];
            for (p, c) in p.iter_mut().zip([b, g, r, 1.0]) {
                *p = *p * (1.0 - a) + c * a;
            }
        }
    }

    /// A box with round corners, smooth at the edges.
    #[allow(clippy::too_many_arguments)]
    fn bar(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, r: f32, color: [f32; 3], a: f32) {
        let (cx, cy, hx, hy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0, (x1 - x0) / 2.0 - r, (y1 - y0) / 2.0 - r);
        for y in y0.floor() as i32..y1.ceil() as i32 {
            for x in x0.floor() as i32..x1.ceil() as i32 {
                let (dx, dy) = ((x as f32 + 0.5 - cx).abs() - hx, (y as f32 + 0.5 - cy).abs() - hy);
                let d = dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - r;
                self.blend(x, y, color, a * (0.5 - d).clamp(0.0, 1.0));
            }
        }
    }

    fn words(&mut self, t: &Words, x0: i32, y0: i32) {
        for (i, p) in t.ink.iter().enumerate() {
            self.blend(x0 + i as i32 % t.w, y0 + i as i32 / t.w, WHITE, (p >> 8 & 255) as f32 / 255.0);
        }
    }

    fn put(&self, window: HWND, at: POINT) {
        let mut d = Dib::new(self.w, self.h);
        for (o, p) in d.pixels().iter_mut().zip(&self.px) {
            *o = u32::from_le_bytes([p[0] as u8, p[1] as u8, p[2] as u8, (p[3] * 255.0) as u8]);
        }
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
        let size = SIZE { cx: self.w, cy: self.h };
        let _ = unsafe { UpdateLayeredWindow(window, None, Some(&at), Some(&size), Some(d.dc), Some(&POINT::default()), COLORREF(0), Some(&blend), ULW_ALPHA) };
    }
}
