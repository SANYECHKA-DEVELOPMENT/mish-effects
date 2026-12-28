// SPDX-License-Identifier: GPL-3.0-only
//! What the menu and the keyboard do with selected keyframes besides easing them: play them
//! backwards, there and back, space them evenly, let layers begin one after another; select more
//! of them, and set one here.

use super::moving::{MOVED, Orig, Span, each, placed, with_selected_keys};
use super::*;
use mish_anim::keys::{backwards, settle, with_key};
use mish_core::Interp;
use std::collections::HashMap;

/// What is done with the selected keyframes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Assist {
    /// All of them together, played backwards in the time they take.
    Reverse,
    /// The way back after them, as it was there.
    Back,
    /// Those of each property at equal distances between its first and last one.
    Even,
    /// Those of each layer this many frames later than those of the one above it. Within one
    /// layer, those of each property.
    Stagger(i64),
}

/// The selected keyframes with this done to them, as a command. They stay selected.
pub fn assist(comp_id: Id, comp: &Comp, st: &mut TimelineState, how: Assist) -> Option<Command> {
    let mut keys = st.keys.clone();
    keys.retain(|r| comp.layers.get(&r.layer).is_some_and(|l| !l.switches.lock));
    let orig = with_selected_keys(comp, &keys);
    let span = Span::of(comp, &orig, &keys)?;
    let (command, now) = match how {
        Assist::Reverse => {
            if span.first == span.last {
                return None;
            }
            let label = "cmd-reverse-keyframes";
            placed(comp_id, comp, &orig, &keys, label, false, |g| {
                let to = span.first + span.last - g.frame;
                (to, backwards(g.prop, g.index))
            })?
        }
        Assist::Back => {
            if span.first == span.last {
                return None;
            }
            let there = there_and_back(comp, &orig, &keys, span);
            (batch(comp_id, "cmd-back-keyframes", there.0), there.1)
        }
        Assist::Even => {
            let places = even(comp, &orig, &keys)?;
            placed(
                comp_id,
                comp,
                &orig,
                &keys,
                "cmd-even-keyframes",
                false,
                |g| {
                    let to = places[g.nth].get(&g.index);
                    (to.copied().unwrap_or(g.frame), g.key())
                },
            )?
        }
        Assist::Stagger(step) => {
            let turns = turns(comp, &orig);
            if turns.iter().all(|t| *t == 0) {
                return None;
            }
            // All of it or nothing: with one of them stopped, the steps would not be equal.
            let end = (comp.settings.duration_frames() - 1).max(0);
            let mut fits = true;
            let moved = placed(comp_id, comp, &orig, &keys, MOVED, false, |g| {
                (g.frame + step * turns[g.nth], g.key())
            })?;
            let fr = comp.settings.frame_rate;
            for r in &moved.1 {
                let l = comp.layers.get(&r.layer)?;
                let f = fr.time_to_frame(comp_time(l, r.time));
                fits &= (span.first.min(0)..=span.last.max(end)).contains(&f);
            }
            if !fits {
                return None;
            }
            moved
        }
    };
    st.keys.retain(|r| !keys.contains(r));
    st.keys.extend(now);
    Some(command)
}

/// A property as it will be, with its layer and path.
type Placed = (Id, Vec<String>, Property);

fn batch(comp: Id, label: &str, props: Vec<Placed>) -> Command {
    let set = |(layer, path, prop)| Command::SetProperty {
        at: LayerRef { comp, layer },
        path,
        prop,
    };
    Command::Batch {
        label: label.into(),
        commands: props.into_iter().map(set).collect(),
    }
}

