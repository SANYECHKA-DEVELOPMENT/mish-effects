// SPDX-License-Identifier: GPL-3.0-only
//! A colour wheel as a button that shows where its point is, and the window under it where the
//! point is moved.

use crate::fields::{self, Format};
use crate::i18n::tr;
use crate::properties::picker_gesture;
use crate::widgets;
use egui::{Color32, CornerRadius, Mesh, Pos2, Sense, Shape, Stroke, Ui, Vec2, pos2};
use mish_core::Gesture;

/// The side of the wheel in the window.
const SIDE: f32 = 180.0;
/// How far an arrow key moves the point, in percent.
const STEP: f64 = 1.0;

/// The colour that a place on the wheel stands for: `on_wheel` of the shader on a middle grey.
fn color([x, y]: [f64; 2]) -> Color32 {
    let [x, y] = [x / 100.0, y / 100.0];
    let c = [x, -0.5 * x + 0.866 * y, -0.5 * x - 0.866 * y];
    let light = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
    let [r, g, b] = c.map(|v| (0.45 + 0.4 * (v - light)).clamp(0.0, 1.0) * 255.0);
    Color32::from_rgb(r as u8, g as u8, b as u8)
}

/// Within the wheel.
fn held([x, y]: [f64; 2]) -> [f64; 2] {
    let by = 100.0 / x.hypot(y).max(100.0);
    [x * by, y * by]
}

fn place(middle: Pos2, radius: f32, [x, y]: [f64; 2]) -> Pos2 {
    let k = radius / 100.0;
    pos2(middle.x + x as f32 * k, middle.y - y as f32 * k)
}

/// The wheel itself: the colours at its edge, and grey in the middle.
fn paint(ui: &Ui, middle: Pos2, radius: f32) {
    let mut mesh = Mesh::default();
    mesh.colored_vertex(middle, color([0.0; 2]));
    let n = 72;
    for i in 0..n {
        let (sin, cos) = (f64::from(i) * std::f64::consts::TAU / f64::from(n)).sin_cos();
        let at = [cos * 100.0, sin * 100.0];
        mesh.colored_vertex(place(middle, radius, at), color(at));
        mesh.add_triangle(0, i + 1, (i + 1) % n + 1);
    }
    ui.painter().add(Shape::mesh(mesh));
    let line = widgets::palette(ui).line;
    ui.painter()
        .circle_stroke(middle, radius, Stroke::new(1.0, line));
}

/// The place on the wheel as a button; the new one while it is moved in the window under it.
pub fn button(
    ui: &mut Ui,
    id: egui::Id,
    name: &str,
    now: [f64; 2],
    width: f32,
) -> Option<([f64; 2], Gesture)> {
    let (r, resp) = ui.allocate_exact_size(Vec2::new(width, 18.0), Sense::click());
    let p = widgets::palette(ui);
    let edge = if resp.hovered() { p.text_dim } else { p.line };
    let round = CornerRadius::same(2);
    ui.painter().rect_filled(r, round, color(held(now)));
    let inside = egui::StrokeKind::Inside;
    ui.painter()
        .rect_stroke(r, round, Stroke::new(1.0, edge), inside);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
    let shown = egui::Popup::menu(&resp)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| editor(ui, id, name, held(now)));
    shown.and_then(|s| s.inner)
}

