// SPDX-License-Identifier: GPL-3.0-only
//! The whole layer bent into a shape that has a name: an arc, a flag, a fish. The formulas are for a
//! layer whose sides lie at -1 and 1, and each has a way back without a search or with a short one.

use crate::motion::around;
use crate::{Area, Category, Description, Param, ParamKind, Pass, Picture, Unit, Values, grown};
use std::f64::consts::{FRAC_PI_2, PI};

/// `bend.wgsl` goes by the places in here, and so does [`Shape::bent`].
const SHAPES: &[&str] = &[
    "arc",
    "arc_lower",
    "arc_upper",
    "arch",
    "bulge",
    "flag",
    "wave",
    "fish",
    "rise",
    "inflate",
    "squeeze",
    "shell_lower",
    "shell_upper",
];

/// How much of a side the picture has at most from places that lean away.
const LEAN: f64 = 0.6;

/// Farther than this no picture reaches.
const FAR: f64 = 1e6;
const EVERYWHERE: Area = [-1e7, -1e7, 1e7, 1e7];

const fn both_ways(id: &'static str, default: f64) -> Param {
    let range = [-100.0, 100.0];
    Param::of(id, Unit::Percent, default, range, range)
}

/// Where a place of the layer goes.
struct Shape {
    kind: u32,
    /// It runs down and not across.
    down: bool,
    bend: f64,
    lean: [f64; 2],
    /// Half its sides, along the bend and across it.
    half: [f64; 2],
}

/// How much wider a shell is at this height, 1 at its open end. It grows on a little beyond.
fn flare(y: f64) -> f64 {
    ((1.0 + y.clamp(-1.0, 1.5)) / 2.0).powi(2)
}

/// 1 in the middle, 0 at both ends and beyond.
fn hill(x: f64) -> f64 {
    1.0 - x.clamp(-1.0, 1.0).powi(2)
}

impl Shape {
    fn of(v: &Values) -> Shape {
        let ([_, across, down], scale) = (v.layer(), v.scale());
        let mut half = [
            across[0].hypot(across[1]) / scale[0] / 2.0,
            down[0].hypot(down[1]) / scale[1] / 2.0,
        ];
        let runs_down = v.choice("axis") == 1;
        if runs_down {
            half.reverse();
        }
        Shape {
            kind: v.choice("kind"),
            down: runs_down,
            bend: v.number("bend"),
            lean: [v.number("horizontal"), v.number("vertical")].map(|c| LEAN * c),
            half,
        }
    }

    /// `x` runs along the bend.
    fn bent(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        let b = self.bend;
        let part = x.clamp(-1.0, 1.0);
        match self.kind {
            // On a circle, half of one at most. The line through the middle keeps its length.
            0 if b != 0.0 => {
                let [w, h] = self.half.map(|v| v.max(1e-6));
                let curved = b * PI / (2.0 * w);
                let (r, turn) = (1.0 - curved * y * h, curved * x * w);
                let up = (b * PI / 4.0).sin().powi(2) / curved;
                let down = (1.0 - r * turn.cos()) / curved - up;
                [r * turn.sin() / curved / w, down / h]
            }
            1 => [x, y + (1.0 + y) / 2.0 * b * hill(x)],
            2 => [x, y - (1.0 - y) / 2.0 * b * hill(x)],
            3 => [x, y - b * hill(x)],
            4 => [x, y * (1.0 + 0.9 * b * hill(x))],
            5 => [x, y - 0.5 * b * (PI * part).sin()],
            6 => [x, y - 0.4 * b * (PI * part).sin() * hill(y)],
            7 => [x, y * (1.0 - 0.8 * b * (PI * part).sin())],
            8 => [x, y - b * (FRAC_PI_2 * part).sin()],
            9 | 10 => {
                let (up, side) = (0.35 * b, if self.kind == 9 { 0.35 } else { -0.35 } * b);
                [x * (1.0 + side * hill(y)), y * (1.0 + up * hill(x))]
            }
            // One edge stays, the other opens like a fan and goes out in the middle.
            11 => {
                let to = y + (1.0 + y) / 4.0 * b * hill(x);
                [x * (1.0 + 0.5 * b * flare(to)), to]
            }
            12 => {
                let to = y - (1.0 - y) / 4.0 * b * hill(x);
                [x * (1.0 + 0.5 * b * flare(-to)), to]
            }
            _ => [x, y],
        }
    }

