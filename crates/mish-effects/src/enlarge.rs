// SPDX-License-Identifier: GPL-3.0-only
//! A small picture made larger, with its lines kept as sharp as they were.

use crate::motion::{around, corners};
use crate::{Area, Category, Description, Param, ParamKind, Pass, Picture, Unit, Values, grown};

/// An area `by` times as large, seen from the point that stays.
fn scaled(v: &Values, area: Area, by: f64) -> Area {
    let c = v.pair("center");
    let to = |p: [f64; 2]| [0, 1].map(|i| c[i] + (p[i] - c[i]) * by);
    let [first, rest @ ..] = corners(area).map(to);
    around(rest, [first[0], first[1], first[0], first[1]])
}

/// Between the pixels a line is followed along its way: across it stays sharp, and along it there are
/// no steps.
pub static ENLARGE: Description = Description {
    id: "enlarge",
    category: Category::Distort,
    params: &[
        Param::new("center", ParamKind::Point { default: [0.5; 2] }),
        Param::of(
            "scale",
            Unit::Percent,
            200.0,
            [100.0, 10_000.0],
            [100.0, 800.0],
        ),
        Param::percent("detail", 50.0),
        // Grain in places without lines is left out.
        Param::percent("noise", 0.0),
    ],
    shader: include_str!("shaders/enlarge.wgsl"),
    covers: |v, a| grown(scaled(v, a, v.number("scale")), [2.0; 2]),
    reads: |v, a| grown(scaled(v, a, 1.0 / v.number("scale")), [4.0; 2]),
    passes: |v, _: &Picture| {
        let still = ["detail", "noise"].iter().all(|id| v.number(id) == 0.0);
        if v.number("scale") == 1.0 && still {
            return Vec::new();
        }
        vec![Pass {
            work: 40.0,
            ..Pass::new("fs_enlarge")
        }]
    },
};
