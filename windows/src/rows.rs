//! The languages in the settings are put in order by dragging. Each is two controls, its mark and a handle; the handle
//! follows the mouse with the mark beside it, and the other languages make room. With the keyboard: up and down.

use crate::settings::{self, GRAY, HALF, HANDLE, LANGUAGE, ROWS, item, px};
use kolmus_core::drag::{place, shift};
use std::cell::RefCell;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetFocus, ReleaseCapture, SetCapture, SetFocus, VIRTUAL_KEY, VK_DOWN, VK_ESCAPE, VK_UP};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

pub const CLASS: PCWSTR = w!("KolmusHandle");
pub const TIMER: usize = 2;
const PALE: COLORREF = COLORREF(0x00A8_EAFF);

struct Drag {
    /// The place of the controls that show what is dragged, and where it would go now.
    at: usize,
    to: usize,
    /// Of the mouse, when it began.
    start: i32,
    /// How far each language is from its place, in pixels.
    off: Vec<f64>,
    /// The button is still down. When not, all go to their places.
    held: bool,
    /// What the dragged one comes after, when it is not above the others.
    before: HWND,
}

thread_local! {
    static DRAG: RefCell<Option<Drag>> = const { RefCell::new(None) };
}

pub fn register() {
    unsafe {
        let class = WNDCLASSW {
            lpfnWndProc: Some(events),
            hInstance: GetModuleHandleW(None).unwrap_or_default().into(),
            hCursor: LoadCursorW(None, IDC_SIZENS).unwrap_or_default(),
            lpszClassName: CLASS,
            ..Default::default()
        };
        RegisterClassW(&class);
    }
}

/// Whether this control is of the language that is dragged now, and the color behind it.
pub fn dragged(id: usize) -> bool {
    DRAG.with_borrow(|d| d.as_ref().is_some_and(|d| id / 10 == LANGUAGE / 10 + d.at))
}
pub fn color(dc: HDC) -> HGDIOBJ {
    unsafe {
        SetBkColor(dc, PALE);
        SetDCBrushColor(dc, PALE);
        GetStockObject(DC_BRUSH)
    }
}

/// The controls are going away.
pub fn forget(window: HWND) {
    if DRAG.take().is_some() {
        let _ = unsafe { KillTimer(Some(window), TIMER) };
    }
}

fn both(window: HWND, i: usize) -> [HWND; 2] {
    [0, 1].map(|part| item(window, LANGUAGE + 10 * i + part))
}

fn height(window: HWND) -> f64 {
    settings::places().row as f64 * unsafe { GetDpiForWindow(window) } as f64 / 96.0
}

/// Puts a language so far from its place.
fn put(window: HWND, i: usize, off: f64) {
    let dpi = unsafe { GetDpiForWindow(window) };
    let y = px(ROWS[1] + i as i32 * settings::places().row, dpi) + off.round() as i32;
    for (c, x) in both(window, i).into_iter().zip([ROWS[0], ROWS[0] + HALF - HANDLE]) {
        let _ = unsafe { SetWindowPos(c, None, px(x, dpi), y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE) };
    }
}

/// Above the others, or back after `before`: Tab goes by the same order.
fn lay(window: HWND, i: usize, before: Option<HWND>) {
    let [mark, handle] = both(window, i);
    for (c, after) in [(mark, before.unwrap_or(HWND_TOP)), (handle, before.map_or(HWND_TOP, |_| mark))] {
        unsafe {
            let _ = SetWindowPos(c, Some(after), 0, 0, 0, 0, SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE);
            let _ = InvalidateRect(Some(c), None, true);
        }
    }
}

/// Where it was at this message, and not where it is by now.
fn mouse() -> i32 {
    (unsafe { GetMessagePos() } >> 16) as i16 as i32
}

fn start(window: HWND, at: usize, count: usize) {
    end(window); // the last one may still be on its way
    let before = unsafe { GetWindow(both(window, at)[0], GW_HWNDPREV) }.unwrap_or_default();
    DRAG.set(Some(Drag { at, to: at, start: mouse(), off: vec![0.0; count], held: true, before }));
    lay(window, at, None);
    unsafe { SetTimer(Some(window), TIMER, 15, None) };
}

fn held() -> bool {
    DRAG.with_borrow(|d| d.as_ref().is_some_and(|d| d.held))
}

fn follow(window: HWND) {
    let high = height(window);
    let now = DRAG.with_borrow_mut(|d| {
        d.as_mut().filter(|d| d.held).map(|d| {
            let last = (d.off.len() - 1 - d.at) as f64;
            let by = ((mouse() - d.start) as f64).clamp(-(d.at as f64) * high, last * high);
            d.to = place(d.at, d.off.len(), by / high);
            d.off[d.at] = by;
            (d.at, by)
        })
    });
    if let Some((i, by)) = now {
        put(window, i, by);
    }
}

