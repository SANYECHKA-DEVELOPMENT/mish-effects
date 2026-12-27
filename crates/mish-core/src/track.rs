// SPDX-License-Identifier: GPL-3.0-only
//! Trackers of a layer: points of its picture and where each was found, frame after frame.
//!
//! Places are in pixels of the layer and times are the layer's own. So a track stays with the
//! picture when the layer is moved, turned, or put elsewhere in time.

use crate::command::CmdError;
use crate::time::Time;
use imbl::Vector;
use serde::{Deserialize, Serialize};

/// A layer with more trackers than this is refused, and so on.
pub const MAX_TRACKERS: usize = 64;
pub const MAX_POINTS: usize = 4;
pub const MAX_SAMPLES: usize = 500_000;
/// From a point to the edge of its boxes, in pixels.
pub const FEATURE: [f64; 2] = [3.0, 512.0];
pub const REACH: [f64; 2] = [1.0, 1024.0];
/// The furthest place, in pixels.
const FAR: f64 = 1e6;

/// Points followed together: one gives a place, two also a direction and a size.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tracker {
    pub name: String,
    pub points: Vector<TrackPoint>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TrackPoint {
    /// The piece of the picture that is looked for, from the point to its edge.
    pub feature: [f64; 2],
    /// How far it may go from one frame to the next.
    pub reach: [f64; 2],
    /// In the order of time, none twice.
    pub samples: Vector<TrackSample>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct TrackSample {
    pub time: Time,
    pub at: [f64; 2],
    /// How sure it is, from 0 to 1. What was put there by hand is sure.
    pub confidence: f64,
}

impl TrackPoint {
    pub fn new(time: Time, at: [f64; 2]) -> TrackPoint {
        let first = TrackSample {
            time,
            at,
            confidence: 1.0,
        };
        TrackPoint {
            feature: [15.0; 2],
            reach: [30.0; 2],
            samples: [first].into_iter().collect(),
        }
    }

    /// The first and the last time it is known at.
    pub fn range(&self) -> Option<[Time; 2]> {
        Some([self.samples.front()?.time, self.samples.back()?.time])
    }

    /// Where it is at a time: on the way from one sample to the next, and before the first and
    /// after the last where those are. `None` without samples.
    pub fn at(&self, time: Time) -> Option<[f64; 2]> {
        let next = match self.samples.binary_search_by(|s| s.time.cmp(&time)) {
            Ok(i) => return Some(self.samples[i].at),
            Err(i) => i,
        };
        let (before, after) = (
            next.checked_sub(1).and_then(|i| self.samples.get(i)),
            self.samples.get(next),
        );
        match (before, after) {
            (Some(a), Some(b)) => {
                let k = (time.0 - a.time.0) as f64 / (b.time.0 - a.time.0) as f64;
                Some([0, 1].map(|i| a.at[i] + (b.at[i] - a.at[i]) * k))
            }
            (one, other) => one.or(other).map(|s| s.at),
        }
    }

    /// Put a sample there, in place of those less than `apart` away.
    pub fn put(&mut self, sample: TrackSample, apart: Time) {
        let near = |s: &TrackSample| (s.time.0 - sample.time.0).abs() < apart.0.max(1);
        if self.samples.iter().any(near) {
            self.samples = self.samples.iter().filter(|s| !near(s)).copied().collect();
        }
        let i = self.samples.binary_search_by(|s| s.time.cmp(&sample.time));
        self.samples.insert(i.unwrap_or_else(|i| i), sample);
    }
}

pub(crate) fn check<'a>(all: impl IntoIterator<Item = &'a Tracker>) -> Result<(), CmdError> {
    let wrong = |why: &str| Err(CmdError::Invalid(why.into()));
    let side = |v: [f64; 2], [least, most]: [f64; 2]| v.iter().all(|v| (least..=most).contains(v));
    for (n, t) in all.into_iter().enumerate() {
        if n >= MAX_TRACKERS {
            return wrong("too many trackers on a layer");
        }
        crate::validate::name(&t.name)?;
        if !(1..=MAX_POINTS).contains(&t.points.len()) {
            return wrong("a tracker without points or with too many");
        }
        for p in &t.points {
            if !side(p.feature, FEATURE) || !side(p.reach, REACH) {
                return wrong("the boxes of a tracked point are out of range");
            }
            if p.samples.len() > MAX_SAMPLES {
                return wrong("a track is too long");
            }
            let mut last = None;
            for s in &p.samples {
                if s.time > Time::MAX || s.time < Time(-Time::MAX.0) || last >= Some(s.time) {
                    return wrong("the times of a track are not in order");
                }
                last = Some(s.time);
                if !side(s.at, [-FAR, FAR]) || !(0.0..=1.0).contains(&s.confidence) {
                    return wrong("a tracked place is out of range");
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn samples_replace_near_ones_and_places_go_between() {
        let mut p = TrackPoint::new(Time(100), [10.0, 20.0]);
        let s = |t, x| TrackSample {
            time: Time(t),
            at: [x, 20.0],
            confidence: 0.5,
        };
        p.put(s(200, 30.0), Time(50));
        p.put(s(0, 0.0), Time(50));
        assert_eq!(p.samples.len(), 3);
        assert_eq!(p.at(Time(150)), Some([20.0, 20.0]));
        assert_eq!(p.at(Time(-5)), Some([0.0, 20.0]));
        assert_eq!(p.at(Time(999)), Some([30.0, 20.0]));
        p.put(s(103, 12.0), Time(50));
        assert_eq!(p.samples.len(), 3);
        assert_eq!(p.at(Time(103)), Some([12.0, 20.0]));
        assert_eq!(p.range(), Some([Time(0), Time(200)]));
    }

    #[test]
    fn wrong_trackers_are_refused() {
        let good = Tracker {
            name: "Track".into(),
            points: [TrackPoint::new(Time(5), [1.0, 2.0])].into_iter().collect(),
        };
        let bad = |f: &dyn Fn(&mut Tracker)| {
            let mut t = good.clone();
            f(&mut t);
            check([&t]).is_err()
        };
        assert!(check([&good]).is_ok());
        assert!(bad(&|t| t.points.clear()));
        assert!(bad(
            &|t| (0..4).for_each(|_| t.points.push_back(good.points[0].clone()))
        ));
        assert!(bad(&|t| t.points[0].feature[0] = f64::NAN));
        assert!(bad(&|t| t.points[0].reach[1] = 1e9));
        assert!(bad(&|t| t.points[0].samples[0].at[0] = f64::INFINITY));
        assert!(bad(&|t| t.points[0].samples[0].confidence = 1.5));
        assert!(bad(&|t| t.points[0].samples[0].time = Time(i64::MAX)));
        assert!(bad(&|t| {
            let s = t.points[0].samples[0];
            t.points[0].samples.push_back(s);
        }));
        assert!(check(std::iter::repeat_n(&good, MAX_TRACKERS + 1)).is_err());
    }
}
