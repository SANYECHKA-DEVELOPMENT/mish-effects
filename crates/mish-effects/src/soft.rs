// SPDX-License-Identifier: GPL-3.0-only
//! Blurs that are not a bell for the whole picture: an even one, one for each channel, and one
//! that stops at edges.

use crate::blurs::{DIRECTIONS, length, spread};
use crate::{
    Area, Category, Description, Input, Param, ParamKind, Pass, Values, blur, grown, same, union,
};

fn times(v: &Values) -> usize {
    v.number("iterations").round().max(1.0) as usize
}

fn box_around(v: &Values, a: Area) -> Area {
    let r = spread(v, "radius");
    let small = f64::from(blur::even_shrink(r));
    let far = |r: f64| {
        if r > 0.0 {
            times(v) as f64 * blur::even_reach(r / small) * small
        } else {
            0.0
        }
    };
    grown(a, r.map(|r| far(r) + 3.0 * small))
}

/// The mean of a rectangle around each place. Done three times it is nearly a bell.
pub static BOX: Description = Description {
    id: "box_blur",
    category: Category::Blur,
    params: &[
        length("radius", 20.0, 2000.0, 200.0),
        Param::number("iterations", 1.0, [1.0, 10.0], [1.0, 10.0]),
        DIRECTIONS,
        // The colours are blurred and the outline stays.
        Param::new("keep_shape", ParamKind::Switch { default: false }),
    ],
    shader: include_str!("shaders/gaussian_blur.wgsl"),
    covers: |v, a| {
        if v.is_on("keep_shape") {
            a
        } else {
            box_around(v, a)
        }
    },
    reads: box_around,
    passes: |v, _| {
        let r = spread(v, "radius");
        if r.iter().all(|r| *r <= 0.0) {
            return Vec::new();
        }
        let small = blur::even_shrink(r);
        let (mut all, mut from) = blur::halved(Input::Source, 0, small);
        for _ in 0..times(v) {
            for (dir, r) in [([1.0, 0.0], r[0]), ([0.0, 1.0], r[1])] {
                if r > 0.0 {
                    let long = r / f64::from(small);
                    let (more, last) = blur::even(from, all.len(), dir, long, small);
                    all.extend(more);
                    from = last;
                }
            }
        }
        if small > 1 || v.is_on("keep_shape") {
            all.push(Pass {
                inputs: vec![Input::Source, from],
                work: 4.0,
                ..Pass::new("fs_gaussian")
            });
        }
        all
    },
};

const CHANNELS: [&str; 4] = ["red", "green", "blue", "alpha"];

/// Red, green, blue and the outline, each by a radius of its own.
pub static CHANNEL: Description = Description {
    id: "channel_blur",
    category: Category::Blur,
    params: &[
        length("red", 0.0, 2000.0, 200.0),
        length("green", 0.0, 2000.0, 200.0),
        length("blue", 0.0, 2000.0, 200.0),
        length("alpha", 0.0, 2000.0, 200.0),
        DIRECTIONS,
    ],
    shader: include_str!("shaders/channel_blur.wgsl"),
    covers: |v, a| blur::around(a, spread(v, "alpha")),
    reads: |v, a| {
        let all = CHANNELS.map(|id| blur::around(a, spread(v, id)));
        all.into_iter().fold(a, union)
    },
    passes: |v, _| {
        let radii = CHANNELS.map(|id| spread(v, id));
        let mut all = Vec::new();
        let mut done: Vec<([f64; 2], Input)> = Vec::new();
        for r in radii {
            if !done.iter().any(|(of, _)| *of == r) {
                let (more, last) = blur::passes(Input::Source, all.len(), r);
                all.extend(more);
                done.push((r, last));
            }
        }
        if all.is_empty() {
            return all;
        }
        let of = |r| done.iter().find(|(of, _)| *of == r).map(|(_, i)| *i);
        all.push(Pass {
            inputs: radii.into_iter().filter_map(of).collect(),
            work: 8.0,
            ..Pass::new("fs_channel_blur")
        });
        all
    },
};

