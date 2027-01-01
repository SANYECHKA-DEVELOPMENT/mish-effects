// SPDX-License-Identifier: GPL-3.0-only
//! Colours that are laid over a layer. It stays as transparent as it is.

use crate::{
    Category, Description, Input, Inside, Param, ParamKind, Pass, Picture, Values, blur, modes,
    same,
};

const fn color(id: &'static str, [r, g, b]: [f64; 3]) -> Param {
    Param::new(
        id,
        ParamKind::Color {
            default: [r, g, b, 1.0],
        },
    )
}

const fn point(id: &'static str, default: [f64; 2]) -> Param {
    Param::new(id, ParamKind::Point { default })
}

fn unless_nothing(v: &Values, entry: &'static str) -> Vec<Pass> {
    if v.number("amount") == 0.0 {
        return Vec::new();
    }
    vec![Pass::new(entry)]
}

pub static FILL: Description = Description {
    id: "fill",
    category: Category::Generate,
    params: &[
        color("color", [0.9, 0.25, 0.2]),
        Param::percent("amount", 100.0),
        Param::new(
            "within",
            ParamKind::Menu {
                default: 0,
                items: &["layer", "mask", "around"],
            },
        ),
        Param::new("mask", ParamKind::Mask),
        crate::draw::soft_edge("feather"),
    ],
    shader: include_str!("shaders/fill.wgsl"),
    covers: same,
    reads: |v, a| match v.choice("within") {
        0 => a,
        _ => blur::around(a, v.pair("feather")),
    },
    passes: |v, _: &Picture| {
        let mut all = unless_nothing(v, "fs_fill");
        if all.is_empty() || v.choice("within") == 0 {
            return all;
        }
        // Beside the picture nothing is known of the mask, so what is known is counted too.
        all = vec![
            Pass::filling(Inside::Masks(v.mask())),
            Pass {
                inputs: vec![Input::Source, Input::Pass(0)],
                ..Pass::new("fs_fill_known")
            },
        ];
        let (soft, last) = blur::passes(Input::Pass(1), all.len(), v.pair("feather"));
        all.extend(soft);
        all.push(Pass {
            inputs: vec![Input::Source, last],
            ..Pass::new("fs_fill_part")
        });
        all
    },
};

pub static GRADIENT: Description = Description {
    id: "gradient",
    category: Category::Generate,
    params: &[
        point("start", [0.5, 0.0]),
        color("start_color", [0.0; 3]),
        point("end", [0.5, 1.0]),
        color("end_color", [1.0; 3]),
        Param::new(
            "shape",
            ParamKind::Menu {
                default: 0,
                items: &["linear", "radial"],
            },
        ),
        Param::percent("scatter", 0.0),
        Param::percent("amount", 100.0),
    ],
    shader: concat!(
        include_str!("shaders/generate.wgsl"),
        include_str!("shaders/gradient.wgsl")
    ),
    covers: same,
    reads: same,
    passes: |v, _: &Picture| unless_nothing(v, "fs_gradient"),
};

pub static FOUR_COLORS: Description = Description {
    id: "four_colors",
    category: Category::Generate,
    params: &[
        point("point_1", [0.1, 0.1]),
        color("color_1", [1.0, 0.8, 0.25]),
        point("point_2", [0.9, 0.1]),
        color("color_2", [0.1, 0.7, 0.6]),
        point("point_3", [0.1, 0.9]),
        color("color_3", [0.9, 0.25, 0.35]),
        point("point_4", [0.9, 0.9]),
        color("color_4", [0.2, 0.3, 0.9]),
        Param::percent("softness", 50.0),
        Param::percent("scatter", 0.0),
        Param::percent("amount", 100.0),
        modes::menu("blend"),
    ],
    shader: concat!(
        include_str!("shaders/generate.wgsl"),
        include_str!("shaders/modes.wgsl"),
        include_str!("shaders/laid.wgsl"),
        include_str!("shaders/four_colors.wgsl")
    ),
    covers: same,
    reads: same,
    passes: |v, _: &Picture| {
        let mut all = unless_nothing(v, "fs_four_colors");
        for p in &mut all {
            p.numbers[0] = modes::number(v, "blend");
        }
        all
    },
};
