// SPDX-License-Identifier: GPL-3.0-only
//! The Tracker panel: the trackers of a layer, following their points, how sure the track is,
//! and which layer is to go along.

use super::mask::Change;
use super::{Ask, End, One, Subject, Trackers, Use, fresh, mask, replaced};
use crate::fields::{self, Format};
use crate::i18n::{tr, trf};
use crate::icons::Icon;
use crate::panels::Request;
use crate::properties::{row, section};
use crate::timeline::Edit;
use crate::widgets::{self, Marks as _};
use egui::{Color32, CornerRadius, Sense, Shape, Stroke, Ui, Vec2, pos2};
use mish_anim::time::{comp_time, is_active, layer_time};
use mish_core::drawing::Mask;
use mish_core::layer::props;
use mish_core::project::{Comp, Project};
use mish_core::track::{FEATURE, REACH, Tracker};
use mish_core::{Command, Id, Layer, LayerRef, Time};
use mish_track::{Lost, Motion};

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
                ui.add_enabled_ui(!st.is_running(), |ui| {
                    ui.horizontal_wrapped(|ui| {
                        for (s, key) in [
                            (Subject::Points, "tracker-of-points"),
                            (Subject::Mask, "tracker-of-mask"),
                            (Subject::Film, "tracker-of-film"),
                        ] {
                            ui.choice_of(&mut st.subject, s, tr(key));
                        }
                    });
                });
                ui.add_space(4.0);
                if st.subject == Subject::Mask {
                    with_mask(ui, st, cx, at, l, t);
                    return;
                }
                if st.subject == Subject::Film {
                    with_film(ui, st, cx, at, l);
                    return;
                }
                ui.add_enabled_ui(free, |ui| new(ui, st, cx, at, l, t));
                let Some((index, tracker)) = st.current(at, l) else {
                    ui.add_space(8.0);
                    let hint = tr(if l.switches.lock {
                        "effects-locked"
                    } else {
                        "tracker-none-hint"
                    });
                    say(ui, p.text_dim, hint);
                    return;
                };
                ui.add_enabled_ui(free, |ui| choose(ui, st, cx, at, l, index));
                section(ui, "tracker-section-track");
                transport(ui, st, cx, !l.switches.lock && is_active(l, t));
                said(ui, st, cx, (at, One::Tracker(index)), l, t);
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

fn transport(ui: &mut Ui, st: &Trackers, cx: &mut Ctx<'_>, can: bool) {
    let ready = can && !st.is_running();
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

/// Everything for a film without the shaking of the camera.
fn with_film(ui: &mut Ui, st: &mut Trackers, cx: &mut Ctx<'_>, at: LayerRef, l: &Layer) {
    let p = widgets::palette(ui);
    let free = !l.switches.lock && !st.is_running();
    let s = &mut st.smooth;
    ui.add_enabled_ui(free, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.choice_of(&mut s.still, false, tr("tracker-smooth"));
            ui.choice_of(&mut s.still, true, tr("tracker-still"))
                .on_hover_text(tr("tracker-still-tip"));
        });
        let number = |ui: &mut Ui, key: &str, now: f64, fmt: Format| {
            let id = egui::Id::unique(("tracker-film", key, at));
            fields::number(ui, id, now, fmt, 64.0, false, tr(key)).map(|c| c.value)
        };
        if !s.still {
            row(ui, "tracker-seconds", |ui| {
                let fmt = Format::plain(0.05).range(0.1, 10.0);
                if let Some(v) = number(ui, "tracker-seconds", s.seconds, fmt) {
                    s.seconds = v.clamp(0.1, 10.0);
                }
            });
        }
        ui.horizontal_wrapped(|ui| {
            ui.check(&mut s.rotation, tr("prop-rotation"));
            ui.check(&mut s.scale, tr("prop-scale"));
        });
        ui.check(&mut s.fill, tr("tracker-fill"))
            .on_hover_text(tr("tracker-fill-tip"));
        if s.fill {
            row(ui, "tracker-most", |ui| {
                let fmt = Format::plain(1.0).range(100.0, 400.0);
                if let Some(v) = number(ui, "tracker-most", s.most * 100.0, fmt) {
                    s.most = (v / 100.0).clamp(1.0, 4.0);
                }
            });
        }
    });
    ui.add_space(4.0);
    if let Some([done, all]) = st.progress() {
        let args = [("done", (done as i64).into()), ("all", (all as i64).into())];
        say(ui, p.text_dim, trf("tracker-looking", &args));
        if ui.button(tr("tracker-stop")).clicked() {
            cx.requests.push(Request::Track(Ask::Stop));
        }
        return;
    }
    let button = ui.add_enabled(free, egui::Button::new(tr("tracker-smooth-apply")));
    if button.clicked() {
        cx.requests.push(Request::Track(Ask::Apply));
    }
    if l.switches.lock {
        say(ui, p.text_dim, tr("effects-locked"));
    } else if let Some(End::Failed(why)) = st.ended(at, One::Film) {
        let text = trf("tracker-failed", &[("why", why.clone().into())]);
        say(ui, p.error, text);
    } else {
        say(ui, p.text_dim, tr("tracker-film-hint"));
    }
}