/// More rounds than this are not made: the steps of the last one are 2048 pixels.
const ROUNDS: usize = 12;

/// The spreads, squared and in steps of each round, that together are a bell which ends at
/// `radius`. The steps are twice as long each time, and the last round makes up what is left.
fn rounds(radius: f64) -> Vec<f64> {
    let mut left = (radius / 3.0).powi(2);
    let (mut all, mut step) = (Vec::new(), 1.0);
    while left > 0.0 && all.len() < ROUNDS {
        all.push((left / step).min(1.0));
        left -= step;
        step *= 4.0;
    }
    all
}

/// The share of a place one step away, that of the middle being 1 and that two steps away its
/// fourth power, as in a bell, for which five places spread so far.
fn beside(spread: f64) -> f64 {
    let of = |g: f64| 2.0 * (g + 4.0 * g.powi(4)) / (1.0 + 2.0 * (g + g.powi(4)));
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..40 {
        let g = (low + high) / 2.0;
        if of(g) < spread {
            low = g;
        } else {
            high = g;
        }
    }
    (low + high) / 2.0
}

/// How far all rounds together look.
fn surface_reach(radius: f64) -> f64 {
    2.0 * (2f64.powi(rounds(radius).len() as i32) - 1.0) + 2.0
}

/// Smooth where the colours are alike, and sharp where they are not: a place takes no part in
/// the mean of another one that differs by more than the threshold. In rounds, each with places
/// twice as far apart as before, so a large radius takes hardly longer than a small one.
pub static SURFACE: Description = Description {
    id: "surface_blur",
    category: Category::Blur,
    params: &[
        length("radius", 10.0, 500.0, 100.0),
        Param::percent("threshold", 15.0),
        Param::new(
            "view",
            ParamKind::Menu {
                default: 0,
                items: &["picture", "edges", "both"],
            },
        ),
    ],
    shader: include_str!("shaders/surface_blur.wgsl"),
    covers: same,
    reads: |v, a| grown(a, v.pair("radius").map(surface_reach)),
    passes: |v, _| {
        let [across, down] = v.pair("radius").map(rounds);
        let shown = v.choice("view");
        if v.number("threshold") <= 0.0 || (across.is_empty() && down.is_empty()) {
            return Vec::new();
        }
        let mut all: Vec<Pass> = Vec::new();
        for i in 0..across.len().max(down.len()) {
            let share = |of: &[f64]| of.get(i).map_or(0.0, |s| beside(*s)) as f32;
            all.push(Pass {
                inputs: vec![all.len().checked_sub(1).map_or(Input::Source, Input::Pass)],
                numbers: [share(&across), share(&down), 2f32.powi(i as i32), 0.0],
                work: 26.0,
                ..Pass::new("fs_surface")
            });
        }
        if shown != 0 {
            all.push(Pass {
                inputs: vec![Input::Pass(all.len() - 1)],
                work: 3.0,
                ..Pass::new("fs_edges")
            });
        }
        all
    },
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rounds_are_as_wide_as_the_bell() {
        for radius in [0.5, 3.0, 10.0, 47.0, 500.0, 6000.0] {
            let all = rounds(radius);
            let got: f64 = (0..).zip(&all).map(|(i, s)| s * 4f64.powi(i)).sum();
            let want = (radius / 3.0).powi(2);
            assert!((got / want - 1.0).abs() < 1e-9, "{radius}: {got}");
            assert!(all.iter().all(|s| (0.0..=1.0).contains(s)), "{all:?}");
        }
        assert_eq!(rounds(1e12).len(), ROUNDS);
        assert!(rounds(0.0).is_empty());
        for spread in [0.01, 0.3, 0.9, 1.0] {
            let g = beside(spread);
            let (one, two) = (g, g.powi(4));
            let got = (2.0 * one + 8.0 * two) / (1.0 + 2.0 * (one + two));
            assert!((got - spread).abs() < 1e-6, "{spread}: {got}");
        }
    }
}
