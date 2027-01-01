//! The list of languages in the settings. A language is dragged by the three lines at its end, and the others make room for
//! it. Esc puts it back. With the keyboard: the up and down arrows.

use crate::app::with;
use crate::settings;
use gtk4::glib::{self, Propagation};
use gtk4::prelude::*;
use gtk4::{Align, Box as Row, CheckButton, DrawingArea, EventControllerKey, Fixed, GestureDrag, Orientation, PropagationPhase, Widget, gdk};
use kolmus_core::ui::fill;
use kolmus_core::{drag, lang};
use std::cell::Cell;
use std::rc::Rc;

const HIGH: f64 = 32.0;
pub const STYLE: &str = "
.language { border-radius: 4px; }
.language.dragged { background: #ffe08a; color: #1d1a13; }
.handle { border-radius: 6px; }
.handle:hover { background: alpha(currentColor, 0.08); }
.handle:focus-visible { outline: 2px solid #e0b020; }
";

/// `focus`: the language that was just moved, which has the keyboard.
pub fn list(wide: i32, focus: Option<usize>) -> Fixed {
    let (order, on) = with(|a| (a.prefs.order.clone(), a.prefs.on.clone()));
    let count = order.len();
    let all = Fixed::builder().halign(Align::Start).build();
    all.set_size_request(wide, (HIGH * count as f64) as i32);
    let rows: Rc<Vec<Row>> = Rc::new((0..count).map(|_| Row::builder().orientation(Orientation::Horizontal).css_classes(["language"]).width_request(wide).height_request(HIGH as i32 - 2).build()).collect());
    for (i, l) in order.into_iter().enumerate() {
        let row = &rows[i];
        let c = CheckButton::builder().label(lang::name(l)).active(on.contains(&l)).hexpand(true).build();
        c.connect_toggled(move |c| settings::chosen(l, c.is_active()));
        row.append(&c);
        let handle = handle(&fill("settings.drag", &[("language", lang::name(l))]));
        row.append(&handle);
        all.put(row, 0.0, HIGH * i as f64);
        if focus == Some(i) {
            let h = handle.clone();
            glib::idle_add_local_once(move || drop(h.grab_focus()));
        }

        // where each row is, when this one is dragged so far
        let show = {
            let (all, rows) = (all.clone(), rows.clone());
            move |by: f64| {
                let to = drag::place(i, count, by / HIGH);
                for (n, r) in rows.iter().enumerate() {
                    let y = if n == i { (HIGH * i as f64 + by).clamp(0.0, HIGH * (count - 1) as f64) } else { HIGH * (n as f64 + drag::shift(i, to, n)) };
                    all.move_(r, 0.0, y);
                }
                to
            }
        };
        let dragging = Rc::new(Cell::new(false));
        let g = GestureDrag::new();
        g.set_propagation_phase(PropagationPhase::Capture);
        g.connect_drag_begin({
            let (dragging, row, all, handle) = (dragging.clone(), row.clone(), all.clone(), handle.clone());
            move |_, _, _| {
                handle.grab_focus();
                row.add_css_class("dragged");
                row.insert_before(&all, Widget::NONE); // over the others
                dragging.set(true);
            }
        });
        // the handle moves with the pointer, so how far is counted in what does not
        let start = Rc::new(Cell::new(0.0));
        let place = {
            let (all, handle) = (all.clone(), handle.clone());
            move |g: &GestureDrag| {
                let (x, y) = g.point(None)?;
                handle.translate_coordinates(&all, x, y).map(|p| p.1)
            }
        };
        g.connect_drag_update({
            let (dragging, show, start, place) = (dragging.clone(), show.clone(), start.clone(), place.clone());
            let first = Cell::new(false);
            move |g, _, moved| {
                if !dragging.get() {
                    first.set(false);
                    return;
                }
                let Some(now) = place(g) else { return };
                if !first.replace(true) {
                    start.set(now - moved);
                }
                show(now - start.get());
            }
        });
        let end = {
            let (dragging, row, show, start, place) = (dragging.clone(), row.clone(), show.clone(), start.clone(), place.clone());
            move |g: &GestureDrag| {
                row.remove_css_class("dragged");
                if !dragging.replace(false) {
                    return;
                }
                let to = place(g).filter(|_| start.get() != 0.0).map_or(i, |now| show(now - start.get()));
                if to == i { drop(show(0.0)) } else { settings::moved(i, to) }
            }
        };
        g.connect_drag_end(move |g, _, _| end(g));
        handle.add_controller(g);

        let k = EventControllerKey::new();
        k.connect_key_pressed(move |_, key, _, _| {
            let to = match key {
                gdk::Key::Up => i.checked_sub(1),
                gdk::Key::Down => Some(i + 1).filter(|n| *n < count),
                gdk::Key::Escape if dragging.replace(false) => {
                    show(0.0);
                    return Propagation::Stop;
                }
                _ => return Propagation::Proceed,
            };
            if let Some(to) = to {
                settings::moved(i, to);
            }
            Propagation::Stop
        });
        handle.add_controller(k);
    }
    all
}

/// Three lines.
fn handle(says: &str) -> DrawingArea {
    let d = DrawingArea::builder().accessible_role(gtk4::AccessibleRole::Button).content_width(40).content_height(26).valign(Align::Center).focusable(true).css_classes(["handle"]).build();
    d.set_tooltip_text(Some(says)); // a screen reader says it too
    d.set_cursor_from_name(Some("grab"));
    d.set_draw_func(|d, c, w, h| {
        #[allow(deprecated)] // the new way is from 4.10
        let ink = d.style_context().color();
        c.set_source_rgba(ink.red() as f64, ink.green() as f64, ink.blue() as f64, 0.6);
        c.set_line_width(2.0);
        c.set_line_cap(gtk4::cairo::LineCap::Round);
        for y in [-5.0, 0.0, 5.0] {
            c.move_to(w as f64 / 2.0 - 8.0, h as f64 / 2.0 + y);
            c.line_to(w as f64 / 2.0 + 8.0, h as f64 / 2.0 + y);
        }
        let _ = c.stroke();
    });
    d
}
