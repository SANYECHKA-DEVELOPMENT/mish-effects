// SPDX-License-Identifier: GPL-3.0-only
//! Effects that draw: patterns, a ring, a beam, a bolt of lightning, light in a lens. They stay on
//! the layer, and nothing of the picture moves.

use crate::modes;
use crate::motion::{around, whole};
use crate::{
    Area, Brush, Category, Description, Input, Param, ParamKind, Pass, Picture, Unit, Values, Way,
    same,
};

pub(crate) const TURNS: [f64; 2] = [-360_000.0, 360_000.0];

pub(crate) const fn color(id: &'static str, [r, g, b]: [f64; 3]) -> Param {
    Param::new(
        id,
        ParamKind::Color {
            default: [r, g, b, 1.0],
        },
    )
}

pub(crate) const fn point(id: &'static str, default: [f64; 2]) -> Param {
    Param::new(id, ParamKind::Point { default })
}

/// In pixels of the layer.
pub(crate) const fn length(id: &'static str, default: f64, least: f64, slider: [f64; 2]) -> Param {
    Param::number(id, default, [least, 10_000.0], slider)
}

/// A soft edge, in pixels of the picture.
pub(crate) const fn soft_edge(id: &'static str) -> Param {
    Param::of(id, Unit::Pixels, 0.0, [0.0, 1000.0], [0.0, 200.0])
}

pub(crate) const fn switch(id: &'static str) -> Param {
    Param::new(id, ParamKind::Switch { default: false })
}

/// What becomes of the layer. `draw.wgsl` goes by the places in here.
pub(crate) const BLEND: Param = Param::new(
    "blend",
    ParamKind::Menu {
        default: 0,
        items: &["over", "inside", "alone"],
    },
);
pub(crate) const AMOUNT: Param = Param::percent("amount", 100.0);

/// Where the layer has nothing something may be drawn, but not beside it.
pub(crate) fn all_of_it(v: &Values, area: Area) -> Area {
    around(whole(v, [1.0; 2]), area)
}

pub(crate) fn once(v: &Values, entry: &'static str, work: f64) -> Vec<Pass> {
    // Without the layer, nothing drawn is something else than the layer.
    if v.number("amount") <= 0.0 && v.number("blend") != 2.0 {
        return Vec::new();
    }
    vec![Pass {
        work,
        ..Pass::new(entry)
    }]
}

pub static CHECKERBOARD: Description = Description {
    id: "checkerboard",
    category: Category::Generate,
    params: &[
        point("anchor", [0.5; 2]),
        length("width", 80.0, 1.0, [1.0, 500.0]),
        length("height", 80.0, 1.0, [1.0, 500.0]),
        color("color", [1.0; 3]),
        BLEND,
        AMOUNT,
    ],
    shader: concat!(
        include_str!("shaders/draw.wgsl"),
        include_str!("shaders/drawn.wgsl"),
        include_str!("shaders/checkerboard.wgsl")
    ),
    covers: all_of_it,
    reads: same,
    passes: |v, _: &Picture| once(v, "fs_checkerboard", 2.0),
};

pub static GRID: Description = Description {
    id: "grid",
    category: Category::Generate,
    params: &[
        point("anchor", [0.5; 2]),
        length("width", 100.0, 1.0, [1.0, 500.0]),
        length("height", 100.0, 1.0, [1.0, 500.0]),
        length("border", 4.0, 0.0, [0.0, 50.0]),
        color("color", [1.0; 3]),
        BLEND,
        AMOUNT,
    ],
    shader: concat!(
        include_str!("shaders/draw.wgsl"),
        include_str!("shaders/drawn.wgsl"),
        include_str!("shaders/grid.wgsl")
    ),
    covers: all_of_it,
    reads: same,
    passes: |v, _: &Picture| once(v, "fs_grid", 2.0),
};

