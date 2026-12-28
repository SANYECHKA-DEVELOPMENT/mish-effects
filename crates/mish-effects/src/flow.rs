// SPDX-License-Identifier: GPL-3.0-only
//! Where everything in the picture goes from one moment to the next, and what is made of it.
//!
//! It is found from the rough to the fine: in a picture that is 64 times smaller even a long way is
//! a pixel or two. Each step takes over what the one before found and makes it more exact.

use crate::{Category, Description, Input, Param, Pass, Picture, Unit, same};
use mish_core::Time;

/// The ways are found in a picture of about this size at most: in more pixels they are no better,
/// but take longer.
const FINEST: u32 = 2048;
/// The roughest picture still has this many pixels.
const ROUGHEST: u32 = 16;
/// The ways that are tried there, nine by nine, and how many a pass tries.
const TRIED: usize = 81;
const AT_ONCE: usize = 4;
/// How often a picture is halved at most.
const HALVED: u32 = 6;
/// How often the ways are made better in the pictures, the finest first.
const ROUNDS: [usize; 7] = [2, 3, 4, 4, 5, 6, 8];

/// What there is once the ways are found.
struct Ways {
    passes: Vec<Pass>,
    /// The pass that has them.
    found: Input,
    /// The one that says if the second moment is another scene.
    cut: Input,
    /// How many pixels one of those stands for.
    wide: u32,
}

/// Finds the ways between [`Input::Source`] and `next` for a picture that lies `part` of the way
/// between them.
fn ways(next: Input, part: f64, picture: &Picture) -> Ways {
    let [w, h] = picture.size;
    let first = if w.max(h) > FINEST { 2 } else { 1 };
    let mut sizes = vec![first];
    while sizes.len() <= HALVED as usize {
        let s = sizes[sizes.len() - 1] * 2;
        if w.min(h) / s < ROUGHEST || s > 64 {
            break;
        }
        sizes.push(s);
    }
    let mut out = Vec::new();
    for (i, s) in sizes.iter().enumerate() {
        out.push(if i == 0 {
            Pass {
                inputs: vec![Input::Source, next],
                shrink: *s,
                work: 4.0,
                ..Pass::new("fs_flow_look")
            }
        } else {
            Pass {
                inputs: vec![Input::Pass(i - 1)],
                shrink: *s,
                ..Pass::new("fs_half")
            }
        });
    }
    let last = sizes.len() - 1;
    let numbers = [part as f32, 0.0, 0.0, 0.0];
    let with = |entry, inputs, i: usize, work| Pass {
        inputs,
        shrink: sizes[i],
        numbers,
        work,
        ..Pass::new(entry)
    };
    // Slopes lead to the nearest way that fits, and that need not be the right one: first all are
    // tried.
    for n in (0..TRIED).step_by(AT_ONCE) {
        let before = (n > 0).then(|| Input::Pass(out.len() - 1));
        let mut own = with("fs_flow_try", vec![Input::Pass(last)], last, 8.0);
        own.numbers[2] = n as f32;
        out.push(own);
        let mut inputs = vec![Input::Pass(out.len() - 1)];
        inputs.extend(before);
        let mut own = with("fs_flow_best", inputs, last, 25.0);
        own.numbers[2] = n as f32;
        out.push(own);
    }
    // Fine enough that what does not belong together does not look alike, and without its noise.
    let looked = last.min(2);
    let mut there = Input::Pass(0);
    for i in (0..=last).rev() {
        let now = |out: &Vec<Pass>| Input::Pass(out.len() - 1);
        if i < last {
            let inputs = vec![Input::Pass(i), now(&out)];
            out.push(with("fs_flow_finer", inputs, i, 20.0));
        }
        for _ in 0..ROUNDS[i] {
            let before = now(&out);
            out.push(with("fs_flow_slope", vec![Input::Pass(i), before], i, 10.0));
            let slope = now(&out);
            out.push(with("fs_flow_solve", vec![slope, before], i, 20.0));
        }
        if i == looked {
            there = now(&out);
        }
    }
    let found = Input::Pass(out.len() - 1);
    out.push(with(
        "fs_flow_cut",
        vec![Input::Pass(looked), there],
        looked,
        60.0,
    ));
    Ways {
        cut: Input::Pass(out.len() - 1),
        passes: out,
        found,
        wide: first,
    }
}

/// The second moment of [`BETWEEN`]: it has no clock, for its moments are frames of a file.
pub const NEXT: Time = Time(1);

