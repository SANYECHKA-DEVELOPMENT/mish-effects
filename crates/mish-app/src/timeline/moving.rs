// SPDX-License-Identifier: GPL-3.0-only
//! Selected keyframes at other times: moved, stretched, copied. What the pointer, the keyboard
//! and the menu do with them comes down to [`placed`].

use super::*;
use mish_core::Keyframe;

/// Properties with selected keyframes, as they were when it began.
pub(super) type Orig = [(Id, Vec<String>, Property)];

pub(super) const MOVED: &str = "cmd-move-keyframes";
pub(super) const SCALED: &str = "cmd-scale-keyframes";

/// Every property with a selected key, as it is now. Those of locked layers stay out of it: one
/// of them would have the whole change refused, also for the others.
pub(super) fn with_selected_keys(
    comp: &Comp,
    keys: &BTreeSet<KeyRef>,
) -> Vec<(Id, Vec<String>, Property)> {
    let mut out: Vec<(Id, Vec<String>, Property)> = Vec::new();
    for r in keys {
        // They are in order: those of a property follow each other.
        if out
            .last()
            .is_some_and(|(a, b, _)| *a == r.layer && *b == r.path)
        {
            continue;
        }
        let layer = comp.layers.get(&r.layer).filter(|l| !l.switches.lock);
        if let Some(p) = layer.and_then(|l| l.props.get(&r.path)) {
            out.push((r.layer, r.path.clone(), p.clone()));
        }
    }
    out
}

/// A picked keyframe: the property it is in, its number there, and the frame at which it is
/// reached.
pub(super) struct Going<'a> {
    /// Which one of `orig` that is.
    pub nth: usize,
    pub layer: Id,
    pub path: &'a [String],
    pub prop: &'a Property,
    pub index: usize,
    pub frame: i64,
    picked: &'a HashSet<Time>,
}

impl Going<'_> {
    pub fn key(&self) -> Keyframe {
        self.prop.keys[self.index].clone()
    }

    fn goes(&self, index: Option<usize>) -> bool {
        let key = index.and_then(|i| self.prop.keys.get(i));
        key.is_some_and(|k| self.picked.contains(&k.time))
    }

    /// Whether the keyframes before and after it in the property are picked too.
    pub fn beside(&self) -> [bool; 2] {
        [self.index.checked_sub(1), Some(self.index + 1)].map(|i| self.goes(i))
    }
}

/// Every picked keyframe of `orig`, property by property.
pub(super) fn each<'a>(
    comp: &'a Comp,
    orig: &'a Orig,
    picked: &BTreeSet<KeyRef>,
    mut f: impl FnMut(&'a Layer, Vec<Going<'_>>),
) {
    let fr = comp.settings.frame_rate;
    for (nth, (layer, path, prop)) in orig.iter().enumerate() {
        let Some(l) = comp.layers.get(layer) else {
            continue;
        };
        let own = picked
            .iter()
            .filter(|r| r.layer == *layer && r.path == *path);
        let picked: HashSet<Time> = own.map(|r| r.time).collect();
        let all = prop.keys.iter().all(|k| picked.contains(&k.time));
        let times = mish_anim::key_times(prop);
        let going = prop.keys.iter().zip(times).enumerate();
        let going = going.filter(|(_, (k, _))| picked.contains(&k.time));
        let going = going.map(|(index, (k, reached))| {
            // One that roves is where the motion reaches it, unless all of them go.
            let from = if k.roving && !all { reached } else { k.time };
            Going {
                nth,
                layer: *layer,
                path,
                prop,
                index,
                frame: fr.time_to_frame(comp_time(l, from)),
                picked: &picked,
            }
        });
        f(l, going.collect());
    }
}

/// The command that puts the picked keyframes of `orig` where `to` says, as `to` says, and
/// which ones they are then. They land on top of others at the same time, as in a paste. With
/// `stay` those that were there stay, and copies of them go.
pub(super) fn placed(
    comp_id: Id,
    comp: &Comp,
    orig: &Orig,
    picked: &BTreeSet<KeyRef>,
    label: &str,
    stay: bool,
    to: impl Fn(&Going<'_>) -> (i64, Keyframe),
) -> Option<(Command, BTreeSet<KeyRef>)> {
    let fr = comp.settings.frame_rate;
    let mut commands = Vec::new();
    let mut now = BTreeSet::new();
    each(comp, orig, picked, |l, going| {
        let Some(first) = going.first() else {
            return;
        };
        let (prop, path) = (first.prop, first.path.to_vec());
        let mut next = prop.clone();
        if !stay {
            mish_core::vector::retain(&mut next.keys, |k| !first.picked.contains(&k.time));
        }
        let whole = !stay && going.len() == prop.keys.len();
        for g in &going {
            let (frame, mut key) = to(g);
            // A roving keyframe has no time of its own; moved without the others, it gets the
            // one at which it was reached.
            key.roving &= whole;
            key.time = layer_time(l, fr.frame_to_time(frame));
            now.insert(KeyRef {
                layer: g.layer,
                path: path.clone(),
                time: key.time,
            });
            next.set_key(key);
        }
        commands.push(Command::SetProperty {
            at: LayerRef {
                comp: comp_id,
                layer: first.layer,
            },
            path,
            prop: next,
        });
    });
    let command = Command::Batch {
        label: label.into(),
        commands,
    };
    (!now.is_empty()).then_some((command, now))
}

/// How the picked keyframes lie in time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Span {
    pub first: i64,
    pub last: i64,
    /// The fewest frames from one of a property to the next.
    gap: i64,
}

