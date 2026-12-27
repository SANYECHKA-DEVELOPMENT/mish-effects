// SPDX-License-Identifier: GPL-3.0-only
//! The Tracker panel: the trackers of a layer, following their points, how sure the track is,
//! and which layer is to go along.

use super::{Ask, End, Trackers, Use, fresh, replaced};
use crate::fields::{self, Format};
use crate::i18n::{tr, trf};
use crate::icons::Icon;
use crate::panels::Request;
use crate::properties::{row, section};
use crate::timeline::Edit;
use crate::widgets::{self, Marks as _};
use egui::{CornerRadius, Sense, Shape, Stroke, Ui, Vec2, pos2};
use mish_anim::time::{comp_time, is_active, layer_time};
use mish_core::project::{Comp, Project};
use mish_core::track::{FEATURE, REACH, Tracker};
use mish_core::{Command, Id, Layer, LayerRef, Time};
use mish_track::Lost;

pub struct Ctx<'a> {
    pub project: &'a Project,
    pub comp_id: Id,
    pub comp: &'a Comp,
    pub layer: Id,
    /// The current frame, which a click on the track changes.
    pub frame: &'a mut i64,
    pub edits: &'a mut Vec<Edit>,
    pub requests: &'a mut Vec<Request>,
}

pub fn show(ui: &mut Ui, st: &mut Trackers, cx: &mut Ctx<'_>) {
    st.seen(ui.ctx());
    let Some(l) = cx.comp.layers.get(&cx.layer) else {
        return;
    };
    let at = LayerRef {
        comp: cx.comp_id,
        layer: cx.layer,
    };
    let t = cx.comp.settings.frame_rate.frame_to_time(*cx.frame);
    let free = !l.switches.lock && !st.is_running();
    let p = widgets::palette(ui);
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            egui::Frame::new().inner_margin(8).show(ui, |ui| {
                widgets::label(ui, &l.name, 12.0, p.text_dim);
                ui.add_space(4.0);
                ui.add_enabled_ui(free, |ui| new(ui, st, cx, at, l, t));
                let Some((index, tracker)) = st.current(at, l) else {
                    ui.add_space(8.0);
                    let hint = tr(if l.switches.lock {
                        "effects-locked"
                    } else {
                        "tracker-none-hint"
                    });
                    ui.colored_label(p.text_dim, hint);
                    return;
                };
                ui.add_enabled_ui(free, |ui| choose(ui, st, cx, at, l, index));
                section(ui, "tracker-section-track");
                transport(ui, st, cx, l, t);
                said(ui, st, cx, at, index, l, t);
                graph(ui, cx, l, &tracker);
                section(ui, "tracker-section-points");
                ui.add_enabled_ui(free, |ui| sizes(ui, cx, at, l, index, &tracker));
                section(ui, "tracker-section-follow");
                ui.add_enabled_ui(!st.is_running(), |ui| {
                    ui.horizontal_wrapped(|ui| {
                        for (u, key) in [
                            (Use::Follow, "tracker-use-follow"),
                            (Use::Steady, "tracker-use-steady"),
                        ] {
                            ui.choice_of(&mut st.what_for, u, tr(key));
                        }
                    });
                    match st.what_for {
                        Use::Follow => follow(ui, st, cx, &tracker),
                        Use::Steady => {
                            ui.add_enabled_ui(!l.switches.lock, |ui| steady(ui, st, cx, &tracker))
                                .inner
                        }
                    }
                });
            });
            crate::focus::follow(ui);
        });
}

fn new(ui: &mut Ui, st: &mut Trackers, cx: &mut Ctx<'_>, at: LayerRef, l: &Layer, t: Time) {
    ui.horizontal_wrapped(|ui| {
        for (points, key) in [(1, "tracker-new-one"), (2, "tracker-new-two")] {
            let button = ui.button(tr(key)).on_hover_text(tr(match points {
                1 => "tracker-new-one-tip",
                _ => "tracker-new-two-tip",
            }));
            if button.clicked()
                && let Some(size) = super::size_in(cx.project, cx.comp, l)
            {
                let one = fresh(l, size, points, layer_time(l, t));
                let last = l.trackers.len();
                cx.edits.push((replaced(at, l, last, one), None));
                st.choose(at, last);
            }
        }
    });
}

/// The trackers of the layer: which one is worked with, its name, and taking it away.
fn choose(ui: &mut Ui, st: &mut Trackers, cx: &mut Ctx<'_>, at: LayerRef, l: &Layer, index: usize) {
    ui.add_space(4.0);
    for (i, one) in l.trackers.iter().enumerate() {
        ui.horizontal(|ui| {
            let room = (ui.available_width() - 28.0).max(20.0);
            let resp = widgets::as_wide(ui, room, |ui| {
                let font = egui::FontId::proportional(13.0);
                let name = widgets::shortened(ui, &one.name, &font, room - 24.0);
                ui.choice(i == index, name)
            });
            if resp.clicked() {
                st.choose(at, i);
            }
            let remove = trf("tracker-remove", &[("name", one.name.clone().into())]);
            if widgets::icon_button_small(ui, Icon::Close, &remove).clicked() {
                let mut trackers: Vec<Tracker> = l.trackers.iter().cloned().collect();
                trackers.remove(i);
                cx.edits.push((Command::SetTrackers { at, trackers }, None));
                st.choose(at, index.saturating_sub(usize::from(i <= index)));
            }
        });
    }
}