fn editor(ui: &mut Ui, id: egui::Id, name: &str, now: [f64; 2]) -> Option<([f64; 2], Gesture)> {
    let p = widgets::palette(ui);
    ui.set_width(SIDE + 12.0);
    let mut next = now;
    let mut by_field = None;
    let size = Vec2::splat(SIDE + 12.0);
    let (all, resp) = ui.allocate_exact_size(size, Sense::click_and_drag());
    let (middle, radius) = (all.center(), SIDE / 2.0);
    paint(ui, middle, radius);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
    if (resp.dragged() || resp.clicked())
        && let Some(q) = resp.interact_pointer_pos()
    {
        let d = (q - middle) * 100.0 / radius;
        next = held([f64::from(d.x), f64::from(-d.y)]);
    }
    if resp.has_focus() {
        let filter = egui::EventFilter {
            horizontal_arrows: true,
            vertical_arrows: true,
            ..Default::default()
        };
        ui.memory_mut(|m| m.set_focus_lock_filter(resp.id, filter));
        let pressed = |key| ui.input(|i| i.num_presses(key)) as f64 * STEP;
        use egui::Key::{ArrowDown, ArrowLeft, ArrowRight, ArrowUp};
        let by = [
            pressed(ArrowRight) - pressed(ArrowLeft),
            pressed(ArrowUp) - pressed(ArrowDown),
        ];
        next = held([next[0] + by[0], next[1] + by[1]]);
    }
    let edge = if resp.has_focus() { p.accent } else { p.text };
    let at = place(middle, radius, next);
    ui.painter()
        .line_segment([middle, at], Stroke::new(1.0, p.text.gamma_multiply(0.5)));
    ui.painter()
        .circle(at, 5.0, color(next), Stroke::new(1.5, edge));
    ui.add_space(4.0);
    // By numbers: which hue, and how much of it.
    let strong = next[0].hypot(next[1]);
    let hue = next[1].atan2(next[0]).to_degrees().rem_euclid(360.0);
    let slot = id.with("hue");
    // In the middle it has none, but the one that was typed is not forgotten.
    let hue = if strong > 1e-6 {
        ui.data_mut(|d| d.insert_temp(slot, hue));
        hue
    } else {
        ui.data(|d| d.get_temp(slot)).unwrap_or(0.0)
    };
    let polar = |hue: f64, strong: f64| {
        let (sin, cos) = hue.to_radians().sin_cos();
        held([cos * strong, sin * strong])
    };
    ui.horizontal(|ui| {
        ui.label(tr("wheel-hue"));
        let fmt = Format::plain(1.0).suffix("°");
        if let Some(c) = fields::number(ui, id.with("a"), hue, fmt, 52.0, false, tr("wheel-hue")) {
            ui.data_mut(|d| d.insert_temp(slot, c.value.rem_euclid(360.0)));
            next = polar(c.value, strong);
            by_field = Some(c.gesture.unwrap_or_else(Gesture::fresh));
        }
        let key = tr("wheel-strength");
        ui.label(key);
        let fmt = Format::plain(0.2).suffix(" %").range(0.0, 100.0);
        if let Some(c) = fields::number(ui, id.with("s"), strong, fmt, 52.0, false, key) {
            next = polar(hue, c.value);
            by_field = Some(c.gesture.unwrap_or_else(Gesture::fresh));
        }
    });
    let away = next != [0.0; 2];
    let back = ui.add_enabled(away, egui::Button::new(tr("wheel-middle")));
    if back.clicked() {
        next = [0.0; 2];
    }
    if next == now {
        return None;
    }
    Some((next, by_field.unwrap_or_else(|| picker_gesture(ui, id))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{Harness, kittest::Queryable as _};

    #[test]
    fn a_wheel_is_moved_with_the_mouse_the_keys_and_by_typing() {
        let mut h = Harness::builder()
            .with_size(Vec2::new(400.0, 360.0))
            .build_ui_state(
                |ui, now: &mut [f64; 2]| {
                    if let Some((v, _)) = button(ui, egui::Id::unique("w"), "Tint", *now, 120.0) {
                        *now = v;
                    }
                },
                [0.0; 2],
            );
        h.get_by_label("Tint").click();
        h.run_steps(3);
        let wheel = |h: &Harness<'_, [f64; 2]>| {
            let all = h.query_all_by_label("Tint").map(|n| n.rect());
            all.max_by(|a, b| a.height().total_cmp(&b.height()))
                .expect("a wheel")
        };
        let middle = wheel(&h).center();
        // Half the way up, which is a yellowish green.
        let at = middle - Vec2::new(0.0, SIDE / 4.0);
        h.hover_at(at);
        h.run_steps(1);
        h.drag_at(at);
        h.run_steps(1);
        // Far beyond the edge: it stays on it.
        let far = middle + Vec2::new(SIDE, 0.0);
        h.hover_at(far);
        h.run_steps(2);
        assert_eq!(h.state().map(f64::round), [100.0, 0.0]);
        h.hover_at(at);
        h.run_steps(2);
        h.drop_at(at);
        h.run_steps(2);
        let near = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).hypot(a[1] - b[1]) < 0.01;
        assert!(near(*h.state(), [0.0, 50.0]), "{:?}", h.state());
        // By numbers.
        for (name, text, want) in [
            ("wheel-hue", "180", [-50.0, 0.0]),
            ("wheel-strength", "20", [-20.0, 0.0]),
        ] {
            let named = h.query_all_by_label(tr(name));
            named.last().expect("a field").click();
            h.run_steps(2);
            h.event(egui::Event::Text(text.into()));
            h.run_steps(1);
            h.key_press(egui::Key::Enter);
            h.run_steps(2);
            assert!(near(*h.state(), want), "{name}: {:?}", h.state());
        }
        // With the keys.
        let tallest = h.query_all_by_label("Tint").max_by(|a, b| {
            let high = |n: &egui_kittest::Node<'_>| n.rect().height();
            high(a).total_cmp(&high(b))
        });
        tallest.expect("a wheel").focus();
        h.run_steps(2);
        h.key_press(egui::Key::ArrowUp);
        h.run_steps(2);
        assert!(near(*h.state(), [-20.0, 1.0]), "{:?}", h.state());
        h.get_by_label(tr("wheel-middle")).click();
        h.run_steps(2);
        assert_eq!(*h.state(), [0.0; 2]);
    }
}
