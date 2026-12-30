// SPDX-License-Identifier: GPL-3.0-only
//! The colour in the middle of those around: small things go, and edges stay sharp.

use crate::{
    Area, Category, Description, Input, Param, ParamKind, Pass, Unit, Values, grown, same,
};

/// The shader looks this many steps to each side.
const STEPS: f64 = 5.0;

const RADIUS: Param = Param::of("radius", Unit::Pixels, 2.0, [0.0, 200.0], [0.0, 30.0]);

/// Passes that end with the colour in the middle, not multiplied, and none if the radius is too
/// small to change a thing.
fn middle(v: &Values) -> Vec<Pass> {
    let r = v.pair(RADIUS.id);
    let most = r[0].max(r[1]);
    if most < 0.5 {
        return Vec::new();
    }
    let mut all = Vec::new();
    let mut from = Input::Source;
    // From farther away a few places stand for all: each has the mean of those around it.
    let gap = (most / STEPS).max(1.0);
    let mut shrink = 2;
    while f64::from(shrink) <= gap && shrink <= 16 {
        all.push(Pass {
            inputs: vec![from],
            shrink,
            ..Pass::new("fs_half")
        });
        from = Input::Pass(all.len() - 1);
        shrink *= 2;
    }
    let numbers = [
        (r[0] / gap) as f32,
        (r[1] / gap) as f32,
        gap as f32,
        gap as f32,
    ];
    let first = all.len();
    let ends = [Input::Pass(first), Input::Pass(first + 1)];
    for (i, entry) in [
        "fs_least",
        "fs_most",
        "fs_eighth",
        "fs_sixty_fourth",
        "fs_last_part",
        "fs_middle",
    ]
    .into_iter()
    .enumerate()
    {
        let mut inputs = vec![from];
        if i >= 2 {
            inputs.extend(ends);
        }
        if i >= 3 {
            inputs.push(Input::Pass(first + i - 1));
        }
        all.push(Pass {
            inputs,
            numbers,
            work: 60.0,
            ..Pass::new(entry)
        });
    }
    all
}

fn around(v: &Values, area: Area) -> Area {
    // A pixel of the smallest picture more.
    grown(area, v.pair(RADIUS.id).map(|r| r * 1.2 + 34.0))
}

fn then(mut all: Vec<Pass>, entry: &'static str) -> Vec<Pass> {
    if let Some(last) = all.len().checked_sub(1) {
        all.push(Pass {
            inputs: vec![Input::Source, Input::Pass(last)],
            work: 2.0,
            ..Pass::new(entry)
        });
    }
    all
}

pub static MEDIAN: Description = Description {
    id: "median",
    category: Category::Noise,
    params: &[
        RADIUS,
        // Also of how opaque they are.
        Param::new("alpha", ParamKind::Switch { default: false }),
    ],
    shader: concat!(
        include_str!("shaders/median.wgsl"),
        include_str!("shaders/median_end.wgsl")
    ),
    covers: same,
    reads: around,
    passes: |v, _| then(middle(v), "fs_median"),
};

/// The same only where a pixel is far from what is around it: a hair, a speck, a scratch.
pub static DUST_AND_SCRATCHES: Description = Description {
    id: "dust_and_scratches",
    category: Category::Noise,
    params: &[RADIUS, Param::percent("threshold", 10.0)],
    shader: concat!(
        include_str!("shaders/median.wgsl"),
        include_str!("shaders/dust_and_scratches.wgsl")
    ),
    covers: same,
    reads: around,
    passes: |v, _| then(middle(v), "fs_dust_and_scratches"),
};
