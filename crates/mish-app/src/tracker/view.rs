// SPDX-License-Identifier: GPL-3.0-only
//! Tracked points over the picture: the box of what is looked for, the one it is looked for in,
//! and the way the point goes. Both boxes and the point are moved here with the pointer.

use super::{Subject, Trackers, mask, replaced, sure};
use crate::handles::Affine2;
use crate::i18n::trf;
use crate::theme::LEMON;
use crate::timeline::Edit;
use egui::{Align2, Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, Ui, Vec2};
use mish_anim::time::{is_active, layer_time};
use mish_anim::transform::world_matrix;
use mish_core::history::Gesture;
use mish_core::project::Comp;
use mish_core::track::{FEATURE, REACH, Tracker};
use mish_core::{Id, LayerRef, Time};

/// Half the size of a corner's grab area, in points.
const GRAB: f32 = 5.0;
/// The most points of a path that are drawn.
const DRAWN: usize = 2000;

/// The picture and what is known of the composition.
pub struct Picture<'a> {
    pub comp_id: Id,
    pub comp: &'a Comp,
    /// The same as it is drawn.
    pub drawn: &'a Comp,
    pub t: Time,
    pub area: Rect,
    pub img: Rect,
    pub scale: Vec2,
    pub edits: &'a mut Vec<Edit>,
}

/// What is being dragged: from where, as it was.
#[derive(Clone, Copy, PartialEq)]
struct Held {
    /// Of the point, in the layer.
    from: [f64; 2],
    gesture: Gesture,
}

#[derive(Clone, Copy, Debug, PartialEq, Hash)]
enum Part {
    Point,
    Feature,
    Reach,
}

