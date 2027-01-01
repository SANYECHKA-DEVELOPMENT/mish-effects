// SPDX-License-Identifier: GPL-3.0-only
//! What an effect hears: the footage that sounds around a moment, and the numbers made of it.

use crate::engine::Media;
use crate::plan::Key;
use mish_core::Id;
use mish_core::project::Footage;
use mish_core::value::Value;
use mish_effects::{Listen, RATE};

/// More samples of a source than that are not read for one picture.
const MOST: f64 = 4e6;
/// Farther than any sound.
const FAR: f64 = 1e9;

/// Footage as it is heard at a moment.
#[derive(Clone, Debug, PartialEq)]
pub struct Heard {
    pub item: Id,
    /// Which file it is, how often it is played and which of its sound tracks, for the key.
    file: (String, u32, Option<Vec<u32>>),
    /// Where in it the moment is, and how many seconds of it go by in one.
    pub seconds: f64,
    pub speed: f64,
    /// Left and right.
    pub gain: [f64; 2],
    /// From when to when it is there, in seconds from the moment.
    pub there: [f64; 2],
}

impl Default for Heard {
    fn default() -> Heard {
        Heard {
            item: Id(0),
            file: Default::default(),
            seconds: 0.0,
            speed: 1.0,
            gain: [1.0; 2],
            there: [-FAR, FAR],
        }
    }
}

fn gain_of(db: f64) -> f64 {
    if db <= -192.0 {
        0.0
    } else {
        10f64.powf(db / 20.0)
    }
}

impl Heard {
    /// The same through a layer that is there from when to when, in seconds from the moment, is so
    /// loud and plays its source at a speed. None if nothing is heard of it.
    pub(crate) fn through(
        self,
        there: [f64; 2],
        level: Option<&Value>,
        speed: f64,
    ) -> Option<Heard> {
        let gain = match level {
            Some(Value::Vec2(db)) => db.map(gain_of),
            Some(Value::Scalar(db)) => [gain_of(*db); 2],
            _ => [1.0; 2],
        };
        let [a, b] = there.map(|v| v / self.speed);
        let made = Heard {
            speed: self.speed * speed,
            gain: [self.gain[0] * gain[0], self.gain[1] * gain[1]],
            there: [self.there[0].max(a.min(b)), self.there[1].min(a.max(b))],
            ..self
        };
        let all = [made.speed, made.gain[0], made.gain[1]];
        let finite = all.iter().chain(&made.there).all(|v| v.is_finite());
        let heard = made.speed.abs() > 1e-6 && made.gain.iter().any(|g| *g > 0.0);
        (finite && heard && made.there[0] < made.there[1]).then_some(made)
    }

    /// The footage that is heard so.
    pub(crate) fn of(self, item: Id, footage: &Footage, seconds: f64) -> Heard {
        let file = crate::footage::source_path(footage).to_owned();
        Heard {
            item,
            file: (file, footage.loops, footage.sound_tracks.clone()),
            seconds: seconds.clamp(-FAR, FAR),
            ..self
        }
    }

    pub(crate) fn key(&self, k: &mut Key) {
        k.u64(self.item.0);
        k.str(&self.file.0);
        k.u64(self.file.1.into());
        if let Some(tracks) = &self.file.2 {
            k.u64(tracks.len() as u64);
            tracks.iter().for_each(|t| k.u64((*t).into()));
        }
        k.f64s(&[self.seconds, self.speed]);
        k.f64s(&self.gain);
        k.f64s(&self.there);
    }

    /// Adds it to `out`, left and right in turns, with the moment in the middle. False if it could
    /// not be read.
    fn add_to(&self, out: &mut [f32], media: &dyn Media) -> bool {
        let n = out.len() / 2;
        let rate = f64::from(RATE);
        let from = |i: usize| (i as f64 - (n / 2) as f64) / rate;
        let place = |i: usize| (self.seconds + from(i) * self.speed) * rate;
        let ends = [place(0), place(n - 1)];
        let low = ends[0].min(ends[1]).floor();
        let long = ends[0].max(ends[1]) - low;
        if long > MOST {
            return true;
        }
        let mut own = vec![0.0f32; 2 * (long as usize + 3)];
        let good = media.sound(self.item, low as i64, &mut own);
        for (i, o) in out.chunks_exact_mut(2).enumerate() {
            let t = from(i);
            if t < self.there[0] || t >= self.there[1] {
                continue;
            }
            let p = (place(i) - low).max(0.0);
            let (k, part) = (p as usize, p.fract() as f32);
            for (side, o) in o.iter_mut().enumerate() {
                let [a, b] = [k, k + 1].map(|k| own.get(2 * k + side).copied().unwrap_or(0.0));
                *o += (a + (b - a) * part) * self.gain[side] as f32;
            }
        }
        good
    }
}

/// What is shown of all that is heard, and if all of it could be read.
pub(crate) fn numbers(l: &Listen, all: &[Heard], media: &dyn Media) -> (Vec<f32>, bool) {
    let mut out = vec![0.0; 2 * l.samples()];
    let mut good = true;
    for h in all {
        good &= h.add_to(&mut out, media);
    }
    (l.numbers(&out), good)
}
