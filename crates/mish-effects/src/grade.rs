// SPDX-License-Identifier: GPL-3.0-only
//! All that one does to the colours of a shot, in one effect and one pass.

use crate::{Category, Description, Param, ParamKind, Pass, Unit, same};

const fn curve(id: &'static str) -> Param {
    Param::new(id, ParamKind::Curve)
}

const fn wheel(id: &'static str) -> Param {
    Param::new(id, ParamKind::Wheel)
}

/// Percent from nothing to several times as much.
const fn stronger(id: &'static str) -> Param {
    Param::of(id, Unit::Percent, 0.0, [-100.0, 400.0], [-100.0, 100.0])
}

const fn stops(id: &'static str) -> Param {
    Param::number(id, 0.0, [-20.0, 20.0], [-5.0, 5.0])
}

/// Where each section begins, and its name in the translations, `effect-grade-<name>`.
pub(crate) const SECTIONS: &[(&str, &str)] = &[
    ("temperature", "section_white"),
    ("exposure", "section_tones"),
    ("curve", "section_curves"),
    ("shadow_wheel", "section_wheels"),
    ("second", "section_second"),
    ("vignette", "section_vignette"),
];

/// White balance, tones, curves, colour wheels, a second colour and a vignette.
pub static GRADE: Description = Description {
    id: "grade",
    category: Category::Color,
    params: &[
        Param::signed("temperature"),
        Param::signed("tint"),
        stops("exposure"),
        Param::signed("contrast"),
        Param::signed("highlights"),
        Param::signed("shadows"),
        Param::signed("whites"),
        Param::signed("blacks"),
        stronger("saturation"),
        // More for what is pale than for what is strong already.
        Param::signed("vibrance"),
        curve("curve"),
        curve("curve_red"),
        curve("curve_green"),
        curve("curve_blue"),
        wheel("shadow_wheel"),
        Param::signed("shadow_level"),
        wheel("middle_wheel"),
        Param::signed("middle_level"),
        wheel("light_wheel"),
        Param::signed("light_level"),
        // One colour of the picture that is changed by itself.
        Param::new("second", ParamKind::Switch { default: false }),
        Param::new(
            "second_color",
            ParamKind::Color {
                default: [0.85, 0.55, 0.4, 1.0],
            },
        ),
        // How far from it on either side a colour may be.
        Param::of("second_hue", Unit::Turns, 20.0, [0.0, 180.0], [0.0, 90.0]),
        Param::percent("second_strength", 30.0),
        Param::percent("second_light", 40.0),
        Param::percent("second_softness", 20.0),
        Param::of(
            "second_turn",
            Unit::Degrees,
            0.0,
            [-36_000.0, 36_000.0],
            [-180.0, 180.0],
        ),
        stronger("second_saturation"),
        stops("second_exposure"),
        // White where it is that colour, black where it is not.
        Param::new("second_show", ParamKind::Switch { default: false }),
        // The other way round it gets brighter.
        Param::signed("vignette"),
        Param::percent("vignette_size", 50.0),
        Param::signed("vignette_round"),
        Param::percent("vignette_softness", 50.0),
    ],
    shader: concat!(
        include_str!("shaders/hue.wgsl"),
        include_str!("shaders/grade.wgsl")
    ),
    covers: same,
    reads: same,
    passes: |v, _| {
        let still = |all: &[&str]| all.iter().all(|p| v.number(p) == 0.0);
        let first = still(&[
            "temperature",
            "tint",
            "exposure",
            "contrast",
            "highlights",
            "shadows",
            "whites",
            "blacks",
            "saturation",
            "vibrance",
            "shadow_level",
            "middle_level",
            "light_level",
            "vignette",
        ]);
        let curves = ["curve", "curve_red", "curve_green", "curve_blue"];
        let straight = curves.iter().all(|p| v.is_straight(p));
        let wheels = ["shadow_wheel", "middle_wheel", "light_wheel"];
        let centred = wheels.iter().all(|p| v.pair(p) == [0.0; 2]);
        let changes = ["second_turn", "second_saturation", "second_exposure"];
        let second = v.is_on("second") && (v.is_on("second_show") || !still(&changes));
        if first && straight && centred && !second {
            return Vec::new();
        }
        vec![Pass {
            work: 6.0,
            ..Pass::new("fs_grade")
        }]
    },
};
