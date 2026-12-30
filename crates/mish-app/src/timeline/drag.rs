// SPDX-License-Identifier: GPL-3.0-only
//! Drags in the timeline: each change of position is a command, all of one drag are one
//! undo step.

use super::moving::{Pull, Span, placed};
use super::*;
use mish_anim::ops;

#[derive(Clone, Debug)]
pub(super) enum Drag {
    Scrub,
    /// Moving layers up and down the stack.
    Order,
    /// Moving the selected masks or shapes of a layer; `item` is the one under the pointer.
    Items {
        layer: Id,
        item: mish_anim::drawing::Item,
    },
    /// Moving, trimming or stretching the bars of layers: `layer` is the one under the pointer,
    /// `orig` has all of them as they were. `last` is the frame delta sent last, and whether
    /// they were stretched by it.
    Bar {
        layer: Id,
        part: BarPart,
        orig: Vec<Bar>,
        from: f64,
        last: (i64, bool),
        gesture: Gesture,
    },
    /// Moving, stretching or copying the keyframes `picked`: `grab` is the frame of the one
    /// under the pointer, `last` what was done with them last and whether they were copied.
    Keys {
        from: f64,
        grab: i64,
        last: (Pull, bool),
        orig: Vec<(Id, Vec<String>, Property)>,
        picked: BTreeSet<KeyRef>,
        gesture: Gesture,
    },
    /// Selecting keyframes in a rectangle.
    Marquee(reach::Marquee),
    WorkArea {
        end: bool,
        gesture: Gesture,
    },
    Navigator {
        grab: f64,
    },
    Marker(markers::MarkerDrag),
}

/// A layer whose bar is dragged, as it was.
#[derive(Clone, Debug)]
pub(super) struct Bar {
    pub id: Id,
    /// Its in, out and start times. An end that is dragged is taken where the composition ends.
    pub span: (Time, Time, Time),
    pub layer: Layer,
}

impl Bar {
    fn frames(&self, fr: FrameRate) -> i64 {
        (fr.time_to_frame(self.span.1) - fr.time_to_frame(self.span.0)).max(1)
    }

