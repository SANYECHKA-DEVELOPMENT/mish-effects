// SPDX-License-Identifier: GPL-3.0-only
//! What is drawn along masks, inside them, and around or behind a point that moves.

use crate::draw::{AMOUNT, BLEND, TURNS, all_of_it, color, length, once, point};
use crate::{
    Brush, Category, Description, Input, Param, ParamKind, Pass, Picture, Unit, Values, Way, same,
};
use mish_core::time::FLICKS_PER_SECOND;

const SEED: Param = Param::number("seed", 0.0, [0.0, 100_000.0], [0.0, 1000.0]);
const EVOLUTION: Param = Param::of("evolution", Unit::Turns, 0.0, TURNS, [0.0, 360.0]);
const IN_TURN: Param = Param::new("in_turn", ParamKind::Switch { default: false });

/// What the brush leaves, in the colour of the effect.
fn painted(v: &Values, brush: Brush) -> Vec<Pass> {
    if v.number("amount") <= 0.0 && v.choice("blend") != 2 {
        return Vec::new();
    }
    vec![
        Pass::along(brush),
        Pass {
            inputs: vec![Input::Source, Input::Pass(0)],
            work: 2.0,
            ..Pass::new("fs_marks")
        },
    ]
}

const MARKS: &str = concat!(
    include_str!("shaders/draw.wgsl"),
    include_str!("shaders/drawn.wgsl"),
    include_str!("shaders/marks.wgsl")
);

/// Lights that run along the masks as they turn, each with a tail behind it.
pub static RUNNING_LIGHTS: Description = Description {
    id: "running_lights",
    category: Category::Generate,
    params: &[
        Param::new("mask", ParamKind::Mask),
        IN_TURN,
        Param::number("count", 6.0, [1.0, 1000.0], [1.0, 50.0]),
        Param::percent("length", 60.0),
        Param::of("turn", Unit::Turns, 0.0, TURNS, [0.0, 360.0]),
        Param::percent("uneven", 0.0),
        SEED,
        length("width", 8.0, 0.0, [0.0, 100.0]),
        Param::percent("softness", 50.0),
        Param::percent("tail", 100.0),
        color("color", [1.0, 0.8, 0.3]),
        BLEND,
        AMOUNT,
    ],
    shader: MARKS,
    covers: all_of_it,
    reads: same,
    passes: |v, _: &Picture| {
        let way = Way::Lights {
            count: v.number("count") as u32,
            long: v.number("length"),
            from: v.number("turn"),
            uneven: v.number("uneven"),
            seed: v.number("seed") as u32,
            tail: v.number("tail"),
        };
        painted(
            v,
            Brush {
                mask: v.mask(),
                in_turn: v.is_on("in_turn"),
                width: v.number("width"),
                softness: v.number("softness"),
                spacing: 0.0,
                part: [0.0, 1.0],
                way,
            },
        )
    },
};

/// A mask filled by hand, to and fro. It draws itself as `end` goes from 0 to 100 %.
pub static SCRIBBLE: Description = Description {
    id: "scribble",
    category: Category::Generate,
    params: &[
        Param::new("mask", ParamKind::Mask),
        Param::new("in_turn", ParamKind::Switch { default: true }),
        // On the layer: the strokes turn with it, not with the picture it is drawn in.
        Param::of(
            "angle",
            Unit::Degrees,
            45.0,
            [-360_000.0, 360_000.0],
            [-180.0, 180.0],
        ),
        length("gap", 14.0, 0.5, [1.0, 100.0]),
        length("width", 5.0, 0.0, [0.0, 100.0]),
        Param::percent("softness", 0.0),
        Param::percent("wander", 15.0),
        Param::percent("round", 50.0),
        EVOLUTION,
        SEED,
        Param::percent("start", 0.0),
        Param::percent("end", 100.0),
        color("color", [1.0; 3]),
        BLEND,
        AMOUNT,
    ],
    shader: MARKS,
    covers: all_of_it,
    reads: same,
    passes: |v, _: &Picture| {
        let way = Way::Scribble {
            angle: v.number("angle"),
            gap: v.number("gap"),
            wander: v.number("wander"),
            round: v.number("round"),
            evolution: v.number("evolution"),
            seed: v.number("seed") as u32,
        };
        painted(
            v,
            Brush {
                mask: v.mask(),
                in_turn: v.is_on("in_turn"),
                width: v.number("width"),
                softness: v.number("softness"),
                spacing: 0.0,
                part: [v.number("start"), v.number("end")],
                way,
            },
        )
    },
};

