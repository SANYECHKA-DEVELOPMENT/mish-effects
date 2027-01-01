// SPDX-License-Identifier: GPL-3.0-only
//! Where the time of a frame goes: each layer, and each effect of it, drawn and waited for on
//! its own.
//!
//! An engine that profiles waits for the graphics card after every one of them, so it
//! needs a device to itself: on the window's device it would hold the window up.

use mish_core::Id;
use std::time::{Duration, Instant};

/// The time of one layer, with what it is made of: its source, masks, matte, and all that
/// a nested composition draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayerTime {
    /// The layer of the profiled composition. The layers of a collapsed composition count
    /// as the layer that holds it.
    pub layer: Id,
    /// Preparation: reading and decoding footage, laying out text, the coverage of paths.
    pub cpu: Duration,
    /// Drawing, from handing the work over until it is done.
    pub gpu: Duration,
}

impl LayerTime {
    pub fn total(&self) -> Duration {
        self.cpu + self.gpu
    }
}

/// The time of one effect, with what else it reads: another layer, other moments, a sound.
/// It is a part of the time of its layer, or of the layer that this one is the matte of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EffectTime {
    /// The layer that has the effect.
    pub layer: Id,
    pub effect: Id,
    /// As in [`LayerTime`].
    pub cpu: Duration,
    pub gpu: Duration,
}

impl EffectTime {
    pub fn total(&self) -> Duration {
        self.cpu + self.gpu
    }
}

/// A frame taken apart.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Profile {
    /// Bottom layer first; a layer that draws nothing in this frame is not here.
    pub layers: Vec<LayerTime>,
    /// In the order they are drawn. One that is off, or does nothing in this frame, is not here,
    /// nor are those inside a nested composition that is drawn as a picture.
    pub effects: Vec<EffectTime>,
    /// False if footage could not be read.
    pub complete: bool,
}

impl Profile {
    pub fn total(&self) -> Duration {
        self.layers.iter().map(LayerTime::total).sum()
    }

    pub fn of(&self, layer: Id) -> Option<LayerTime> {
        self.layers.iter().copied().find(|t| t.layer == layer)
    }

    pub fn of_effect(&self, layer: Id, effect: Id) -> Option<EffectTime> {
        let mut all = self.effects.iter().copied();
        all.find(|t| (t.layer, t.effect) == (layer, effect))
    }

    fn add_effect(&mut self, t: EffectTime) {
        let same = |e: &&mut EffectTime| (e.layer, e.effect) == (t.layer, t.effect);
        match self.effects.iter_mut().find(same) {
            Some(e) => {
                e.cpu += t.cpu;
                e.gpu += t.gpu;
            }
            None => self.effects.push(t),
        }
    }

    fn add(&mut self, t: LayerTime) {
        match self.layers.iter_mut().find(|l| l.layer == t.layer) {
            Some(l) => {
                l.cpu += t.cpu;
                l.gpu += t.gpu;
            }
            None => self.layers.push(t),
        }
    }

    /// The middle of several frames, layer by layer and effect by effect: one frame alone may
    /// have been disturbed. Only what the first one has.
    pub fn median(all: &[Profile]) -> Profile {
        let Some(first) = all.first() else {
            return Profile::default();
        };
        let layers = first.layers.iter().map(|l| {
            let mut v: Vec<LayerTime> = all.iter().filter_map(|p| p.of(l.layer)).collect();
            v.sort_by_key(LayerTime::total);
            v[v.len() / 2]
        });
        let effects = first.effects.iter().map(|e| {
            let own = all.iter().filter_map(|p| p.of_effect(e.layer, e.effect));
            let mut v: Vec<EffectTime> = own.collect();
            v.sort_by_key(EffectTime::total);
            v[v.len() / 2]
        });
        Profile {
            layers: layers.collect(),
            effects: effects.collect(),
            complete: all.iter().all(|p| p.complete),
        }
    }
}

/// The stopwatch of a render.
#[derive(Debug)]
pub(crate) struct Clock {
    pub profile: Profile,
    /// What handing over nothing and waiting for it takes; not the layer's fault.
    pub idle: Duration,
    start: Instant,
    /// How many compositions deep the render is. Only the outermost is taken apart.
    depth: u32,
    /// What the layer has taken so far: preparation and drawing.
    so_far: [Duration; 2],
}