/// A new frame between two of a video. It is no effect that a layer can have, but what a layer's
/// video goes through that takes its frames from the motion.
pub static BETWEEN: Description = Description {
    id: "between",
    category: Category::Time,
    params: &[Param::number("part", 0.5, [0.0, 1.0], [0.0, 1.0])],
    shader: concat!(
        include_str!("shaders/flow.wgsl"),
        include_str!("shaders/between.wgsl")
    ),
    covers: same,
    reads: same,
    passes: |v, picture| {
        let part = v.number("part");
        let mut w = ways(Input::Moment(NEXT), part, picture);
        w.passes.push(Pass {
            inputs: vec![Input::Source, Input::Moment(NEXT), w.found, w.cut],
            numbers: [part as f32, w.wide as f32, 0.0, 0.0],
            work: 20.0,
            ..Pass::new("fs_between")
        });
        w.passes
    },
};

/// How far a blur goes to each side at most, in pixels: what the widest pass knows of its
/// neighbours.
const TILE: u32 = 64;

/// What moves leaves a trail, as if the shutter had been open longer: for film that was shot with a
/// short one, or drawn.
pub static MOTION: Description = Description {
    id: "motion_trail",
    category: Category::Time,
    params: &[Param::of(
        "shutter",
        Unit::Turns,
        180.0,
        [0.0, 720.0],
        [0.0, 360.0],
    )],
    shader: concat!(
        include_str!("shaders/flow.wgsl"),
        include_str!("shaders/motion_trail.wgsl")
    ),
    covers: same,
    reads: same,
    passes: |v, picture| {
        let (open, clock) = (v.number("shutter"), v.clock());
        if open < 1e-3 {
            return Vec::new();
        }
        // The last frame has none after it: it goes on as it came.
        let step = clock.frame.0.max(1);
        let ahead = Time(clock.now.0.saturating_add(step));
        let back = Time(clock.now.0.saturating_sub(step));
        let (other, sign) = if ahead < clock.span[1] {
            (ahead, 1.0)
        } else if back >= clock.span[0] {
            (back, -1.0)
        } else {
            return Vec::new();
        };
        let mut w = ways(Input::Moment(other), 0.0, picture);
        // Half as large twice: a long trail is made of wider pixels.
        let mut out = std::mem::take(&mut w.passes);
        let mut smaller = Vec::new();
        for shrink in [2, 4] {
            let from = smaller.last().copied().unwrap_or(Input::Source);
            out.push(Pass {
                inputs: vec![from],
                shrink,
                ..Pass::new("fs_half")
            });
            smaller.push(Input::Pass(out.len() - 1));
        }
        // The longest way in each tile, and then in those around it.
        let (mut most, mut wide) = (w.found, w.wide);
        while wide < TILE {
            let next = (wide * 4).min(TILE);
            out.push(Pass {
                inputs: vec![most],
                shrink: next,
                numbers: [(next / wide) as f32, wide as f32, 0.0, 0.0],
                work: 16.0,
                ..Pass::new("fs_trail_most")
            });
            (most, wide) = (Input::Pass(out.len() - 1), next);
        }
        out.push(Pass {
            inputs: vec![most],
            shrink: TILE,
            work: 9.0,
            ..Pass::new("fs_trail_around")
        });
        let around = Input::Pass(out.len() - 1);
        out.push(Pass {
            inputs: vec![
                Input::Source,
                w.found,
                around,
                w.cut,
                smaller[0],
                smaller[1],
            ],
            numbers: [(sign * open / 2.0) as f32, TILE as f32, 0.0, 0.0],
            work: 40.0,
            ..Pass::new("fs_trail")
        });
        out
    },
};

/// The ways themselves, for the tests: to the right in red and down in green, in pixels.
#[cfg(any(test, feature = "probe"))]
pub static SHOWN: Description = Description {
    id: "flow_shown",
    category: Category::Time,
    params: &[Param::number("part", 0.0, [0.0, 1.0], [0.0, 1.0])],
    shader: concat!(
        include_str!("shaders/flow.wgsl"),
        include_str!("shaders/flow_shown.wgsl")
    ),
    covers: same,
    reads: same,
    passes: |v, picture| {
        let clock = v.clock();
        let next = Input::Moment(Time(clock.now.0 + clock.frame.0));
        let mut w = ways(next, v.number("part"), picture);
        w.passes.push(Pass {
            inputs: vec![Input::Source, w.found],
            ..Pass::new("fs_flow_shown")
        });
        w.passes
    },
};
