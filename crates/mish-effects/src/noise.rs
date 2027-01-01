// SPDX-License-Identifier: GPL-3.0-only
//! Noise: clouds, smoke, water and all that has no pattern.

use crate::modes;
use crate::{Category, Description, Param, ParamKind, Pass, Picture, Unit, Values, same};

const fn number(
    id: &'static str,
    unit: Unit,
    default: f64,
    range: [f64; 2],
    slider: [f64; 2],
) -> Param {
    Param::new(
        id,
        ParamKind::Number {
            default,
            range,
            slider,
            unit,
        },
    )
}

/// Several layers of smooth random numbers, each finer and weaker than the one before. It is
/// laid out over the layer, in its pixels, and changes with the evolution: a full turn takes it
/// one cell on, and after `cycle` turns it is what it was.
pub static FRACTAL_NOISE: Description = Description {
    id: "fractal_noise",
    category: Category::Noise,
    params: &[
        Param::new(
            "kind",
            ParamKind::Menu {
                default: 0,
                items: &[
                    "basic",
                    "turbulent",
                    "ridged",
                    "blocks",
                    "veins",
                    "terraces",
                ],
            },
        ),
        Param::new("invert", ParamKind::Switch { default: false }),
        number(
            "contrast",
            Unit::Percent,
            100.0,
            [0.0, 10_000.0],
            [0.0, 400.0],
        ),
        number(
            "brightness",
            Unit::Percent,
            0.0,
            [-1000.0, 1000.0],
            [-100.0, 100.0],
        ),
        // In pixels of the layer, which is what it is counted in.
        number("size", Unit::None, 100.0, [1.0, 10_000.0], [1.0, 600.0]),
        number(
            "stretch",
            Unit::Percent,
            100.0,
            [1.0, 10_000.0],
            [10.0, 1000.0],
        ),
        number(
            "rotation",
            Unit::Degrees,
            0.0,
            [-360_000.0, 360_000.0],
            [-180.0, 180.0],
        ),
        Param::new("offset", ParamKind::Point { default: [0.0; 2] }),
        number("complexity", Unit::None, 6.0, [1.0, 10.0], [1.0, 10.0]),
        Param::percent("influence", 60.0),
        number("detail", Unit::Percent, 50.0, [10.0, 100.0], [10.0, 100.0]),
        number(
            "evolution",
            Unit::None,
            0.0,
            [-360_000.0, 360_000.0],
            [0.0, 360.0],
        ),
        number("cycle", Unit::None, 0.0, [0.0, 100.0], [0.0, 30.0]),
        number("seed", Unit::None, 0.0, [0.0, 100_000.0], [0.0, 1000.0]),
        Param::percent("amount", 100.0),
        modes::menu("blend"),
    ],
    shader: concat!(
        include_str!("shaders/smooth_noise.wgsl"),
        include_str!("shaders/modes.wgsl"),
        include_str!("shaders/laid.wgsl"),
        include_str!("shaders/fractal_noise.wgsl")
    ),
    covers: same,
    reads: same,
    passes: |v: &Values, _: &Picture| {
        if v.number("amount") <= 0.0 {
            return Vec::new();
        }
        vec![Pass {
            work: 4.0 * v.number("complexity"),
            numbers: [modes::number(v, "blend"), 0.0, 0.0, 0.0],
            ..Pass::new("fs_fractal_noise")
        }]
    },
};

