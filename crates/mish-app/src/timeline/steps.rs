// SPDX-License-Identifier: GPL-3.0-only
//! The steps of a property with keyframes, at the start of its row: to the keyframe before, one
//! here or none, to the keyframe after.

use super::*;

/// Where they are, from the left edge of the list: under the switches of the layer.
const BACK: f32 = 36.0;
const HERE: f32 = 54.0;
const ON: f32 = 72.0;

pub(super) fn steps_ui(
    ui: &mut Ui,
    st: &mut TimelineState,
    cx: &mut Ctx<'_>,
    list: Rect,
    (id, l): (Id, &Layer),
    (key, ppath, prop): (&'static str, &[String], &Property),
) {
    let p = widgets::palette(ui);
    let fr = cx.fr();
    let times = mish_anim::key_times(prop).into_iter();
    let frames: Vec<i64> = times.map(|t| fr.time_to_frame(comp_time(l, t))).collect();
    let now = *cx.frame;
    let last = cx.comp.settings.duration_frames() - 1;
    let within = |f: &&i64| (0..=last).contains(*f);
    let before = frames.iter().filter(within).rfind(|f| **f < now);
    let after = frames.iter().filter(within).find(|f| **f > now);
    let name = tr(key);
    let cy = list.center().y;
    let area = |x: f32| {
        let at = pos2(list.left() + x, cy);
        Rect::from_center_size(at, Vec2::new(18.0, ROW - 2.0))
    };
    let uid = |what: &str| egui::Id::unique(("tl-steps", what, cx.comp_id, id, ppath.join("/")));
    let said = |label: &str| crate::i18n::trf(label, &[("name", name.into())]);
    for (what, x, to, side) in [("back", BACK, before, -1.0), ("on", ON, after, 1.0)] {
        // Not a stop for Tab: the keyboard has keys for it.
        let sense = if to.is_some() {
            Sense::CLICK
        } else {
            Sense::hover()
        };
        let resp = ui.interact(area(x), uid(what), sense);
        let label = said(if side < 0.0 {
            "a11y-key-before"
        } else {
            "a11y-key-after"
        });
        resp.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Button, to.is_some(), label.clone())
        });
        let c = match to {
            Some(_) if resp.hovered() => p.text,
            Some(_) => p.text_dim,
            None => p.text_faint.gamma_multiply(0.5),
        };
        let mid = area(x).center();
        let arrow = [(-2.5, -4.0), (2.5, 0.0), (-2.5, 4.0)];
        let arrow = arrow.map(|(x, y)| pos2(mid.x + x * side, mid.y + y));
        let shape = egui::Shape::convex_polygon(arrow.to_vec(), c, Stroke::NONE);
        ui.painter().add(shape);
        if let Some(f) = to.filter(|_| resp.clicked()) {
            *cx.frame = *f;
            st.reveal_time = true;
        }
        resp.on_hover_text(tr(if side < 0.0 {
            "action-prev-key"
        } else {
            "action-next-key"
        }));
    }
    let here = frames.contains(&now);
    let free = !l.switches.lock;
    let sense = if free { Sense::click() } else { Sense::hover() };
    let resp = ui.interact(area(HERE), uid("here"), sense);
    let label = said("a11y-key-here");
    resp.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::CheckBox, free, here, label.clone())
    });
    let c = match (here, resp.hovered() && free) {
        (true, _) => p.accent,
        (_, true) => p.text,
        _ => p.text_dim,
    };
    let (mid, r) = (area(HERE).center(), 4.5);
    let diamond = [(0.0, -r), (r, 0.0), (0.0, r), (-r, 0.0)];
    let diamond = diamond.map(|(x, y)| pos2(mid.x + x, mid.y + y)).to_vec();
    let fill = if here { c } else { Color32::TRANSPARENT };
    let shape = egui::Shape::convex_polygon(diamond, fill, Stroke::new(1.2, c));
    ui.painter().add(shape);
    if resp.clicked() {
        let places = [(id, ppath.to_vec())];
        let command = key_here(cx.comp_id, cx.comp, st, &places, now);
        cx.edits.extend(command.map(|c| (c, None)));
    }
    let keys = cx.keymap.first(Action::KeyHere);
    resp.on_hover_ui(|ui| widgets::command_tip(ui, tr("action-key-here"), keys));
}
