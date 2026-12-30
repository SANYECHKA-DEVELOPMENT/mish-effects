// SPDX-License-Identifier: GPL-3.0-only
//! What a lens makes of what is not in focus.

use crate::blurs::length;
use crate::{
    Area, Category, Description, Input, PLACE, Param, ParamKind, Pass, Unit, Values, grown,
};

/// How many places the shader of the lens looks at in one pass, the same number there.
const GATHER: usize = 96;
/// The radius in pixels of the picture that is gathered from. A larger one makes it smaller.
const SMOOTH: f64 = 10.0;
/// More are not looked at each way, then there are gaps.
const MOST: f64 = 31.0;

/// How a lens is gathered.
struct Lens {
    shrink: u32,
    /// Places to each side of the middle, and pixels between them.
    side: usize,
    gap: f64,
    /// Of all places together.
    weight: f64,
}

/// How much of a place at `at` lies in the opening, whose radius is `r` pixels across and
/// down. The shader has the same.
fn opening(v: &Values, r: [f64; 2], at: [f64; 2]) -> f64 {
    let q = [at[0] / r[0], at[1] / r[1]];
    let far = q[0].hypot(q[1]);
    let sides = f64::from(v.choice("shape")) + 2.0;
    // The edge in this direction, and how much of a step towards it goes straight at it.
    let (mut edge, mut straight) = (1.0, 1.0);
    if sides > 2.5 && far > 0.0 {
        let part = std::f64::consts::TAU / sides;
        let turn = q[0].atan2(-q[1]) - v.number("rotation");
        let turn = turn - part * (turn / part).floor() - part / 2.0;
        let round = v.number("roundness");
        edge = (part / 2.0).cos() / turn.cos();
        edge += (1.0 - edge) * round;
        straight = turn.cos() + (1.0 - turn.cos()) * round;
    }
    ((edge - far) * straight * r[0].min(r[1]) + 0.5).clamp(0.0, 1.0)
}

fn lens(v: &Values) -> Lens {
    let r = v.pair("radius");
    let long = r[0].max(r[1]);
    let fits = [1, 2, 4, 8, 16]
        .into_iter()
        .find(|s| long <= SMOOTH * f64::from(*s));
    let shrink = fits.unwrap_or(16);
    let small = r.map(|n| (n / f64::from(shrink)).max(0.01));
    let long = small[0].max(small[1]);
    let gap = (long / MOST).max(1.0);
    let side = (long / gap + 0.5).ceil() as usize;
    let at = |i: usize| (i as f64 - side as f64) * gap;
    let places = (0..=2 * side).flat_map(|y| (0..=2 * side).map(move |x| [at(x), at(y)]));
    Lens {
        shrink,
        side,
        gap,
        weight: places.map(|p| opening(v, small, p)).sum(),
    }
}

fn lens_around(v: &Values, a: Area) -> Area {
    let l = lens(v);
    let more = (3.0 + l.gap) * f64::from(l.shrink);
    grown(a, v.pair("radius").map(|r| r + more))
}

/// Up to this radius, in pixels of the picture that is gathered from, a level is used for a lens
/// that goes by a map.
const NEAR: f64 = 8.0;

/// The passes of a lens whose radius is `long` where it is farthest from the focus. What is nearly
/// sharp needs the pixels as they are, what is far off a smaller picture: so there is one level for
/// each size, right up to a radius twice that of the one before, and every place takes its own.
fn by_depth(long: f64) -> Vec<Pass> {
    let depth = Input::Pass(1);
    let mut all = vec![
        Pass::new("fs_light"),
        Pass {
            inputs: vec![Input::Layer],
            work: 4.0,
            ..Pass::new("fs_depth")
        },
    ];
    let mut from = [Input::Pass(0), depth];
    let mut shown = None;
    let mut size = 1;
    loop {
        let small = long / f64::from(size);
        let last = size == 16 || small <= NEAR;
        // The part of the radius that this level goes up to.
        let most = if last { 1.0 } else { most_of(size, long) };
        let gap = (small * most / MOST).max(1.0);
        let side = (small * most / gap + 0.5).ceil() as usize;
        let mut sums = [Input::Source; 2];
        for (sum, [entry, more]) in sums.iter_mut().zip([
            ["fs_near", "fs_near_more"],
            ["fs_near_weight", "fs_near_weight_more"],
        ]) {
            for first in (0..(2 * side + 1).pow(2)).step_by(GATHER) {
                let mut inputs = from.to_vec();
                if first > 0 {
                    inputs.push(*sum);
                }
                all.push(Pass {
                    inputs,
                    shrink: size,
                    numbers: [first as f32, side as f32, gap as f32, most as f32],
                    work: 48.0,
                    ..Pass::new(if first == 0 { entry } else { more })
                });
                *sum = Input::Pass(all.len() - 1);
            }
        }
        all.push(Pass {
            inputs: sums.to_vec(),
            shrink: size,
            work: 2.0,
            ..Pass::new("fs_level")
        });
        let level = Input::Pass(all.len() - 1);
        shown = Some(match shown {
            None => level,
            Some(before) => {
                all.push(Pass {
                    inputs: vec![level, depth, before],
                    numbers: [most_of(size / 2, long) as f32, 0.0, 0.0, 0.0],
                    work: 8.0,
                    ..Pass::new("fs_levels")
                });
                Input::Pass(all.len() - 1)
            }
        });
        if last {
            break;
        }
        size *= 2;
        from = from.map(|input| {
            all.push(Pass {
                inputs: vec![input],
                shrink: size,
                ..Pass::new("fs_half")
            });
            Input::Pass(all.len() - 1)
        });
    }
    all.push(Pass {
        inputs: shown.into_iter().collect(),
        work: 4.0,
        ..Pass::new("fs_shown")
    });
    all
}