fn transport(ui: &mut Ui, st: &Trackers, cx: &mut Ctx<'_>, l: &Layer, t: Time) {
    let ready = !l.switches.lock && !st.is_running() && is_active(l, t);
    let go = |back, one| Ask::Track { back, one };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        for (icon, key, ask, on) in [
            (Icon::TrackBack, "tracker-back", go(true, false), ready),
            (Icon::StepBack, "tracker-back-one", go(true, true), ready),
            (Icon::Stop, "tracker-stop", Ask::Stop, st.is_running()),
            (
                Icon::StepForward,
                "tracker-forward-one",
                go(false, true),
                ready,
            ),
            (Icon::Play, "tracker-forward", go(false, false), ready),
        ] {
            let name = tr(key);
            let tip = |ui: &mut Ui| {
                ui.label(name);
            };
            if widgets::icon_button_with(ui, icon, name, on, tip).clicked() {
                cx.requests.push(Request::Track(ask));
            }
        }
    });
}

/// How far it is, or why it ended.
fn said(ui: &mut Ui, st: &Trackers, cx: &Ctx<'_>, at: LayerRef, index: usize, l: &Layer, t: Time) {
    let p = widgets::palette(ui);
    if let Some([done, all]) = st.progress() {
        let args = [("done", (done as i64).into()), ("all", (all as i64).into())];
        ui.colored_label(p.text_dim, trf("tracker-progress", &args));
        return;
    }
    if !is_active(l, t) {
        ui.colored_label(p.text_dim, tr("tracker-not-here"));
        return;
    }
    let text = match st.ended(at, index) {
        None => return,
        Some(End::Failed(why)) => trf("tracker-failed", &[("why", why.clone().into())]),
        Some(End::Lost { frame, point, why }) => {
            let key = match why {
                Lost::Plain => "tracker-lost-plain",
                Lost::Outside => "tracker-lost-outside",
                Lost::Gone => "tracker-lost-gone",
            };
            let shown = frame + cx.comp.settings.first_frame();
            let rate = cx.comp.settings.frame_rate.as_f64();
            let args = [
                ("point", (*point as i64 + 1).into()),
                ("time", crate::panels::signed_timecode(shown, rate).into()),
            ];
            trf(key, &args)
        }
    };
    ui.colored_label(p.error, text);
}

/// How sure each point was over the time of the composition. A click goes there.
fn graph(ui: &mut Ui, cx: &mut Ctx<'_>, l: &Layer, tracker: &Tracker) {
    let p = widgets::palette(ui);
    ui.add_space(4.0);
    let size = Vec2::new(ui.available_width(), 44.0);
    let (r, resp) = ui.allocate_exact_size(size, Sense::click() | Sense::DRAG);
    let resp = resp.on_hover_text(tr("tracker-confidence-tip"));
    resp.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Image, true, tr("tracker-confidence"))
    });
    let painter = ui.painter().with_clip_rect(r);
    painter.rect_filled(r, CornerRadius::ZERO, p.base);
    let length = cx.comp.settings.duration.0.max(1) as f32;
    let x = |t: Time| r.left() + r.width() * (t.0 as f32 / length);
    let y = |v: f64| r.bottom() - 2.0 - (r.height() - 4.0) * v as f32;
    painter.hline(r.x_range(), y(0.7), Stroke::new(1.0, p.line));
    for (n, point) in tracker.points.iter().enumerate() {
        let color = if n == 0 { p.accent } else { p.text_dim };
        let every = point.samples.len().div_ceil(1000).max(1);
        let all = point.samples.iter().step_by(every);
        let line = all.map(|s| pos2(x(comp_time(l, s.time)), y(s.confidence)));
        painter.add(Shape::line(line.collect(), Stroke::new(1.5, color)));
    }
    let rate = cx.comp.settings.frame_rate;
    painter.vline(
        x(rate.frame_to_time(*cx.frame)),
        r.y_range(),
        Stroke::new(1.0, p.text),
    );
    if (resp.clicked() || resp.dragged())
        && let Some(q) = resp.interact_pointer_pos()
    {
        let part = f64::from(((q.x - r.left()) / r.width().max(1.0)).clamp(0.0, 1.0));
        let frames = cx.comp.settings.duration_frames();
        *cx.frame = ((part * frames as f64) as i64).clamp(0, (frames - 1).max(0));
    }
}