pub fn show(ui: &mut Ui, st: &Trackers, layer: Id, v: Picture<'_>) {
    let at = LayerRef {
        comp: v.comp_id,
        layer,
    };
    let Some(l) = v.comp.layers.get(&layer) else {
        return;
    };
    let world = Affine2::of(&world_matrix(v.drawn, layer, v.t));
    let Some(back) = world.inverse() else { return };
    let (min, scale) = (v.img.min, v.scale);
    let screen = |p: [f64; 2]| {
        let q = world.apply(p);
        min + Vec2::new(q[0] as f32, q[1] as f32) * scale
    };
    // A step on the screen, in the layer.
    let step = |d: Vec2| back.linear([f64::from(d.x / scale.x), f64::from(d.y / scale.y)]);
    let tau = layer_time(l, v.t);
    if st.subject == Subject::Mask {
        if let Some(p) = st.mask_path(at, l, tau).filter(|p| p.closed) {
            let line: Vec<Pos2> = mask::outline(&p).into_iter().map(screen).collect();
            let painter = ui.painter().with_clip_rect(v.area);
            let dark = Stroke::new(3.0, Color32::BLACK.gamma_multiply(0.5));
            painter.add(Shape::closed_line(line.clone(), dark));
            painter.add(Shape::closed_line(line, Stroke::new(1.5, LEMON)));
        }
        return;
    }
    if st.subject == Subject::Film {
        return;
    }
    let Some((index, tracker)) = st.current(at, l) else {
        return;
    };
    let free = !l.switches.lock && !st.is_running() && is_active(l, v.t);
    let painter = ui.painter().with_clip_rect(v.area);
    let rate = v.comp.settings.frame_rate;
    // Half a frame of the composition, in the layer's time.
    let next = Time(v.t.0 + rate.frame_to_time(1).0);
    let apart = Time(((layer_time(l, next).0 - tau.0).abs() / 2).max(1));

    for (n, p) in tracker.points.iter().enumerate() {
        // The way, where the picture is now.
        let every = p.samples.len().div_ceil(DRAWN).max(1);
        let way: Vec<Pos2> = p
            .samples
            .iter()
            .step_by(every)
            .map(|s| screen(s.at))
            .collect();
        painter.add(Shape::line(
            way.clone(),
            Stroke::new(2.5, Color32::BLACK.gamma_multiply(0.5)),
        ));
        painter.add(Shape::line(
            way,
            Stroke::new(1.0, LEMON.gamma_multiply(0.8)),
        ));

        let Some(place) = p.at(tau) else { continue };
        let far = [p.feature[0] + p.reach[0], p.feature[1] + p.reach[1]];
        let corners = |half: [f64; 2]| {
            [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]
                .map(|s| screen([place[0] + s[0] * half[0], place[1] + s[1] * half[1]]))
        };
        let (inner, outer) = (corners(p.feature), corners(far));
        let named = |key: &str| {
            let args = [
                ("n", (n as i64 + 1).into()),
                ("name", tracker.name.clone().into()),
            ];
            trf(key, &args)
        };
        let uid = |part: Part, i: usize| egui::Id::unique(("tracker", at, index, n, part, i));
        let mut change: Option<(Tracker, Gesture)> = None;
        let mut lit = None;
        if free {
            let middle = screen(place);
            let mut grabs = vec![(Part::Point, 0, Rect::from_points(&inner), "tracker-point")];
            for (part, all, key) in [
                (Part::Reach, &outer, "tracker-reach-corner"),
                (Part::Feature, &inner, "tracker-feature-corner"),
            ] {
                for (i, q) in all.iter().enumerate() {
                    let r = Rect::from_center_size(*q, Vec2::splat(2.0 * GRAB));
                    grabs.push((part, i, r, key));
                }
            }
            // Over the corners, if the box is small on the screen.
            let core = Rect::from_center_size(middle, Vec2::splat(2.0 * GRAB));
            grabs.push((Part::Point, 1, core, "tracker-point"));
            for (part, i, r, key) in grabs {
                let r = r.intersect(v.area);
                if !r.is_positive() {
                    continue;
                }
                let resp = ui.interact(r, uid(part, i), Sense::DRAG);
                // The core and its box are one thing to those who hear it.
                if (part, i) != (Part::Point, 0) {
                    let name = match part {
                        Part::Point => named(key),
                        _ => format!("{} ({})", named(key), i + 1),
                    };
                    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
                }
                let resp = resp.on_hover_cursor(match (part, i) {
                    (Part::Point, _) => egui::CursorIcon::Move,
                    (_, 0 | 2) => egui::CursorIcon::ResizeNwSe,
                    _ => egui::CursorIcon::ResizeNeSw,
                });
                if resp.hovered() || resp.dragged() {
                    lit = Some(part);
                }
                let slot = resp.id.with("held");
                if resp.drag_started_by(egui::PointerButton::Primary) {
                    let held = Held {
                        from: place,
                        gesture: Gesture::fresh(),
                    };
                    ui.data_mut(|d| d.insert_temp(slot, held));
                }
                let Some(held) = ui.data(|d| d.get_temp::<Held>(slot)) else {
                    continue;
                };
                let (press, now, down) = ui.input(|i| {
                    let p = &i.pointer;
                    (p.press_origin(), p.interact_pos(), p.primary_down())
                });
                if let (Some(a), Some(b)) = (press, now)
                    && a != b
                {
                    let mut t = tracker.clone();
                    let one = &mut t.points[n];
                    match part {
                        Part::Point => {
                            let d = step(b - a);
                            let to = [held.from[0] + d[0], held.from[1] + d[1]];
                            one.put(sure(tau, to), apart);
                        }
                        Part::Feature | Part::Reach => {
                            let d = step(b - middle).map(f64::abs);
                            for (i, d) in d.into_iter().enumerate() {
                                if part == Part::Feature {
                                    one.feature[i] = d.clamp(FEATURE[0], FEATURE[1]);
                                } else {
                                    one.reach[i] = (d - one.feature[i]).clamp(REACH[0], REACH[1]);
                                }
                            }
                        }
                    }
                    change = Some((t, held.gesture));
                }
                if !down {
                    ui.data_mut(|d| d.remove::<Held>(slot));
                }
            }
        }
        let outline = |q: [Pos2; 4], width: f32, strong: f32| {
            let dark = Stroke::new(width + 1.5, Color32::BLACK.gamma_multiply(0.6 * strong));
            painter.add(Shape::closed_line(q.to_vec(), dark));
            painter.add(Shape::closed_line(
                q.to_vec(),
                Stroke::new(width, LEMON.gamma_multiply(strong)),
            ));
        };
        outline(outer, if lit == Some(Part::Reach) { 2.0 } else { 1.0 }, 0.6);
        outline(
            inner,
            if lit == Some(Part::Feature) { 2.0 } else { 1.5 },
            1.0,
        );
        let c = screen(place);
        let arm = if lit == Some(Part::Point) { 7.0 } else { 5.0 };
        for d in [Vec2::new(arm, 0.0), Vec2::new(0.0, arm)] {
            painter.line_segment(
                [c - d, c + d],
                Stroke::new(3.0, Color32::BLACK.gamma_multiply(0.6)),
            );
            painter.line_segment([c - d, c + d], Stroke::new(1.0, LEMON));
        }
        if tracker.points.len() > 1 {
            let (font, q) = (FontId::proportional(12.0), outer[0] + Vec2::new(4.0, 2.0));
            let text = (n + 1).to_string();
            for (d, color) in [(1.0, Color32::BLACK), (0.0, LEMON)] {
                painter.text(
                    q + Vec2::splat(d),
                    Align2::LEFT_TOP,
                    &text,
                    font.clone(),
                    color,
                );
            }
        }
        if let Some((t, gesture)) = change
            && t != tracker
        {
            v.edits.push((replaced(at, l, index, t), Some(gesture)));
        }
    }
}