/// Layers of smooth numbers where each carries the finer ones along, as eddies in water do. With no
/// swirl they lie over each other like those of [`FRACTAL_NOISE`].
pub static TURBULENT_NOISE: Description = Description {
    id: "turbulent_noise",
    category: Category::Noise,
    params: &[
        number("size", Unit::None, 150.0, [1.0, 10_000.0], [1.0, 600.0]),
        Param::new("offset", ParamKind::Point { default: [0.0; 2] }),
        number("swirl", Unit::Percent, 100.0, [0.0, 1000.0], [0.0, 300.0]),
        number("complexity", Unit::None, 6.0, [1.0, 10.0], [1.0, 10.0]),
        Param::percent("influence", 60.0),
        number("detail", Unit::Percent, 50.0, [10.0, 100.0], [10.0, 100.0]),
        number(
            "contrast",
            Unit::Percent,
            100.0,
            [0.0, 10_000.0],
            [0.0, 400.0],
        ),
        number(
            "brightness",
            Unit::Percent,
            0.0,
            [-1000.0, 1000.0],
            [-100.0, 100.0],
        ),
        Param::new("invert", ParamKind::Switch { default: false }),
        number(
            "evolution",
            Unit::Turns,
            0.0,
            [-360_000.0, 360_000.0],
            [0.0, 360.0],
        ),
        number("cycle", Unit::None, 0.0, [0.0, 100.0], [0.0, 30.0]),
        number("seed", Unit::None, 0.0, [0.0, 100_000.0], [0.0, 1000.0]),
        Param::percent("amount", 100.0),
        modes::menu("blend"),
    ],
    shader: concat!(
        include_str!("shaders/smooth_noise.wgsl"),
        include_str!("shaders/modes.wgsl"),
        include_str!("shaders/laid.wgsl"),
        include_str!("shaders/turbulent_noise.wgsl")
    ),
    covers: same,
    reads: same,
    passes: |v: &Values, _: &Picture| {
        if v.number("amount") <= 0.0 {
            return Vec::new();
        }
        vec![Pass {
            work: 6.0 * v.number("complexity"),
            numbers: [modes::number(v, "blend"), 0.0, 0.0, 0.0],
            ..Pass::new("fs_turbulent_noise")
        }]
    },
};

/// Threads along a flow that turns and never gathers anywhere: smoke, hair, brushed metal.
pub static CURL_NOISE: Description = Description {
    id: "curl_noise",
    category: Category::Noise,
    params: &[
        number("size", Unit::None, 250.0, [1.0, 10_000.0], [1.0, 1000.0]),
        Param::new("offset", ParamKind::Point { default: [0.0; 2] }),
        number("thickness", Unit::None, 6.0, [0.5, 1000.0], [0.5, 50.0]),
        Param::percent("length", 50.0),
        number(
            "contrast",
            Unit::Percent,
            100.0,
            [0.0, 10_000.0],
            [0.0, 400.0],
        ),
        number(
            "brightness",
            Unit::Percent,
            0.0,
            [-1000.0, 1000.0],
            [-100.0, 100.0],
        ),
        Param::new("invert", ParamKind::Switch { default: false }),
        number(
            "evolution",
            Unit::Turns,
            0.0,
            [-360_000.0, 360_000.0],
            [0.0, 360.0],
        ),
        number("cycle", Unit::None, 0.0, [0.0, 100.0], [0.0, 30.0]),
        number("seed", Unit::None, 0.0, [0.0, 100_000.0], [0.0, 1000.0]),
        Param::percent("amount", 100.0),
        modes::menu("blend"),
    ],
    shader: concat!(
        include_str!("shaders/smooth_noise.wgsl"),
        include_str!("shaders/modes.wgsl"),
        include_str!("shaders/laid.wgsl"),
        include_str!("shaders/curl_noise.wgsl")
    ),
    covers: same,
    reads: same,
    passes: |v: &Values, _: &Picture| {
        if v.number("amount") <= 0.0 {
            return Vec::new();
        }
        // With steps longer than a thread is thick it would fall apart into beads. Where that takes
        // too many of them it is shorter.
        let (long, thick) = (
            0.6 * v.number("length") * v.number("size"),
            v.number("thickness"),
        );
        let steps = (long / (0.6 * thick)).ceil().clamp(6.0, 40.0);
        let step = (long / steps).min(0.7 * thick);
        vec![Pass {
            work: 8.0 * steps,
            numbers: [modes::number(v, "blend"), steps as f32, step as f32, 0.0],
            ..Pass::new("fs_curl_noise")
        }]
    },
};