impl Clock {
    pub fn new(idle: Duration) -> Clock {
        Clock {
            profile: Profile::default(),
            idle,
            start: Instant::now(),
            depth: 0,
            so_far: [Duration::ZERO; 2],
        }
    }

    /// A composition begins.
    pub fn enter(&mut self) {
        self.depth += 1;
    }

    /// It is done.
    pub fn leave(&mut self) {
        self.depth -= 1;
    }

    /// What is drawn now belongs to the composition that is taken apart, not to one inside it.
    pub fn is_outermost(&self) -> bool {
        self.depth == 1
    }

    /// The next layer begins now.
    pub fn restart(&mut self) {
        self.so_far = [Duration::ZERO; 2];
        self.start = Instant::now();
    }

    /// A part of a layer is recorded: `finish` hands it over and waits. Gives what it took.
    pub fn part(&mut self, finish: impl FnOnce()) -> [Duration; 2] {
        let cpu = self.start.elapsed();
        let handed = Instant::now();
        finish();
        let gpu = handed.elapsed().saturating_sub(self.idle);
        self.so_far[0] += cpu;
        self.so_far[1] += gpu;
        self.start = Instant::now();
        [cpu, gpu]
    }

    /// An effect is recorded, and nothing else since the last part.
    pub fn effect(&mut self, layer: Id, effect: Id, finish: impl FnOnce()) {
        let [cpu, gpu] = self.part(finish);
        self.profile.add_effect(EffectTime {
            layer,
            effect,
            cpu,
            gpu,
        });
    }

    /// The last part of a layer is recorded.
    pub fn lap(&mut self, layer: Id, finish: impl FnOnce()) {
        self.part(finish);
        let [cpu, gpu] = self.so_far;
        self.profile.add(LayerTime { layer, cpu, gpu });
        self.restart();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(layer: u64, cpu: u64, gpu: u64) -> LayerTime {
        LayerTime {
            layer: Id(layer),
            cpu: Duration::from_millis(cpu),
            gpu: Duration::from_millis(gpu),
        }
    }

    #[test]
    fn parts_of_a_layer_add_up() {
        let mut p = Profile::default();
        for l in [t(1, 1, 2), t(2, 0, 5), t(1, 10, 20)] {
            p.add(l);
        }
        assert_eq!(p.layers, [t(1, 11, 22), t(2, 0, 5)]);
        assert_eq!(p.total(), Duration::from_millis(38));
    }

    #[test]
    fn an_effect_is_a_part_of_its_layer() {
        let wait = || std::thread::sleep(Duration::from_millis(3));
        let mut c = Clock::new(Duration::ZERO);
        c.restart();
        // The layer itself, two effects, and laying it over the others.
        c.part(wait);
        c.effect(Id(1), Id(7), wait);
        c.effect(Id(1), Id(8), wait);
        c.lap(Id(1), wait);
        c.lap(Id(2), || ());
        let p = &c.profile;
        let of = |e| p.of_effect(Id(1), Id(e)).expect("timed").total();
        let layer = p.of(Id(1)).expect("timed").total();
        assert!(of(7) >= Duration::from_millis(3));
        assert!(layer >= of(7) + of(8) + Duration::from_millis(6));
        // The next one begins at nothing, and has no effects.
        assert!(p.of(Id(2)).expect("timed").total() < layer);
        assert_eq!(p.effects.len(), 2);
        assert_eq!(p.of_effect(Id(2), Id(7)), None);
    }

    #[test]
    fn the_median_ignores_a_disturbed_frame() {
        let frame = |ms| Profile {
            layers: vec![t(1, 0, ms)],
            effects: vec![EffectTime {
                layer: Id(1),
                effect: Id(9),
                cpu: Duration::ZERO,
                gpu: Duration::from_millis(ms),
            }],
            complete: true,
        };
        let mut all = [frame(4), frame(90), frame(5)];
        assert_eq!(Profile::median(&all), frame(5));
        // A layer that ended before the other frames has what the first one says.
        all[0].layers.push(t(2, 1, 1));
        assert_eq!(Profile::median(&all).of(Id(2)), Some(t(2, 1, 1)));
        assert_eq!(Profile::median(&[]), Profile::default());
    }
}