    /// Where a place goes, all from -1 to 1. None beyond the horizon.
    fn to(&self, p: [f64; 2]) -> Option<[f64; 2]> {
        let turned = |[x, y]: [f64; 2]| if self.down { [y, x] } else { [x, y] };
        let mut p = turned(self.bent(turned(p)));
        // One end comes nearer and the other goes away, as if the layer turned like a door. The ends
        // stay where they are.
        for (i, c) in self.lean.into_iter().enumerate() {
            let near = 1.0 - c * p[i];
            if near < 1e-3 {
                return None;
            }
            p = [0, 1].map(|k| match k == i {
                true => (p[k] - c) / near,
                false => p[k] * (1.0 - c * c).sqrt() / near,
            });
        }
        Some(p)
    }
}

/// What an area becomes: its edges are followed, for all within them stays there.
fn covered(v: &Values, area: Area) -> Area {
    let [corner, across, down] = v.layer();
    let size = across[0] * down[1] - across[1] * down[0];
    if size.abs() < 1e-9 || area.iter().any(|v| v.abs() > FAR) {
        return EVERYWHERE;
    }
    let shape = Shape::of(v);
    const STEPS: u32 = 64;
    let [x0, y0, x1, y1] = area;
    let edges = (0..=STEPS).flat_map(|i| {
        let t = f64::from(i) / f64::from(STEPS);
        let (x, y) = (x0 + (x1 - x0) * t, y0 + (y1 - y0) * t);
        [[x, y0], [x, y1], [x0, y], [x1, y]]
    });
    let to = |p: [f64; 2]| {
        let (x, y) = (p[0] - corner[0], p[1] - corner[1]);
        let part = [
            (x * down[1] - y * down[0]) / size,
            (across[0] * y - across[1] * x) / size,
        ];
        let [x, y] = shape
            .to(part.map(|v| 2.0 * v - 1.0))?
            .map(|v| (v + 1.0) / 2.0);
        Some([0, 1].map(|i| corner[i] + across[i] * x + down[i] * y))
    };
    let all: Option<Vec<[f64; 2]>> = edges.map(to).collect();
    let Some(all) = all else {
        return EVERYWHERE;
    };
    let [x, y] = all[0];
    let out = around(all, [x, y, x, y]);
    // Between two places on an edge it may go out a little farther.
    let more = |a: f64, b: f64| 2.0 + (b - a) * 0.004;
    grown(out, [more(out[0], out[2]), more(out[1], out[3])])
}

/// Named shapes, more or less of them, along or down the layer, and leaning away from the camera.
pub static BEND: Description = Description {
    id: "bend",
    category: Category::Distort,
    params: &[
        Param::new(
            "kind",
            ParamKind::Menu {
                default: 0,
                items: SHAPES,
            },
        ),
        Param::new(
            "axis",
            ParamKind::Menu {
                default: 0,
                items: &["across", "down"],
            },
        ),
        both_ways("bend", 50.0),
        both_ways("horizontal", 0.0),
        both_ways("vertical", 0.0),
    ],
    shader: concat!(
        include_str!("shaders/turns.wgsl"),
        include_str!("shaders/places.wgsl"),
        include_str!("shaders/bend.wgsl")
    ),
    covers: covered,
    reads: |_, _| EVERYWHERE,
    passes: |v, _: &Picture| {
        if ["bend", "horizontal", "vertical"]
            .iter()
            .all(|id| v.number(id) == 0.0)
        {
            return Vec::new();
        }
        vec![Pass {
            work: 12.0,
            ..Pass::new("fs_bend")
        }]
    },
};