    /// Stretched by one end from `old` to `new` frames, or in the same proportion if it lasts
    /// longer or shorter, with its keyframes. The other end stays.
    fn stretched(
        &self,
        at: LayerRef,
        fr: FrameRate,
        part: BarPart,
        [new, old]: [i64; 2],
        [least, most]: [i64; 2],
    ) -> Command {
        let long = self.frames(fr);
        let longer = (long as f64 * new as f64 / old as f64).round() as i64 - long;
        let (hold, longer) = match part {
            BarPart::In => (ops::Hold::OutPoint, longer.clamp(-most, -least)),
            _ => (ops::Hold::InPoint, longer.clamp(least, most)),
        };
        let to = ops::stretch_to_fit(self.layer.stretch, long + longer, long);
        ops::stretched(&self.layer, at, fr, to, hold)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum BarPart {
    Move,
    In,
    Out,
}

/// How many times its distance from the edge the view goes in a second with a pointer beyond it.
const GO_ALONG: f32 = 8.0;
/// The playhead takes the view along this close to the edge already, and every point there counts
/// as three beyond it: the time area may end where the screen does.
const NEAR: f32 = 24.0;
const HASTE: f32 = 3.0;
/// A pointer at the edge of the window, which cannot go farther if that is the edge of the
/// screen, is taken for one that is so far beyond the time area.
const STOPPED: f32 = 80.0;

/// How much of a layer stays in view when it is dragged out of the composition, in points.
const STAYS: f32 = 24.0;

/// How many frames a bar, or an end of it, can be moved to the left and to the right: of a layer
/// at least `keep` frames stay in the composition, and an end stays within it. What is outside
/// already may come back in.
fn bounds(
    fr: FrameRate,
    (from, to, _): (Time, Time, Time),
    part: BarPart,
    len: i64,
    keep: i64,
) -> [i64; 2] {
    let (from, to) = (fr.time_to_frame(from), fr.time_to_frame(to));
    let keep = keep.min(to - from).min(len).max(1);
    let [least, most] = match part {
        BarPart::Move => [keep - to, len - keep - from],
        BarPart::In => [-from, len - keep - from],
        BarPart::Out => [keep - to, len - to],
    };
    [least.min(0), most.max(0)]
}

/// The candidate closest to `x` within `limit`, if any.
pub fn snap_to(x: f64, candidates: &[f64], limit: f64) -> Option<f64> {
    candidates
        .iter()
        .copied()
        .filter(|c| (c - x).abs() <= limit)
        .min_by(|a, b| (a - x).abs().total_cmp(&(b - x).abs()))
}

/// How far a pointer at `x` is beyond the right edge of the time area, as far as that matters for
/// the view. `near` is for a drag that goes on close to the edge, and says where it began: from
/// there it has to go towards the edge, or a frame could not be picked where it is seen.
fn beyond(x: f32, edge: f32, screen: f32, near: Option<f32>) -> f32 {
    let mut past = (x - edge).max(0.0);
    if x >= screen - 1.5 && screen - edge < 2.0 * MARGIN {
        past = past.max(STOPPED);
    }
    let zone = edge - NEAR;
    if near.is_some_and(|from| from < zone || x > from + 4.0) {
        past = past.max((x - edge).max(0.0) + (x - zone).clamp(0.0, NEAR) * HASTE);
    }
    past
}

/// Past an edge of the time area the view goes along with the pointer, faster the farther it is.
fn go_along(
    ui: &Ui,
    st: &mut TimelineState,
    geo: &Geo,
    x: f32,
    near: Option<f32>,
    comp: &Comp,
    len: i64,
) {
    let screen = ui.ctx().content_rect();
    let right = beyond(x, geo.time.right(), screen.right(), near);
    // The same the other way around.
    let left = beyond(-x, -geo.time.left(), -screen.left(), near.map(|x| -x));
    let past = right - left;
    if past == 0.0 {
        return;
    }
    let before = st.start;
    let dt = ui.input(|i| i.stable_dt).min(0.1);
    st.start += f64::from(past.clamp(-200.0, 200.0) * GO_ALONG * dt / geo.ppf);
    // Not farther than one can scroll, but not back from where the view is.
    st.hold(geo.time.width(), extent(comp, len));
    if past > 0.0 {
        st.start = st.start.max(before);
    } else {
        st.start = st.start.min(before);
    }
    if st.start != before {
        ui.ctx().request_repaint();
    }
}

/// Continue the drag in progress: send its command, end it when the button is up.
pub(super) fn drags(
    ui: &mut Ui,
    st: &mut TimelineState,
    geo: &Geo,
    cx: &mut Ctx<'_>,
    len: i64,
    rows: &[RowItem],
) {
    let Some(mut drag) = st.drag.take() else {
        return;
    };
    let down = ui.input(|i| i.pointer.primary_down());
    let Some(q) = ui.input(|i| i.pointer.interact_pos()) else {
        st.drag = Some(drag);
        return;
    };
    let fr = cx.fr();
    let frame_now = geo.frame_at(q.x);
    // Snap to what lines up: the playhead, the ends of every layer, the work area. Shift asks
    // for it, and for keyframes and markers as well.
    let keys = ui.input(|i| i.modifiers);
    let limit = f64::from(if keys.shift { SNAP_ASKED } else { SNAP } / geo.ppf);
    let snapping = st.snap != keys.command || keys.shift;
    let comp = cx.comp;
    let none = |_| false;
    let area = reach::work_area(comp);
    // What it stuck to, for a line there.
    let mut stuck = None;
    if !down {
        match &drag {
            Drag::Order => arrange::order_drop(st, geo, cx, q.y, rows),
            Drag::Items { layer, item } => {
                items::items_drag(ui, st, geo, cx, rows, (*layer, *item), q.y, true);
            }
            _ => {}
        }
        return;
    }
    let in_time = matches!(
        drag,
        Drag::Scrub
            | Drag::Keys { .. }
            | Drag::Bar { .. }
            | Drag::WorkArea { .. }
            | Drag::Marker(_)
            | Drag::Marquee(_)
    );
    if in_time {
        // What is dropped at a place has to be able to stay close to the edge.
        let near = matches!(drag, Drag::Scrub)
            .then(|| ui.input(|i| i.pointer.press_origin()))
            .flatten()
            .map(|q| q.x);
        go_along(ui, st, geo, q.x, near, cx.comp, len);
    }
    match &mut drag {
        Drag::Scrub => {}
        Drag::Order => {
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                return;
            }
            arrange::order_drag(ui, st, geo, q.y, rows);
        }
        Drag::Items { layer, item } => {
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                return;
            }
            items::items_drag(ui, st, geo, cx, rows, (*layer, *item), q.y, false);
        }
        Drag::WorkArea { end, gesture } => {
            let mut to = frame_now;
            if keys.shift {
                let mut points = reach::ends(comp, len, &none, [*cx.frame]);
                points.extend(reach::sticky(st, geo, comp, rows, &none, None));
                stuck = snap_to(to, &points, limit);
                to = stuck.unwrap_or(to);
            }
            let f = to.round().clamp(0.0, len as f64) as i64;
            let wa = cx.comp.work_area;
            let (a0, b0) = (fr.time_to_frame(wa[0]), fr.time_to_frame(wa[1]));
            let (a, b) = if *end {
                (a0, f.max(a0 + 1))
            } else {
                (f.min(b0 - 1), b0)
            };
            if (a, b) != (a0, b0) {
                cx.edits.push((
                    Command::SetWorkArea {
                        comp: cx.comp_id,
                        range: [fr.frame_to_time(a), fr.frame_to_time(b)],
                    },
                    Some(*gesture),
                ));
            }
        }
        Drag::Bar {
            layer,
            part,
            orig,
            from,
            last,
            gesture,
        } => {
            let Some(held) = orig.iter().find(|b| b.id == *layer) else {
                return;
            };
            let (in0, out0, _) = held.span;
            let stretching = keys.alt && *part != BarPart::Move;
            let mut delta = (frame_now - *from).round() as i64;
            let (fi, fo) = (fr.time_to_frame(in0), fr.time_to_frame(out0));
            if snapping {
                let own = |id: Id| orig.iter().any(|b| b.id == id);
                let more = [*cx.frame, area[0], area[1]];
                let mut pts = reach::ends(comp, len, &own, more);
                if keys.shift {
                    // What is in them stays where it is if they are trimmed.
                    let gone = |id: Id| (*part == BarPart::Move || stretching) && own(id);
                    pts.extend(reach::sticky(st, geo, comp, rows, &gone, None));
                }
                let ends: &[i64] = match part {
                    BarPart::Move => &[fi, fo],
                    BarPart::In => &[fi],
                    BarPart::Out => &[fo],
                };
                // The end closest to something to snap to decides.
                let best = ends
                    .iter()
                    .filter_map(|e| {
                        let x = (e + delta) as f64;
                        snap_to(x, &pts, limit).map(|s| (s - x, s))
                    })
                    .min_by(|a, b| a.0.abs().total_cmp(&b.0.abs()));
                if let Some((d, at)) = best {
                    delta += d.round() as i64;
                    stuck = keys.shift.then_some(at);
                }
            }
            // So much of each layer stays in the composition that it can be taken again.
            let keep = f64::from(STAYS / geo.ppf).ceil().max(1.0) as i64;
            let room = |was: &(Time, Time, Time)| bounds(fr, *was, *part, len, keep);
            if *part == BarPart::Move {
                // All of them stop where the first one has to.
                let wanted = delta;
                for [least, most] in orig.iter().map(|b| room(&b.span)) {
                    delta = delta.clamp(least, most);
                }
                stuck = stuck.filter(|_| delta == wanted);
            }
            // The one under the pointer says how much longer or shorter all of them get.
            let long = held.frames(fr);
            let [least, most] = room(&held.span);
            let pulled = delta.clamp(least, most);
            let longer = if *part == BarPart::In {
                -pulled
            } else {
                pulled
            };
            let ratio = [(long + longer).max(1), long];
            let now = (delta, stretching && delta != 0);
            if now != *last {
                *last = now;
                let there = orig.iter().filter(|b| comp.layers.contains_key(&b.id));
                let commands = there.map(|b| {
                    let (at, [least, most]) = (cx.at(b.id), room(&b.span));
                    if now.1 {
                        return b.stretched(at, fr, *part, ratio, [least, most]);
                    }
                    let (in_point, out_point, start_time) =
                        keyboard::retimed(fr, b.span, *part, delta.clamp(least, most));
                    Command::SetTiming {
                        at,
                        in_point,
                        out_point,
                        start_time,
                        stretch: b.layer.stretch,
                    }
                });
                let label = match now.1 {
                    true => "cmd-time-stretch",
                    false => "cmd-layer-timing",
                };
                let timing = Command::Batch {
                    label: label.into(),
                    commands: commands.collect(),
                };
                cx.edits.push((timing, Some(*gesture)));
            }
            if stretching {
                let s = ops::stretch_to_fit(held.layer.stretch, ratio[0], ratio[1]);
                let percent = f64::from(s.num.abs()) / f64::from(s.den) * 100.0;
                let edge = if *part == BarPart::In { fi } else { fo };
                let time = ruler::short_time(edge + pulled + comp.settings.first_frame(), fr);
                reach::show_tag(ui, geo, q, format!("{time}  {percent:.0} %"));
            }
        }
        Drag::Keys {
            from,
            grab,
            last,
            orig,
            picked,
            gesture,
        } => {
            let mut to = *grab + (frame_now - *from).round() as i64;
            if keys.shift {
                let mut points = reach::ends(comp, len, &none, [*cx.frame, area[0], area[1]]);
                let moving = Some((orig.as_slice(), &*picked));
                points.extend(reach::sticky(st, geo, comp, rows, &none, moving));
                stuck = snap_to(*grab as f64 + frame_now - *from, &points, limit);
                to = stuck.map_or(to, |f| f as i64);
            }
            if let Some(span) = Span::of(comp, orig, picked) {
                let pull = Pull::new(comp, span, *grab, to, keys.alt);
                let copy = keys.command && pull != Pull::Move(0);
                if (pull, copy) != *last {
                    *last = (pull, copy);
                    let there = placed(cx.comp_id, comp, orig, picked, pull.label(), copy, |g| {
                        (pull.frame(g.frame), pull.key(g))
                    });
                    if let Some((command, now)) = there {
                        cx.edits.push((command, Some(*gesture)));
                        // Those of a locked layer stay where they are, and selected.
                        let held = |r: &&KeyRef| {
                            let l = comp.layers.get(&r.layer);
                            l.is_none_or(|l| l.switches.lock)
                        };
                        st.keys = picked.iter().filter(held).cloned().chain(now).collect();
                    }
                }
                let at = pull.frame(*grab);
                stuck = stuck.filter(|f| *f == at as f64);
                let start = cx.comp.settings.first_frame();
                let time = ruler::short_time(at + start, fr);
                let what = match pull {
                    Pull::Move(delta) => format!("{delta:+}"),
                    Pull::Stretch { by, .. } => format!("{:.0} %", by * 100.0),
                };
                reach::show_tag(ui, geo, q, format!("{time}  {what}"));
            }
            widgets::explain(ui.ctx(), "hint-key");
            if keys.command {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Copy);
            } else if keys.alt {
                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
            }
        }
        Drag::Marquee(m) => {
            if !m.go(ui, st, geo, comp, q, rows) {
                return;
            }
        }
        Drag::Marker(m) => {
            let mut points = reach::ends(comp, len, &none, [*cx.frame, area[0], area[1]]);
            if keys.shift {
                points.extend(reach::sticky(st, geo, comp, rows, &none, None));
                // The markers are the last ones, and this one is among them.
                if let Some(own) = points.iter().rposition(|f| *f == m.frame() as f64) {
                    points.swap_remove(own);
                }
            }
            m.go(cx, frame_now, |f| {
                let to = snapping.then(|| snap_to(f, &points, limit)).flatten();
                stuck = to.filter(|_| keys.shift);
                to
            });
        }
        Drag::Navigator { grab } => {
            let k = len as f64 / f64::from(geo.nav.width().max(1.0));
            st.start = f64::from(q.x - geo.nav.left()) * k - *grab;
            st.hold(geo.time.width(), extent(cx.comp, len));
        }
    }
    if let Some(f) = stuck {
        reach::show_line(ui, geo, f);
    }
    st.drag = Some(drag);
}