/// The way back after the last keyframe of `span`, property by property.
fn there_and_back(
    comp: &Comp,
    orig: &Orig,
    picked: &BTreeSet<KeyRef>,
    span: Span,
) -> (Vec<Placed>, BTreeSet<KeyRef>) {
    let fr = comp.settings.frame_rate;
    let (mut out, mut now) = (Vec::new(), picked.clone());
    each(comp, orig, picked, |l, going| {
        let Some(end) = going.last() else {
            return;
        };
        let mut next = end.prop.clone();
        // It was the last one there and has a neighbour now: what followed from there being
        // none is written out.
        settle(&mut next, end.index);
        let turns = end.frame == span.last;
        let mut turn = next.keys[end.index].clone();
        let mut copies: Vec<_> = going.iter().map(|g| backwards(&next, g.index)).collect();
        if let Some(back) = copies.last_mut() {
            if turns {
                turn.out_interp = back.out_interp;
                turn.out_ease.clone_from(&back.out_ease);
                turn.spatial_out = back.spatial_out;
            } else {
                // It waits for the others to get to the end.
                turn.out_interp = Interp::Linear;
                turn.spatial_out = [0.0; 3];
                back.in_interp = Interp::Linear;
                back.spatial_in = [0.0; 3];
            }
        }
        next.keys.set(end.index, turn);
        for (g, mut key) in going.iter().zip(copies) {
            if g.frame == span.last {
                continue;
            }
            key.time = layer_time(l, fr.frame_to_time(2 * span.last - g.frame));
            now.insert(KeyRef {
                layer: g.layer,
                path: g.path.to_vec(),
                time: key.time,
            });
            next.set_key(key);
        }
        out.push((end.layer, end.path.to_vec(), next));
    });
    (out, now)
}

/// The frame of each picked keyframe, by its number, with equal steps between those of a
/// property. None if they are so already.
fn even(comp: &Comp, orig: &Orig, picked: &BTreeSet<KeyRef>) -> Option<Vec<HashMap<usize, i64>>> {
    let mut out = vec![HashMap::new(); orig.len()];
    let mut changed = false;
    each(comp, orig, picked, |_, going| {
        let ([first, .., last], steps) = (&going[..], going.len().saturating_sub(1) as i64) else {
            return;
        };
        let (from, long) = (first.frame, last.frame - first.frame);
        // Each needs a frame of its own.
        if long < steps {
            return;
        }
        for (n, g) in going.iter().enumerate() {
            let part = n as f64 / steps as f64;
            let to = from + (long as f64 * part).round() as i64;
            changed |= to != g.frame;
            out[g.nth].insert(g.index, to);
        }
    });
    changed.then_some(out)
}

/// Whose turn each of the properties is: that of its layer from the top down, or its own if all
/// are of one layer.
fn turns(comp: &Comp, orig: &Orig) -> Vec<i64> {
    let layers: BTreeSet<Id> = orig.iter().map(|(l, ..)| *l).collect();
    let mut order: Vec<usize> = (0..orig.len()).collect();
    if layers.len() > 1 {
        let own = comp.order.iter().filter(|l| layers.contains(l));
        let own: HashMap<Id, i64> = own.zip(0..).map(|(l, n)| (*l, n)).collect();
        let turn = |n: usize| own.get(&orig[n].0).copied().unwrap_or(0);
        return order.into_iter().map(turn).collect();
    }
    let layer = layers.first().and_then(|l| comp.layers.get(l));
    let shown = layer.map(all_props).unwrap_or_default();
    let place = |n: &usize| shown.iter().position(|(_, p)| *p == orig[*n].1);
    order.sort_by_key(place);
    let mut out = vec![0; orig.len()];
    for (turn, n) in (0..).zip(order) {
        out[n] = turn;
    }
    out
}

/// Which keyframes to select besides those that are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum More {
    /// All of the properties that have a selected one.
    All,
    /// Those before the last selected one of a property.
    Before,
    /// Those after the first one.
    After,
    /// Those with a value that a selected one has.
    Equal,
}