/// The ones that are not in their places come nearer.
pub fn tick(window: HWND) {
    let high = height(window);
    let Some((moved, over)) = DRAG.with_borrow_mut(|d| {
        d.as_mut().map(|d| {
            let mut moved = Vec::new();
            for i in (0..d.off.len()).filter(|i| !d.held || *i != d.at) {
                let goal = if d.held { shift(d.at, d.to, i) * high } else { 0.0 };
                let rest = goal - d.off[i];
                if rest != 0.0 {
                    d.off[i] = if rest.abs() < 1.0 { goal } else { d.off[i] + rest * 0.35 };
                    moved.push((i, d.off[i]));
                }
            }
            (moved, !d.held && d.off.iter().all(|o| *o == 0.0))
        })
    }) else { return };
    for (i, off) in moved {
        put(window, i, off);
    }
    if over {
        end(window);
    }
}

/// The button went up, or it is taken back. The language is saved in its new place at once, and the controls there show
/// it, from where it is now.
fn release(window: HWND, keep: bool) {
    let high = height(window);
    let Some((from, to, before)) = DRAG.with_borrow_mut(|d| {
        let d = d.as_mut().filter(|d| d.held)?;
        d.held = false;
        let (from, to) = (d.at, if keep { d.to } else { d.at });
        let mut order: Vec<usize> = (0..d.off.len()).collect();
        let l = order.remove(from);
        order.insert(to, l);
        d.off = order.iter().enumerate().map(|(now, was)| (*was as f64 - now as f64) * high + d.off[*was]).collect();
        d.at = to;
        Some((from, to, d.before))
    }) else { return };
    if from == to {
        return;
    }
    lay(window, from, Some(before));
    let before = unsafe { GetWindow(both(window, to)[0], GW_HWNDPREV) }.unwrap_or_default();
    lay(window, to, None);
    let off = DRAG.with_borrow_mut(|d| {
        d.as_mut().map_or(Vec::new(), |d| {
            d.before = before;
            d.off.clone()
        })
    });
    settings::moved(window, from, to);
    for (i, off) in off.into_iter().enumerate() {
        put(window, i, off);
    }
    let _ = unsafe { SetFocus(Some(both(window, to)[1])) };
}

fn end(window: HWND) {
    let Some(d) = DRAG.take() else { return };
    let _ = unsafe { KillTimer(Some(window), TIMER) };
    lay(window, d.at, Some(d.before));
    for i in 0..d.off.len() {
        put(window, i, 0.0);
    }
}

fn paint(handle: HWND, id: usize) {
    unsafe {
        let mut ps = PAINTSTRUCT::default();
        let dc = BeginPaint(handle, &mut ps);
        let dpi = GetDpiForWindow(handle);
        let mut r = RECT::default();
        let _ = GetClientRect(handle, &mut r);
        FillRect(dc, &r, if dragged(id) { HBRUSH(color(dc).0) } else { GetSysColorBrush(COLOR_WINDOW) });
        let (w, h, apart) = (px(16, dpi), px(2, dpi), px(5, dpi));
        let (x, y) = ((r.right - w) / 2, (r.bottom - h) / 2);
        let gray = CreateSolidBrush(GRAY);
        for i in -1..=1 {
            FillRect(dc, &RECT { left: x, top: y + i * apart, right: x + w, bottom: y + i * apart + h }, gray);
        }
        let _ = DeleteObject(gray.into());
        // only once the keyboard is in use, as the other controls do
        if GetFocus() == handle && SendMessageW(handle, WM_QUERYUISTATE, None, None).0 as u32 & UISF_HIDEFOCUS == 0 {
            let _ = DrawFocusRect(dc, &r);
        }
        let _ = EndPaint(handle, &ps);
    }
}

extern "system" fn events(handle: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let window = unsafe { GetParent(handle) }.unwrap_or_default();
    let id = unsafe { GetDlgCtrlID(handle) } as usize;
    let at = id.saturating_sub(LANGUAGE) / 10;
    let count = || crate::with(|a| a.prefs.order.len());
    match message {
        WM_PAINT => paint(handle, id),
        WM_ERASEBKGND => return LRESULT(1),
        WM_SETFOCUS | WM_KILLFOCUS | WM_UPDATEUISTATE => unsafe {
            let _ = InvalidateRect(Some(handle), None, false);
            return DefWindowProcW(handle, message, w, l);
        },
        WM_GETDLGCODE => return LRESULT(if held() { DLGC_WANTALLKEYS } else { DLGC_WANTARROWS } as isize),
        WM_LBUTTONDOWN => unsafe {
            let _ = SetFocus(Some(handle));
            start(window, at, count());
            SetCapture(handle);
        },
        WM_MOUSEMOVE => follow(window),
        WM_LBUTTONUP => {
            follow(window);
            release(window, true);
            let _ = unsafe { ReleaseCapture() };
        }
        WM_CAPTURECHANGED => release(window, false),
        WM_KEYDOWN => match VIRTUAL_KEY(w.0 as u16) {
            VK_ESCAPE if held() => {
                let _ = unsafe { ReleaseCapture() };
            }
            k @ (VK_UP | VK_DOWN) if !held() => {
                if let Some(to) = at.checked_add_signed(if k == VK_UP { -1 } else { 1 }).filter(|t| *t < count()) {
                    end(window);
                    settings::moved(window, at, to);
                    let _ = unsafe { SetFocus(Some(both(window, to)[1])) };
                }
            }
            _ => {}
        },
        _ => return unsafe { DefWindowProcW(handle, message, w, l) },
    }
    LRESULT(0)
}
