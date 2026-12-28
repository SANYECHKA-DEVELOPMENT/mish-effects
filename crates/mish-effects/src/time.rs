// SPDX-License-Identifier: GPL-3.0-only
//! Effects that read other moments of the layer.

use crate::{Category, Clock, Description, Input, PLACE, Param, ParamKind, Pass, Picture, same};
use mish_core::Time;
use mish_core::time::FLICKS_PER_SECOND;

/// `seconds` away from `t`.
fn away(t: Time, seconds: f64) -> Time {
    let by = (seconds * FLICKS_PER_SECOND as f64).round() as i64;
    Time(t.0.saturating_add(by))
}

/// The nearest moment to `t` that the layer is there at.
fn within(c: &Clock, t: Time) -> Time {
    let last = c.span[1].0.saturating_sub(c.frame.0.max(1));
    Time(t.0.min(last).max(c.span[0].0))
}

/// Weaker than this an echo is not seen.
const WEAKEST: f64 = 1.0 / 1024.0;

/// What was seen before stays and fades, or what is still to come.
pub static ECHO: Description = Description {
    id: "echo",
    category: Category::Time,
    params: &[
        // Below zero they come after the layer, above it goes before them.
        Param::number("delay", 0.08, [-10.0, 10.0], [-1.0, 1.0]),
        Param::number("count", 6.0, [0.0, 64.0], [0.0, 20.0]),
        Param::percent("strength", 70.0),
        Param::percent("fade", 30.0),
        Param::new(
            "mode",
            ParamKind::Menu {
                default: 0,
                items: &[
                    "behind", "in_front", "add", "screen", "lighter", "darker", "average",
                ],
            },
        ),
    ],
    shader: include_str!("shaders/echo.wgsl"),
    covers: same,
    reads: same,
    passes: |v, _: &Picture| {
        let (delay, clock) = (v.number("delay"), v.clock());
        let mut strength = v.number("strength");
        let mut before = 1.0;
        let mut all: Vec<Pass> = Vec::new();
        for i in 1..=v.number("count").round() as i64 {
            let t = away(clock.now, -delay * i as f64);
            if strength < WEAKEST || t == clock.now {
                break;
            }
            if clock.span[0] <= t && t < clock.span[1] {
                let own = all.len().checked_sub(1).map_or(Input::Source, Input::Pass);
                all.push(Pass {
                    inputs: vec![own, Input::Moment(t)],
                    numbers: [strength as f32, before as f32, 0.0, 0.0],
                    work: 2.0,
                    ..Pass::new("fs_echo")
                });
                before += strength;
            }
            strength *= 1.0 - v.number("fade");
        }
        all
    },
};

/// So many pictures a second, whatever the composition has.
pub static POSTERIZE_TIME: Description = Description {
    id: "posterize_time",
    category: Category::Time,
    params: &[Param::number("rate", 12.0, [0.1, 240.0], [1.0, 60.0])],
    shader: include_str!("shaders/posterize_time.wgsl"),
    covers: same,
    reads: same,
    passes: |v, _: &Picture| {
        let clock = v.clock();
        let step = FLICKS_PER_SECOND as f64 / v.number("rate").max(1e-3);
        // A frame that begins with the picture has it, however the numbers are rounded.
        let n = (clock.now.0 as f64 / step + 1e-6).floor();
        let t = Time((n * step).round() as i64);
        let t = Time(t.0.max(clock.span[0].0));
        // At a rate that is no part of that of the composition the steps are between its frames.
        if t.0.abs_diff(clock.now.0) <= 1 {
            return Vec::new();
        }
        vec![Pass {
            inputs: vec![Input::Moment(t)],
            ..Pass::new("fs_posterize_time")
        }]
    },
};

/// Moments to each side of now, at most.
const STEPS: f64 = 32.0;
/// Moments that a pass reads.
const AT_ONCE: usize = 6;