/// The part of the radius that the level of a picture `size` times smaller goes up to.
fn most_of(size: u32, long: f64) -> f64 {
    NEAR * f64::from(size) / long
}

/// What is out of focus: every point becomes a picture of the opening of the lens.
pub static LENS: Description = Description {
    id: "lens_blur",
    category: Category::Blur,
    params: &[
        length("radius", 20.0, 500.0, 100.0),
        Param::new(
            "shape",
            ParamKind::Menu {
                default: 0,
                items: &["circle", "three", "four", "five", "six", "seven", "eight"],
            },
        ),
        Param::new("rotation", ParamKind::Angle { default: 0.0 }),
        Param::percent("roundness", 0.0),
        // Light that a picture cannot hold: without it bright points drown.
        Param::new(
            "highlights",
            ParamKind::Number {
                default: 0.0,
                range: [0.0, 2000.0],
                slider: [0.0, 500.0],
                unit: Unit::Percent,
            },
        ),
        Param::percent("threshold", 85.0),
        // How far away each place is, by how bright this layer is there.
        Param::new("map", ParamKind::Layer),
        PLACE,
        // So bright is what is in focus.
        Param::percent("focus", 0.0),
    ],
    shader: include_str!("shaders/lens_blur.wgsl"),
    covers: lens_around,
    reads: lens_around,
    passes: |v, _| {
        let r = v.pair("radius");
        if r[0].max(r[1]) <= 0.0 {
            return Vec::new();
        }
        if v.other().is_some() {
            return by_depth(r[0].max(r[1]));
        }
        let l = lens(v);
        let mut all = vec![Pass::new("fs_light")];
        let mut size = 2;
        while size <= l.shrink {
            all.push(Pass {
                inputs: vec![Input::Pass(all.len() - 1)],
                shrink: size,
                ..Pass::new("fs_half")
            });
            size *= 2;
        }
        let small = Input::Pass(all.len() - 1);
        let places = (2 * l.side + 1).pow(2);
        for first in (0..places).step_by(GATHER) {
            let (entry, inputs) = if first == 0 {
                ("fs_gather", vec![small])
            } else {
                ("fs_gather_more", vec![small, Input::Pass(all.len() - 1)])
            };
            all.push(Pass {
                inputs,
                shrink: l.shrink,
                numbers: [
                    first as f32,
                    l.side as f32,
                    l.gap as f32,
                    (1.0 / l.weight.max(1e-6)) as f32,
                ],
                work: 24.0,
                ..Pass::new(entry)
            });
        }
        all.push(Pass {
            inputs: vec![Input::Pass(all.len() - 1)],
            work: 4.0,
            ..Pass::new("fs_shown")
        });
        all
    },
};

#[cfg(test)]
mod tests {
    use super::*;
    use mish_core::Id;
    use mish_core::value::Value;

    fn with(d: &'static Description, own: &[(&str, Value)]) -> Values {
        let get = |id: &str| own.iter().find(|(n, _)| *n == id).map(|(_, v)| v.clone());
        Values::new(d, [200.0, 100.0], get, |c| c)
    }

    #[test]
    fn an_opening_has_its_corners_where_it_is_turned_to() {
        let six = [("shape", Value::Enum(4)), ("radius", Value::Scalar(8.0))];
        let v = with(&LENS, &six);
        let r = v.pair("radius");
        // A corner is above, a side to the right.
        let near = 0.5 + 0.1 * (std::f64::consts::PI / 6.0).cos();
        assert!((opening(&v, r, [0.0, -7.9]) - near).abs() < 1e-9);
        assert_eq!(opening(&v, r, [7.9, 0.0]), 0.0);
        assert_eq!(opening(&v, r, [0.0, 0.0]), 1.0);
        let l = lens(&v);
        let area = 1.5 * 3f64.sqrt() * 64.0;
        assert!((l.weight / area - 1.0).abs() < 0.03, "{}", l.weight);
        // Wholly round, all of them are the same.
        let round = [
            six[0].clone(),
            six[1].clone(),
            ("roundness", Value::Scalar(100.0)),
        ];
        let l = lens(&with(&LENS, &round));
        let area = std::f64::consts::PI * 64.0;
        assert!((l.weight / area - 1.0).abs() < 0.03, "{}", l.weight);
    }

    /// However large it is, a lens by a map has no more passes than an effect may have.
    #[test]
    fn a_map_does_not_take_too_many_passes() {
        for (radius, levels) in [(5.0, 1), (16.0, 2), (17.0, 3), (128.0, 5), (500.0, 5)] {
            for by in [1.0, 1e9] {
                let own = [
                    ("radius", Value::Scalar(radius)),
                    ("map", Value::Layer(Some(Id(7)))),
                ];
                let v = with(&LENS, &own).in_picture([by, 0.0, 0.0, 0.0, by, 0.0]);
                let picture = crate::Picture {
                    size: [4096, 4096],
                    scale: [by; 2],
                };
                let all = (LENS.passes)(&v, &picture);
                let there = all.iter().filter(|p| p.entry == "fs_level").count();
                assert_eq!(there, if by > 1.0 { 5 } else { levels }, "{radius} {by}");
                assert!(all.len() < 160, "{radius} {by}: {}", all.len());
                let work: f64 = all
                    .iter()
                    .map(|p| p.work / f64::from(p.shrink.pow(2)))
                    .sum();
                assert!(work < 1000.0, "{radius} {by}: {work}");
            }
        }
    }
}