/// A message in as many lines as it needs.
fn say(ui: &mut Ui, color: Color32, text: impl AsRef<str>) {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let width = ui.available_width();
    let job = widgets::lines(ui, text.as_ref(), font, color, width, usize::MAX);
    ui.label(job);
}

fn change_key(c: Change) -> &'static str {
    match c {
        Change::Whole(Motion::Place) => "tracker-motion-place",
        Change::Whole(Motion::Turn) => "tracker-motion-turn",
        Change::Whole(Motion::Lean) => "tracker-motion-lean",
        Change::Whole(Motion::Perspective) => "tracker-motion-perspective",
        Change::Shape => "tracker-motion-shape",
    }
}

/// Everything for a mask that goes along with what is inside it.
fn with_mask(ui: &mut Ui, st: &mut Trackers, cx: &mut Ctx<'_>, at: LayerRef, l: &Layer, t: Time) {
    let p = widgets::palette(ui);
    let (Some(m), Some(size)) = (st.mask(at, l), super::size_in(cx.project, cx.comp, l)) else {
        say(ui, p.text_dim, tr("tracker-mask-none"));
        return;
    };
    ui.add_enabled_ui(!l.switches.lock && !st.is_running(), |ui| {
        crate::preview_panel::list(ui, "tracker-mask", &m.name, |ui| {
            for other in &l.masks {
                if ui.selectable_label(other.id == m.id, &other.name).clicked() {
                    st.choose_mask(at, other.id);
                }
            }
        });
        let now = tr(change_key(st.way.change));
        crate::preview_panel::list(ui, "tracker-motion", now, |ui| {
            for c in [
                Change::Whole(Motion::Place),
                Change::Whole(Motion::Turn),
                Change::Whole(Motion::Lean),
                Change::Whole(Motion::Perspective),
                Change::Shape,
            ] {
                ui.selectable_value(&mut st.way.change, c, tr(change_key(c)));
            }
        });
        row(ui, "tracker-reach", |ui| {
            let id = egui::Id::unique(("tracker-mask-reach", at));
            let fmt = Format::plain(1.0).range(REACH[0], REACH[1]);
            let reach = st.way.reach_in(size);
            let c = fields::number(ui, id, reach, fmt, 64.0, false, tr("tracker-reach"));
            if let Some(c) = c {
                st.way.reach = Some(c.value.clamp(REACH[0], REACH[1]));
            }
        });
    });
    section(ui, "tracker-section-track");
    let refused = mask::refused(l, m);
    let can = !l.switches.lock && is_active(l, t) && refused.is_none();
    transport(ui, st, cx, can);
    if let Some(key) = refused.or(l.switches.lock.then_some("effects-locked")) {
        say(ui, p.text_dim, tr(key));
        return;
    }
    let shape = st.way.change == Change::Shape;
    if shape {
        let button = egui::Button::new(tr("tracker-shape-around"));
        // With no other keyframe there is nothing to be made right around this one.
        let key = Mask::prop(m.id, props::PATH);
        let others = l.props.get(&key).is_some_and(|p| p.keys.len() > 1);
        let button = ui.add_enabled(can && others && !st.is_running(), button);
        if button
            .on_hover_text(tr("tracker-shape-around-tip"))
            .clicked()
        {
            cx.requests.push(Request::Track(Ask::Around));
        }
    }
    said(ui, st, cx, (at, One::Mask(m.id)), l, t);
    if st.ended(at, One::Mask(m.id)).is_none() && !st.is_running() && is_active(l, t) {
        let hint = if shape {
            "tracker-shape-hint"
        } else {
            "tracker-mask-hint"
        };
        say(ui, p.text_dim, tr(hint));
    }
}

/// How far it is, or why it ended.
fn said(ui: &mut Ui, st: &Trackers, cx: &Ctx<'_>, (at, one): (LayerRef, One), l: &Layer, t: Time) {
    let p = widgets::palette(ui);
    if let Some([done, all]) = st.progress() {
        let args = [("done", (done as i64).into()), ("all", (all as i64).into())];
        say(ui, p.text_dim, trf("tracker-progress", &args));
        return;
    }
    if !is_active(l, t) {
        say(ui, p.text_dim, tr("tracker-not-here"));
        return;
    }
    let text = match st.ended(at, one) {
        None => return,
        Some(End::Failed(why)) => trf("tracker-failed", &[("why", why.clone().into())]),
        Some(End::Lost { frame, point, why }) => {
            let of_mask = matches!(one, One::Mask(_));
            let key = match (why, of_mask) {
                (Lost::Plain, false) => "tracker-lost-plain",
                (Lost::Outside, false) => "tracker-lost-outside",
                (Lost::Gone, false) => "tracker-lost-gone",
                (Lost::Plain, true) => "tracker-mask-lost-plain",
                (Lost::Outside, true) => "tracker-mask-lost-outside",
                (Lost::Gone, true) => "tracker-mask-lost-gone",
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
    say(ui, p.error, text);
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