/// Each pixel is of another moment, by how bright the map is there.
pub static TIME_DISPLACEMENT: Description = Description {
    id: "time_displacement",
    category: Category::Time,
    params: &[
        Param::new("map", ParamKind::Layer),
        PLACE,
        Param::number("time", 0.5, [-10.0, 10.0], [-2.0, 2.0]),
        // Moments in a second.
        Param::number("steps", 25.0, [1.0, 60.0], [1.0, 60.0]),
        Param::new("mix", ParamKind::Switch { default: false }),
    ],
    shader: include_str!("shaders/time_displacement.wgsl"),
    covers: same,
    reads: same,
    passes: |v, _: &Picture| {
        let (time, clock) = (v.number("time"), v.clock());
        if time.abs() < 1e-4 {
            return Vec::new();
        }
        let (map, entry) = match v.other() {
            Some(_) => (Input::Layer, "fs_time_displacement_by"),
            None => (Input::Source, "fs_time_displacement"),
        };
        let side = (time.abs() * v.number("steps")).round().clamp(1.0, STEPS) as i64;
        let all: Vec<Time> = (-side..=side)
            .map(|i| within(&clock, away(clock.now, time * i as f64 / side as f64)))
            .collect();
        let mut passes: Vec<Pass> = Vec::new();
        for (i, some) in all.chunks(AT_ONCE).enumerate() {
            let before = i.checked_sub(1).map_or(Input::Source, Input::Pass);
            let mut inputs = vec![before, map];
            inputs.extend(some.iter().map(|t| Input::Moment(*t)));
            passes.push(Pass {
                inputs,
                numbers: [
                    (i * AT_ONCE) as f32,
                    some.len() as f32,
                    (all.len() - 1) as f32,
                    0.0,
                ],
                work: 4.0,
                ..Pass::new(entry)
            });
        }
        passes
    },
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Values, moments};
    use mish_core::value::Value;

    const FRAME: i64 = FLICKS_PER_SECOND / 25;

    fn at(d: &'static Description, frame: i64, own: &[(&str, f64)]) -> Values {
        let get = |id: &str| {
            let v = own.iter().find(|(n, _)| *n == id);
            v.map(|(_, v)| Value::Scalar(*v))
        };
        let clock = Clock {
            now: Time(frame * FRAME),
            span: [Time(2 * FRAME), Time(50 * FRAME)],
            frame: Time(FRAME),
        };
        Values::new(d, [100.0; 2], get, |c| c).at(clock, None)
    }

    fn frames(v: &Values) -> Vec<f64> {
        let all = moments(v);
        all.iter().map(|t| t.0 as f64 / FRAME as f64).collect()
    }

    #[test]
    fn echoes_are_there_as_long_as_the_layer() {
        let own = [("delay", 0.08), ("count", 4.0), ("fade", 50.0)];
        assert_eq!(frames(&at(&ECHO, 20, &own)), [18.0, 16.0, 14.0, 12.0]);
        // Not before the layer begins.
        assert_eq!(frames(&at(&ECHO, 6, &own)), [4.0, 2.0]);
        let ahead = [("delay", -0.04), ("count", 4.0)];
        assert_eq!(frames(&at(&ECHO, 47, &ahead)), [48.0, 49.0]);
        for still in [("count", 0.0), ("delay", 0.0), ("strength", 0.0)] {
            assert!(frames(&at(&ECHO, 20, &[still])).is_empty(), "{still:?}");
        }
        // Each has a part of what the one before had.
        let v = at(&ECHO, 20, &[("strength", 80.0), ("fade", 50.0)]);
        let one = Picture {
            size: [100; 2],
            scale: [1.0; 2],
        };
        let all = (ECHO.passes)(&v, &one);
        let strengths: Vec<f32> = all.iter().map(|p| p.numbers[0]).collect();
        assert_eq!(strengths[..3], [0.8, 0.4, 0.2]);
    }

    #[test]
    fn time_goes_in_steps() {
        let all = |rate: f64| -> Vec<f64> {
            let of = |n| {
                let v = at(&POSTERIZE_TIME, n, &[("rate", rate)]);
                frames(&v).first().copied().unwrap_or(n as f64)
            };
            (4..12).map(of).collect()
        };
        assert_eq!(all(5.0), [2.0, 5.0, 5.0, 5.0, 5.0, 5.0, 10.0, 10.0]);
        assert_eq!(all(25.0), [4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0]);
    }

    #[test]
    fn the_moments_of_a_map_stay_with_the_layer() {
        let v = at(&TIME_DISPLACEMENT, 4, &[("time", 0.16)]);
        let expected = [2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
        assert_eq!(frames(&v), expected);
        let many = at(&TIME_DISPLACEMENT, 25, &[("time", 10.0), ("steps", 60.0)]);
        assert!(moments(&many).len() <= 65);
        assert!(frames(&many).iter().all(|f| (2.0..=49.0).contains(f)));
    }
}
