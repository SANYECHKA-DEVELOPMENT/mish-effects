// SPDX-License-Identifier: GPL-3.0-only
//! How a camera moved, from everything that is in the picture: what most of it does together.
//!
//! A picture is compared with an earlier one for as long as much of that is still seen, and not
//! with the one before it, so that the small errors do not add up.

use crate::picture::Picture;
use crate::region::{Motion, RegionTracker, Warp};

/// Where the things of one picture are in another one: turned and sized by a complex number,
/// then moved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stand {
    pub turn: [f64; 2],
    pub shift: [f64; 2],
}

impl Stand {
    pub const STILL: Stand = Stand {
        turn: [1.0, 0.0],
        shift: [0.0; 2],
    };

    fn of(w: &Warp) -> Stand {
        let from = w.map([0.0; 2]);
        Stand {
            turn: w.step([0.0; 2], [1.0, 0.0]),
            shift: from,
        }
    }

    pub fn map(&self, p: [f64; 2]) -> [f64; 2] {
        let ([a, b], [x, y]) = (self.turn, self.shift);
        [a * p[0] - b * p[1] + x, b * p[0] + a * p[1] + y]
    }

    /// This one, and then another.
    fn then(&self, next: &Stand) -> Stand {
        let ([a, b], [c, d]) = (self.turn, next.turn);
        Stand {
            turn: [a * c - b * d, a * d + b * c],
            shift: next.map(self.shift),
        }
    }
}

/// So much of the earlier picture has to be seen, and be alike.
const SEEN: f64 = 0.7;
const ALIKE: f64 = 0.9;
/// From one picture to the next it may go so far, as a part of the shorter side.
const REACH: f64 = 0.25;

#[derive(Debug, Default)]
pub struct CameraTracker {
    region: Option<RegionTracker>,
    /// Of the picture that is compared with, and of the last one, from the first after a cut.
    base: Option<Stand>,
    now: Option<Stand>,
    last: Option<Picture>,
}

impl CameraTracker {
    pub fn new() -> CameraTracker {
        CameraTracker::default()
    }

    /// Where the things of the first picture are in this one. `None` for the first one, and
    /// where nothing goes on from the one before, as at a cut: from there it is counted anew.
    pub fn next(&mut self, picture: Picture) -> Option<Stand> {
        let size = picture.size().map(|v| v as f64);
        let on = |t: &mut RegionTracker| t.next(&picture).ok();
        let mut found = self.region.as_mut().and_then(on);
        if found.is_none_or(|(_, sure)| sure < ALIKE)
            && let Some(mut t) = self.last.as_ref().and_then(whole)
            && let Some(near) = on(&mut t)
            && found.is_none_or(|(_, sure)| near.1 > sure + 0.02)
        {
            // The last one tells more than the one before that.
            found = Some(near);
            (self.region, self.base) = (Some(t), self.now);
        }
        let known = found.zip(self.base);
        let now = known.map(|((w, _), base)| base.then(&Stand::of(&w)));
        let far = found.is_none_or(|(w, sure)| sure < ALIKE || seen(&w, size) < SEEN);
        if far {
            self.region = whole(&picture);
            self.base = Some(now.unwrap_or(Stand::STILL));
        }
        self.now = Some(now.unwrap_or(Stand::STILL));
        self.last = Some(picture);
        now
    }
}

fn whole(p: &Picture) -> Option<RegionTracker> {
    let [w, h] = p.size().map(|v| v as f64);
    let all = [[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]];
    RegionTracker::new(p, &all, Motion::Turn, REACH * w.min(h)).ok()
}

/// The part of a picture that is still in the frame.
fn seen(w: &Warp, size: [f64; 2]) -> f64 {
    const N: usize = 10;
    let of = |i: usize| (i as f64 + 0.5) / N as f64;
    let inside = |i: &usize| {
        let q = w.map([of(i % N) * size[0], of(i / N) * size[1]]);
        (0..2).all(|d| q[d] >= 0.0 && q[d] <= size[d])
    };
    (0..N * N).filter(inside).count() as f64 / (N * N) as f64
}