/// A disc, or a ring if it is given a thickness.
pub static ELLIPSE: Description = Description {
    id: "ellipse",
    category: Category::Generate,
    params: &[
        point("center", [0.5; 2]),
        length("width", 400.0, 0.0, [0.0, 2000.0]),
        length("height", 400.0, 0.0, [0.0, 2000.0]),
        length("thickness", 0.0, 0.0, [0.0, 200.0]),
        length("feather", 0.0, 0.0, [0.0, 200.0]),
        switch("invert"),
        color("color", [1.0; 3]),
        BLEND,
        AMOUNT,
    ],
    shader: concat!(
        include_str!("shaders/draw.wgsl"),
        include_str!("shaders/drawn.wgsl"),
        include_str!("shaders/ellipse.wgsl")
    ),
    covers: all_of_it,
    reads: same,
    passes: |v, _: &Picture| once(v, "fs_ellipse", 2.0),
};

/// A ray that goes from one point to another as `time` goes from 0 to 100 %.
pub static BEAM: Description = Description {
    id: "beam",
    category: Category::Generate,
    params: &[
        point("start", [0.1, 0.5]),
        point("end", [0.9, 0.5]),
        Param::percent("length", 40.0),
        Param::percent("time", 50.0),
        length("start_width", 10.0, 0.0, [0.0, 200.0]),
        length("end_width", 20.0, 0.0, [0.0, 200.0]),
        Param::percent("softness", 50.0),
        color("inside", [1.0; 3]),
        color("outside", [1.0, 0.25, 0.2]),
        BLEND,
        AMOUNT,
    ],
    shader: concat!(
        include_str!("shaders/draw.wgsl"),
        include_str!("shaders/drawn.wgsl"),
        include_str!("shaders/beam.wgsl")
    ),
    covers: all_of_it,
    reads: same,
    passes: |v, _: &Picture| once(v, "fs_beam", 2.0),
};

/// Every place belongs to the nearest of many points. They go round with the evolution, and are
/// back after a whole turn.
pub static CELLS: Description = Description {
    id: "cells",
    category: Category::Generate,
    params: &[
        Param::new(
            "kind",
            ParamKind::Menu {
                default: 0,
                items: &[
                    "bubbles", "borders", "plates", "diamonds", "squares", "facets",
                ],
            },
        ),
        length("size", 80.0, 1.0, [2.0, 500.0]),
        point("offset", [0.0; 2]),
        Param::percent("disorder", 100.0),
        Param::of(
            "contrast",
            Unit::Percent,
            100.0,
            [0.0, 10_000.0],
            [0.0, 400.0],
        ),
        switch("invert"),
        Param::of("evolution", Unit::Turns, 0.0, TURNS, [0.0, 360.0]),
        Param::number("seed", 0.0, [0.0, 100_000.0], [0.0, 1000.0]),
        color("dark", [0.0; 3]),
        color("bright", [1.0; 3]),
        BLEND,
        AMOUNT,
        modes::menu("mode"),
    ],
    shader: concat!(
        include_str!("shaders/turns.wgsl"),
        include_str!("shaders/smooth_noise.wgsl"),
        include_str!("shaders/draw.wgsl"),
        include_str!("shaders/drawn.wgsl"),
        include_str!("shaders/modes.wgsl"),
        include_str!("shaders/drawn_mode.wgsl"),
        include_str!("shaders/cells.wgsl")
    ),
    covers: all_of_it,
    reads: same,
    passes: |v, _: &Picture| {
        let mut all = once(v, "fs_cells", 25.0);
        for p in &mut all {
            p.numbers[0] = modes::number(v, "mode");
        }
        all
    },
};

/// It flickers with the evolution. The two ends stay where they are.
pub static LIGHTNING: Description = Description {
    id: "lightning",
    category: Category::Generate,
    params: &[
        point("start", [0.5, 0.05]),
        point("end", [0.5, 0.95]),
        Param::percent("amplitude", 20.0),
        Param::number("detail", 5.0, [1.0, 7.0], [1.0, 7.0]),
        Param::number("branches", 4.0, [0.0, 8.0], [0.0, 8.0]),
        length("width", 5.0, 0.0, [0.0, 50.0]),
        length("glow", 60.0, 0.0, [0.0, 300.0]),
        color("core", [1.0; 3]),
        color("color", [0.35, 0.55, 1.0]),
        Param::of("evolution", Unit::Turns, 0.0, TURNS, [0.0, 360.0]),
        Param::number("seed", 0.0, [0.0, 100_000.0], [0.0, 1000.0]),
        BLEND,
        AMOUNT,
    ],
    shader: concat!(
        include_str!("shaders/turns.wgsl"),
        include_str!("shaders/smooth_noise.wgsl"),
        include_str!("shaders/draw.wgsl"),
        include_str!("shaders/drawn.wgsl"),
        include_str!("shaders/lightning.wgsl")
    ),
    covers: all_of_it,
    reads: same,
    passes: |v, _: &Picture| once(v, "fs_lightning", 60.0),
};

