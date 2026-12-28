// SPDX-License-Identifier: GPL-3.0-only
//! What the timeline's drags do, as commands for the keyboard: going from layer to layer
//! and from keyframe to keyframe, moving keyframes, and moving or trimming layers to the
//! current time.

use super::moving::{MOVED, Span, placed, with_selected_keys};
use super::*;

/// How a layer meets the current time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Retime {
    /// The layer moves so that it starts here.
    StartHere,
    /// The layer moves so that this is its last frame.
    EndHere,
    TrimStart,
    TrimEnd,
}

/// Select the layer above or below the selected one; the topmost or lowest without one.
pub fn step_layer(comp: &Comp, st: &mut TimelineState, down: bool) {
    let layers: Vec<Id> = rows(comp, st)
        .into_iter()
        .filter(|r| r.kind == RowKind::Layer)
        .map(|r| r.layer)
        .collect();
    let at = |id: &Id| layers.iter().position(|l| l == id);
    // From where the selection was last changed, or from its end in that direction.
    let from = st
        .anchor
        .filter(|a| st.selected.contains(a))
        .and_then(|a| at(&a))
        .or_else(|| {
            let all = st.selected.iter().filter_map(at);
            if down { all.max() } else { all.min() }
        });
    let to = match (from, down) {
        (None, true) => 0,
        (None, false) => layers.len().saturating_sub(1),
        (Some(i), true) => i + 1,
        (Some(i), false) => i.wrapping_sub(1),
    };
    if let Some(id) = layers.get(to) {
        select(st, *id, &[], egui::Modifiers::NONE);
        st.reveal = Some(*id);
    }
}

/// The nearest frame with a keyframe after `frame`, or before it: on the selected layers,
/// or on all of them if none is selected.
pub fn key_frame(comp: &Comp, st: &TimelineState, frame: i64, forward: bool) -> Option<i64> {
    let fr = comp.settings.frame_rate;
    let frames = comp
        .layers
        .iter()
        .filter(|(id, _)| st.selected.is_empty() || st.selected.contains(id))
        .flat_map(|(_, l)| {
            all_props(l)
                .into_iter()
                .filter_map(|(_, p)| l.props.get(&p))
                .flat_map(|p| p.keys.iter())
                .map(|k| fr.time_to_frame(comp_time(l, k.time)))
        })
        .filter(|f| *f >= 0 && *f < comp.settings.duration_frames());
    if forward {
        frames.filter(|f| *f > frame).min()
    } else {
        frames.filter(|f| *f < frame).max()
    }
}

/// Move the selected keyframes by `delta` frames.
pub fn nudge_keys(comp_id: Id, comp: &Comp, st: &mut TimelineState, delta: i64) -> Option<Command> {
    let mut keys = st.keys.clone();
    keys.retain(|r| comp.layers.get(&r.layer).is_some_and(|l| !l.switches.lock));
    let orig = with_selected_keys(comp, &keys);
    let delta = Span::of(comp, &orig, &keys)?.within(comp, delta);
    if delta == 0 {
        return None;
    }
    let (command, now) = placed(comp_id, comp, &orig, &keys, MOVED, false, |g| {
        (g.frame + delta, g.key())
    })?;
    st.keys.retain(|r| !keys.contains(r));
    st.keys.extend(now);
    Some(command)
}

/// A layer's in, out and start times after `part` of its bar moved by `delta` frames.
/// At least one frame stays.
pub(super) fn retimed(
    fr: FrameRate,
    (in0, out0, start0): (Time, Time, Time),
    part: BarPart,
    delta: i64,
) -> (Time, Time, Time) {
    let one = fr.frame_to_time(1);
    let shift = |t: Time| {
        let on_frame = fr.time_to_frame(t);
        let rest = t.0 - fr.frame_to_time(on_frame).0;
        Time(fr.frame_to_time(on_frame + delta).0.saturating_add(rest))
    };
    match part {
        BarPart::Move => (shift(in0), shift(out0), shift(start0)),
        BarPart::In => (shift(in0).min(Time(out0.0 - one.0)), out0, start0),
        BarPart::Out => (in0, shift(out0).max(Time(in0.0 + one.0)), start0),
    }
}

/// Move or trim the selected layers to `frame`.
pub fn retime(
    comp_id: Id,
    comp: &Comp,
    st: &TimelineState,
    frame: i64,
    how: Retime,
) -> Option<Command> {
    let fr = comp.settings.frame_rate;
    let commands: Vec<Command> = st
        .selected
        .iter()
        .filter_map(|id| Some((*id, comp.layers.get(id)?)))
        .filter(|(_, l)| !l.switches.lock)
        .filter_map(|(id, l)| {
            let (first, end) = (fr.time_to_frame(l.in_point), fr.time_to_frame(l.out_point));
            let (part, delta) = match how {
                Retime::StartHere => (BarPart::Move, frame - first),
                Retime::EndHere => (BarPart::Move, frame + 1 - end),
                Retime::TrimStart => (BarPart::In, frame - first),
                Retime::TrimEnd => (BarPart::Out, frame + 1 - end),
            };
            let now = (l.in_point, l.out_point, l.start_time);
            let next = retimed(fr, now, part, delta);
            (next != now).then_some(Command::SetTiming {
                at: LayerRef {
                    comp: comp_id,
                    layer: id,
                },
                in_point: next.0,
                out_point: next.1,
                start_time: next.2,
                stretch: l.stretch,
            })
        })
        .collect();
    (!commands.is_empty()).then(|| Command::Batch {
        label: "cmd-layer-timing".into(),
        commands,
    })
}