pub fn select_more(comp: &Comp, st: &mut TimelineState, what: More) {
    let picked = st.keys.clone();
    let places: BTreeSet<_> = picked.iter().map(|r| (r.layer, &r.path)).collect();
    for (layer, path) in places {
        let l = comp.layers.get(&layer);
        let Some(prop) = l.and_then(|l| l.props.get(path)) else {
            continue;
        };
        let own = picked
            .iter()
            .filter(|r| r.layer == layer && r.path == *path);
        let own: Vec<usize> = own.filter_map(|r| prop.key_at(r.time)).collect();
        let (Some(first), Some(last)) = (own.iter().min(), own.iter().max()) else {
            continue;
        };
        let wanted = |i: usize| match what {
            More::All => true,
            More::Before => i <= *last,
            More::After => i >= *first,
            More::Equal => own
                .iter()
                .any(|o| prop.keys[*o].value == prop.keys[i].value),
        };
        let all = prop.keys.iter().enumerate().filter(|(i, _)| wanted(*i));
        st.keys.extend(all.map(|(_, k)| KeyRef {
            layer,
            path: path.clone(),
            time: k.time,
        }));
    }
}

/// The properties that a keyframe here is about: the selected ones, or else those of the
/// selected layers that have keyframes.
pub fn key_places(comp: &Comp, st: &TimelineState) -> Vec<(Id, Vec<String>)> {
    let free = |id: &Id| comp.layers.get(id).filter(|l| !l.switches.lock);
    let chosen = st.props.iter().filter(|(id, path)| {
        let l = free(id);
        l.is_some_and(|l| l.props.get(path).is_some())
    });
    let chosen: Vec<_> = chosen.cloned().collect();
    if !chosen.is_empty() {
        return chosen;
    }
    let layers = st.selected.iter().filter_map(|id| Some((*id, free(id)?)));
    let all = layers.flat_map(|(id, l)| {
        let props = all_props(l).into_iter();
        let moving = props.filter(|(_, p)| l.props.get(p).is_some_and(|p| p.is_animated()));
        moving.map(move |(_, path)| (id, path))
    });
    all.collect()
}

/// A keyframe at `frame` for each of `places`, which leaves the motion as it is. If all of them
/// have one there, they lose it, and the last one of a property leaves its value.
pub fn key_here(
    comp_id: Id,
    comp: &Comp,
    st: &mut TimelineState,
    places: &[(Id, Vec<String>)],
    frame: i64,
) -> Option<Command> {
    let fr = comp.settings.frame_rate;
    let mut found = Vec::new();
    for (id, path) in places {
        let Some(l) = comp.layers.get(id).filter(|l| !l.switches.lock) else {
            continue;
        };
        if let Some(prop) = l.props.get(path) {
            let here = |t: Time| fr.time_to_frame(comp_time(l, t)) == frame;
            let own: Vec<Time> = prop
                .keys
                .iter()
                .map(|k| k.time)
                .filter(|t| here(*t))
                .collect();
            found.push((*id, l, path, prop, own));
        }
    }
    let take = found.iter().all(|(.., own)| !own.is_empty());
    let mut out = Vec::new();
    for (id, l, path, prop, own) in found {
        let next = if take {
            let mut next = prop.clone();
            let gone: Vec<_> = own.iter().filter_map(|t| next.remove_key(*t)).collect();
            if let Some(k) = gone.last().filter(|_| next.keys.is_empty()) {
                next.value = k.value.clone();
            }
            let lost = |r: &KeyRef| r.layer == id && r.path == *path && own.contains(&r.time);
            st.keys.retain(|r| !lost(r));
            next
        } else if own.is_empty() {
            with_key(prop, layer_time(l, fr.frame_to_time(frame)))
        } else {
            continue;
        };
        out.push((id, path.clone(), next));
    }
    let label = if take {
        "cmd-delete-keyframe"
    } else {
        "cmd-keyframe"
    };
    (!out.is_empty()).then(|| batch(comp_id, label, out))
}