impl Span {
    pub fn of(comp: &Comp, orig: &Orig, picked: &BTreeSet<KeyRef>) -> Option<Span> {
        let mut span: Option<Span> = None;
        each(comp, orig, picked, |_, going| {
            for (n, g) in going.iter().enumerate() {
                let s = span.get_or_insert(Span {
                    first: g.frame,
                    last: g.frame,
                    gap: i64::MAX,
                });
                s.first = s.first.min(g.frame);
                s.last = s.last.max(g.frame);
                if n > 0 {
                    s.gap = s.gap.min(g.frame - going[n - 1].frame);
                }
            }
        });
        span
    }

    /// How far they can go of `delta` frames: none leaves the composition. One that is outside
    /// already may come nearer, but goes no farther.
    pub fn within(&self, comp: &Comp, delta: i64) -> i64 {
        let end = (comp.settings.duration_frames() - 1).max(0);
        delta.clamp((-self.first).min(0), (end - self.last).max(0))
    }

    /// The one at `grab` pulled to `to`, and the others with it in proportion: the frame that
    /// stays, which is the end farther from it, and how many times as long all of it gets. No
    /// keyframe leaves the composition, and no two of a property come together. None if they
    /// are all at one time.
    pub fn stretch(&self, comp: &Comp, grab: i64, to: i64) -> Option<(i64, f64)> {
        if self.first == self.last {
            return None;
        }
        let from_end = grab - self.first >= self.last - grab;
        let (anchor, other) = match from_end {
            true => (self.first, self.last),
            false => (self.last, self.first),
        };
        let end = (comp.settings.duration_frames() - 1).max(0);
        let edge = if from_end {
            end.max(other)
        } else {
            other.min(0)
        };
        let most = (edge - anchor) as f64 / (other - anchor) as f64;
        // A frame apart they stay apart, however they are rounded.
        let least = (1.0 + 1e-9) / self.gap.max(1) as f64;
        let by = (to - anchor) as f64 / (grab - anchor) as f64;
        Some((anchor, by.max(least.min(1.0)).min(most)))
    }
}

/// `frame` in what is `by` times as long as it was, with `anchor` where it was.
pub(super) fn stretched(frame: i64, anchor: i64, by: f64) -> i64 {
    anchor + ((frame - anchor) as f64 * by).round() as i64
}

/// The keyframe in a motion that takes `by` times as long: slower by as much, on the sides
/// where the next one comes along.
pub(super) fn slower(g: &Going<'_>, by: f64) -> Keyframe {
    let mut key = g.key();
    let [before, after] = g.beside();
    let both = key.continuous && (before || after);
    for (eases, along) in [(&mut key.in_ease, before), (&mut key.out_ease, after)] {
        if along || both {
            eases.iter_mut().for_each(|e| e.speed /= by);
        }
    }
    key
}

/// What a drag of keyframes does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Pull {
    Move(i64),
    Stretch { anchor: i64, by: f64 },
}

impl Pull {
    /// The one at `grab` was taken to `to`, with the others in proportion or as they are.
    pub fn new(comp: &Comp, span: Span, grab: i64, to: i64, in_proportion: bool) -> Pull {
        let stretch = in_proportion.then(|| span.stretch(comp, grab, to));
        match stretch.flatten() {
            Some((_, 1.0)) => Pull::Move(0),
            Some((anchor, by)) => Pull::Stretch { anchor, by },
            None => Pull::Move(span.within(comp, to - grab)),
        }
    }

    /// Where a keyframe goes.
    pub fn frame(&self, frame: i64) -> i64 {
        match *self {
            Pull::Move(delta) => frame + delta,
            Pull::Stretch { anchor, by } => stretched(frame, anchor, by),
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Pull::Move(_) => MOVED,
            Pull::Stretch { .. } => SCALED,
        }
    }

    pub fn key(&self, g: &Going<'_>) -> Keyframe {
        match *self {
            Pull::Move(_) => g.key(),
            Pull::Stretch { by, .. } => slower(g, by),
        }
    }
}