/// A line or a row of dabs along the masks. It draws itself as `end` goes from 0 to 100 %, and
/// [`reveal`](MASK_STROKE) shows the layer only where it has been.
pub static MASK_STROKE: Description = Description {
    id: "mask_stroke",
    category: Category::Generate,
    params: &[
        Param::new("mask", ParamKind::Mask),
        Param::new("in_turn", ParamKind::Switch { default: true }),
        color("color", [1.0; 3]),
        length("width", 8.0, 0.0, [0.0, 200.0]),
        Param::percent("softness", 0.0),
        Param::of("spacing", Unit::Percent, 0.0, [0.0, 10_000.0], [0.0, 400.0]),
        Param::percent("start", 0.0),
        Param::percent("end", 100.0),
        Param::new(
            "blend",
            ParamKind::Menu {
                default: 0,
                items: &["over", "inside", "alone", "reveal"],
            },
        ),
        AMOUNT,
    ],
    shader: concat!(
        include_str!("shaders/draw.wgsl"),
        include_str!("shaders/drawn.wgsl"),
        include_str!("shaders/mask_stroke.wgsl")
    ),
    covers: all_of_it,
    reads: same,
    passes: |v, _: &Picture| {
        // Over the layer nothing changes nothing.
        if v.number("amount") <= 0.0 && v.choice("blend") < 2 {
            return Vec::new();
        }
        let brush = Brush {
            mask: v.mask(),
            in_turn: v.is_on("in_turn"),
            width: v.number("width"),
            softness: v.number("softness"),
            spacing: v.number("spacing"),
            part: [v.number("start"), v.number("end")],
            way: Way::Masks,
        };
        vec![
            Pass::along(brush),
            Pass {
                inputs: vec![Input::Source, Input::Pass(0)],
                work: 2.0,
                ..Pass::new("fs_mask_stroke")
            },
        ]
    },
};

/// A lamp in the picture, and what a lens makes of it: a halo, rays, and spots on the line through
/// the middle.
pub static LENS_FLARE: Description = Description {
    id: "lens_flare",
    category: Category::Generate,
    params: &[
        point("light", [0.3, 0.3]),
        length("size", 500.0, 1.0, [1.0, 2000.0]),
        Param::of(
            "brightness",
            Unit::Percent,
            100.0,
            [0.0, 1000.0],
            [0.0, 300.0],
        ),
        color("color", [1.0, 0.75, 0.45]),
        Param::number("rays", 8.0, [0.0, 64.0], [0.0, 24.0]),
        Param::new("turn", ParamKind::Angle { default: 0.0 }),
        Param::percent("ghosts", 60.0),
        Param::new(
            "blend",
            ParamKind::Menu {
                default: 0,
                items: &["add", "screen", "alone", "lighten", "color_dodge"],
            },
        ),
        Param::new(
            "lens",
            ParamKind::Menu {
                default: 0,
                items: &["classic", "wide", "long", "anamorphic"],
            },
        ),
    ],
    shader: concat!(
        include_str!("shaders/turns.wgsl"),
        include_str!("shaders/draw.wgsl"),
        include_str!("shaders/modes.wgsl"),
        include_str!("shaders/lens_flare.wgsl")
    ),
    covers: all_of_it,
    reads: same,
    passes: |v, _: &Picture| {
        if v.number("brightness") <= 0.0 && v.number("blend") != 2.0 {
            return Vec::new();
        }
        vec![Pass {
            work: 8.0,
            ..Pass::new("fs_lens_flare")
        }]
    },
};