/// The two boxes of each point, as wide and as high as they are on the picture.
fn sizes(ui: &mut Ui, cx: &mut Ctx<'_>, at: LayerRef, l: &Layer, index: usize, tracker: &Tracker) {
    let p = widgets::palette(ui);
    for (n, point) in tracker.points.iter().enumerate() {
        if tracker.points.len() > 1 {
            let name = trf("tracker-point-name", &[("n", (n as i64 + 1).into())]);
            widgets::label(ui, &name, 12.0, p.text);
        }
        for (key, now, [least, most]) in [
            ("tracker-feature", point.feature, FEATURE),
            ("tracker-reach", point.reach, REACH),
        ] {
            row(ui, key, |ui| {
                let width = ((ui.available_width() - 6.0) / 2.0).clamp(30.0, 64.0);
                for (axis, side) in ["tracker-width", "tracker-height"].iter().enumerate() {
                    let id = egui::Id::unique(("tracker-size", at, index, n, key, axis));
                    let name = format!("{}: {}", tr(key), tr(side));
                    let double = if key == "tracker-feature" { 2.0 } else { 1.0 };
                    let fmt = Format::plain(0.5).range(least * double, most * double);
                    let shown = now[axis] * double;
                    let c = fields::number(ui, id, shown, fmt, width, false, &name);
                    if let Some(c) = c {
                        let mut t = tracker.clone();
                        let one = &mut t.points[n];
                        let v = (c.value / double).clamp(least, most);
                        if key == "tracker-feature" {
                            one.feature[axis] = v;
                        } else {
                            one.reach[axis] = v;
                        }
                        cx.edits.push((replaced(at, l, index, t), c.gesture));
                    }
                }
            });
        }
    }
}

/// Which layer goes with the points, and with what.
fn follow(ui: &mut Ui, st: &mut Trackers, cx: &mut Ctx<'_>, tracker: &Tracker) {
    let can = |id: &Id| {
        let l = cx.comp.layers.get(id);
        *id != cx.layer && l.is_some_and(|l| !l.switches.lock)
    };
    st.onto = st.onto.filter(can);
    let name = |id: Id| cx.comp.layers.get(&id).map_or("", |l| l.name.as_str());
    let now = st.onto.map_or(tr("tracker-new-null"), name);
    row(ui, "tracker-onto", |ui| {
        let width = ui.available_width().min(170.0);
        let shown = widgets::chosen(ui, now, width);
        let r = egui::ComboBox::from_id_salt("tracker-onto")
            .selected_text(shown)
            .width(width)
            .truncate()
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut st.onto, None, tr("tracker-new-null"));
                for (id, l) in cx.comp.layers_in_order().filter(|(id, _)| can(id)) {
                    ui.selectable_value(&mut st.onto, Some(id), &l.name);
                }
            })
            .response;
        crate::focus::name(&r, tr("tracker-onto"));
    });
    let two = tracker.points.len() > 1;
    ui.horizontal_wrapped(|ui| {
        ui.check(&mut st.follow.position, tr("prop-position"));
        for (on, key) in [
            (&mut st.follow.rotation, "prop-rotation"),
            (&mut st.follow.scale, "prop-scale"),
        ] {
            let mut off = false;
            let r = ui.check_if(two, if two { on } else { &mut off }, tr(key));
            r.on_disabled_hover_text(tr("tracker-needs-two"));
        }
    });
    let f = st.follow;
    let some = f.position || two && (f.rotation || f.scale);
    apply(ui, cx, tracker, some, "tracker-apply-tip");
}

/// The button that makes the keyframes.
fn apply(ui: &mut Ui, cx: &mut Ctx<'_>, tracker: &Tracker, some: bool, tip: &str) {
    ui.add_space(4.0);
    let known = tracker.points.iter().all(|p| p.samples.len() > 1);
    let button = ui.add_enabled(some && known, egui::Button::new(tr("tracker-apply")));
    if button.on_hover_text(tr(tip)).clicked() {
        cx.requests.push(Request::Track(Ask::Apply));
    }
}

/// How the film is moved against its points.
fn steady(ui: &mut Ui, st: &mut Trackers, cx: &mut Ctx<'_>, tracker: &Tracker) {
    let two = tracker.points.len() > 1;
    let s = &mut st.steady;
    ui.horizontal_wrapped(|ui| {
        ui.check(&mut s.across, tr("tracker-across"));
        ui.check(&mut s.down, tr("tracker-down"));
        for (on, key) in [
            (&mut s.rotation, "prop-rotation"),
            (&mut s.scale, "prop-scale"),
        ] {
            let mut off = false;
            let r = ui.check_if(two, if two { on } else { &mut off }, tr(key));
            r.on_disabled_hover_text(tr("tracker-needs-two"));
        }
    });
    ui.add_enabled_ui(s.across || s.down, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.choice_of(&mut s.middle, true, tr("tracker-to-middle"));
            ui.choice_of(&mut s.middle, false, tr("tracker-as-now"));
        });
    });
    ui.check(&mut s.fill, tr("tracker-fill"))
        .on_hover_text(tr("tracker-fill-tip"));
    let some = s.across || s.down || two && (s.rotation || s.scale);
    apply(ui, cx, tracker, some, "tracker-steady-tip");
}