/// A brush that leaves a line where its point has been. The point is given keyframes.
pub static WRITE_ON: Description = Description {
    id: "write_on",
    category: Category::Generate,
    params: &[
        point("brush", [0.5; 2]),
        length("width", 12.0, 0.0, [0.0, 200.0]),
        Param::percent("softness", 20.0),
        Param::of("spacing", Unit::Percent, 0.0, [0.0, 10_000.0], [0.0, 400.0]),
        // In seconds. For ever if it is 0.
        Param::number("lasts", 0.0, [0.0, 10_000.0], [0.0, 10.0]),
        Param::percent("fade", 0.0),
        color("color", [1.0; 3]),
        BLEND,
        AMOUNT,
    ],
    shader: MARKS,
    covers: all_of_it,
    reads: same,
    passes: |v, _: &Picture| {
        let way = Way::Trail {
            point: "brush",
            seconds: v.number("lasts"),
            fade: v.number("fade"),
        };
        painted(
            v,
            Brush {
                mask: None,
                in_turn: true,
                width: v.number("width"),
                softness: v.number("softness"),
                spacing: v.number("spacing"),
                part: [0.0, 1.0],
                way,
            },
        )
    },
};

/// More rings than this are not told apart, and an `f32` still counts them.
const MOST: f64 = 1e6;

/// Rings that are born one after the other and grow. They begin with the layer.
pub static RINGS: Description = Description {
    id: "rings",
    category: Category::Generate,
    params: &[
        point("center", [0.5; 2]),
        Param::new(
            "shape",
            ParamKind::Menu {
                default: 0,
                items: &["circle", "polygon", "star"],
            },
        ),
        Param::number("sides", 5.0, [3.0, 64.0], [3.0, 12.0]),
        Param::of("depth", Unit::Percent, 50.0, [5.0, 100.0], [5.0, 100.0]),
        Param::new("angle", ParamKind::Angle { default: 0.0 }),
        // Degrees in a second.
        Param::of("spin", Unit::Turns, 0.0, TURNS, [-360.0, 360.0]),
        // In a second.
        Param::number("rate", 2.0, [0.01, 100.0], [0.1, 10.0]),
        // Pixels of the layer in a second.
        length("speed", 200.0, 1.0, [1.0, 1000.0]),
        // Seconds.
        Param::number("lasts", 3.0, [0.01, 1000.0], [0.1, 10.0]),
        length("start_width", 10.0, 0.0, [0.0, 100.0]),
        length("end_width", 2.0, 0.0, [0.0, 100.0]),
        Param::percent("fade_in", 0.0),
        Param::percent("fade_out", 50.0),
        color("color", [1.0; 3]),
        BLEND,
        AMOUNT,
    ],
    shader: concat!(
        include_str!("shaders/turns.wgsl"),
        include_str!("shaders/draw.wgsl"),
        include_str!("shaders/drawn.wgsl"),
        include_str!("shaders/rings.wgsl")
    ),
    covers: all_of_it,
    reads: same,
    passes: |v, _: &Picture| {
        let clock = v.clock();
        // A layer that was always there counts from the beginning of the composition.
        let from = match clock.span[0].0 {
            i64::MIN => 0,
            t => t,
        };
        let since = clock.now.0.saturating_sub(from) as f64 / FLICKS_PER_SECOND as f64;
        let rate = v.number("rate");
        // The last one that was born, and how old it is. One born just now counts.
        let last = (since * rate + 1e-9).floor();
        let age = (since - last / rate).max(0.0);
        let mut all = once(v, "fs_rings", 20.0);
        for p in &mut all {
            p.numbers = [age as f32, last.min(MOST) as f32, 0.0, 0.0];
        }
        all
    },
};
