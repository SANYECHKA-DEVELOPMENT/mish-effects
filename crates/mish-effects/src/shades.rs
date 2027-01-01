// SPDX-License-Identifier: GPL-3.0-only
//! The short effects on colours: a formula and a few sliders each.

use crate::{Category, Description, Param, ParamKind, Pass, Unit, same};

const fn of(id: &'static str, default: f64, most: f64) -> Param {
    Param::of(id, Unit::Percent, default, [-most, most], [-most, most])
}

const fn color(id: &'static str, [r, g, b]: [f64; 3]) -> Param {
    Param::new(
        id,
        ParamKind::Color {
            default: [r, g, b, 1.0],
        },
    )
}

const fn switch(id: &'static str) -> Param {
    Param::new(id, ParamKind::Switch { default: false })
}

/// By what a colour is like the chosen one.
const BY: Param = Param::new(
    "by",
    ParamKind::Menu {
        default: 1,
        items: &["rgb", "hue", "chroma"],
    },
);
const TOLERANCE: Param = Param::percent("tolerance", 10.0);
const SOFTNESS: Param = Param::percent("softness", 10.0);

/// If all of these numbers are as in a new effect.
fn usual(d: &Description, v: &crate::Values) -> bool {
    d.params.iter().all(
        |p| !matches!(p.kind, ParamKind::Number { default, .. } if v.number(p.id) != shown(p, default)),
    )
}

/// The number as [`Values::number`](crate::Values::number) has it.
fn shown(p: &Param, v: f64) -> f64 {
    match p.kind {
        ParamKind::Number {
            unit: Unit::Percent,
            ..
        } => v / 100.0,
        _ => v,
    }
}

pub static BLACK_WHITE: Description = Description {
    id: "black_white",
    category: Category::Color,
    params: &[
        of("reds", 40.0, 300.0),
        of("yellows", 60.0, 300.0),
        of("greens", 40.0, 300.0),
        of("cyans", 60.0, 300.0),
        of("blues", 20.0, 300.0),
        of("magentas", 80.0, 300.0),
        switch("toned"),
        color("tone", [0.88, 0.8, 0.67]),
    ],
    shader: include_str!("shaders/black_white.wgsl"),
    covers: same,
    reads: same,
    passes: |_, _| vec![Pass::new("fs_black_white")],
};

pub static BRIGHTNESS_CONTRAST: Description = Description {
    id: "brightness_contrast",
    category: Category::Color,
    params: &[
        Param::signed("brightness"),
        Param::signed("contrast"),
        // Added and multiplied, so that black and white move as well.
        switch("plain"),
    ],
    shader: include_str!("shaders/brightness_contrast.wgsl"),
    covers: same,
    reads: same,
    passes: |v, _| {
        if usual(&BRIGHTNESS_CONTRAST, v) {
            return Vec::new();
        }
        vec![Pass::new("fs_brightness_contrast")]
    },
};

/// Every colour of the result is mixed from those of the picture.
pub static CHANNEL_MIXER: Description = Description {
    id: "channel_mixer",
    category: Category::Color,
    params: &[
        of("red_red", 100.0, 200.0),
        of("red_green", 0.0, 200.0),
        of("red_blue", 0.0, 200.0),
        of("red_more", 0.0, 200.0),
        of("green_red", 0.0, 200.0),
        of("green_green", 100.0, 200.0),
        of("green_blue", 0.0, 200.0),
        of("green_more", 0.0, 200.0),
        of("blue_red", 0.0, 200.0),
        of("blue_green", 0.0, 200.0),
        of("blue_blue", 100.0, 200.0),
        of("blue_more", 0.0, 200.0),
        // All three as red is mixed.
        switch("one"),
    ],
    shader: include_str!("shaders/channel_mixer.wgsl"),
    covers: same,
    reads: same,
    passes: |v, _| {
        if usual(&CHANNEL_MIXER, v) && !v.is_on("one") {
            return Vec::new();
        }
        vec![Pass::new("fs_channel_mixer")]
    },
};

/// Turns one colour, and makes it stronger or lighter.
pub static CHANGE_COLOR: Description = Description {
    id: "change_color",
    category: Category::Color,
    params: &[
        color("color", [0.85, 0.25, 0.2]),
        BY,
        TOLERANCE,
        SOFTNESS,
        Param::of(
            "hue",
            Unit::Degrees,
            0.0,
            [-36_000.0, 36_000.0],
            [-180.0, 180.0],
        ),
        Param::signed("saturation"),
        Param::signed("lightness"),
        // All but this colour.
        switch("others"),
        switch("show"),
    ],
    shader: concat!(
        include_str!("shaders/hue.wgsl"),
        include_str!("shaders/near.wgsl"),
        include_str!("shaders/change_color.wgsl")
    ),
    covers: same,
    reads: same,
    passes: |v, _| {
        let nothing = ["hue", "saturation", "lightness"];
        if nothing.iter().all(|p| v.number(p) == 0.0) && !v.is_on("show") {
            return Vec::new();
        }
        vec![Pass::new("fs_change_color")]
    },
};

/// One colour becomes another, with its shades.
pub static REPLACE_COLOR: Description = Description {
    id: "replace_color",
    category: Category::Color,
    params: &[
        color("color", [0.85, 0.25, 0.2]),
        color("into", [0.15, 0.45, 0.85]),
        Param::new(
            "what",
            ParamKind::Menu {
                default: 0,
                items: &["all", "hue", "hue_saturation", "hue_lightness"],
            },
        ),
        BY,
        TOLERANCE,
        SOFTNESS,
        switch("show"),
    ],
    shader: concat!(
        include_str!("shaders/hue.wgsl"),
        include_str!("shaders/near.wgsl"),
        include_str!("shaders/replace_color.wgsl")
    ),
    covers: same,
    reads: same,
    passes: |_, _| vec![Pass::new("fs_replace_color")],
};

/// All colours but one turn grey.
pub static LEAVE_COLOR: Description = Description {
    id: "leave_color",
    category: Category::Color,
    params: &[
        color("color", [0.85, 0.25, 0.2]),
        BY,
        TOLERANCE,
        SOFTNESS,
        Param::percent("amount", 100.0),
    ],
    shader: concat!(
        include_str!("shaders/hue.wgsl"),
        include_str!("shaders/near.wgsl"),
        include_str!("shaders/leave_color.wgsl")
    ),
    covers: same,
    reads: same,
    passes: |v, _| {
        if v.number("amount") == 0.0 {
            return Vec::new();
        }
        vec![Pass::new("fs_leave_color")]
    },
};

/// The colours of a circle, laid over the tones.
pub static COLOR_CYCLE: Description = Description {
    id: "color_cycle",
    category: Category::Color,
    params: &[
        Param::new(
            "tones",
            ParamKind::Menu {
                default: 0,
                items: &[
                    "lightness",
                    "red",
                    "green",
                    "blue",
                    "hue",
                    "saturation",
                    "alpha",
                ],
            },
        ),
        Param::of(
            "turn",
            Unit::Turns,
            0.0,
            [-36_000.0, 36_000.0],
            [-180.0, 180.0],
        ),
        Param::number("repeats", 1.0, [0.0, 100.0], [0.0, 10.0]),
        Param::number("count", 6.0, [2.0, 6.0], [2.0, 6.0]),
        color("color_1", [1.0, 0.0, 0.0]),
        color("color_2", [1.0, 1.0, 0.0]),
        color("color_3", [0.0, 1.0, 0.0]),
        color("color_4", [0.0, 1.0, 1.0]),
        color("color_5", [0.0, 0.0, 1.0]),
        color("color_6", [1.0, 0.0, 1.0]),
        Param::percent("smoothness", 100.0),
        Param::percent("amount", 100.0),
    ],
    shader: concat!(
        include_str!("shaders/hue.wgsl"),
        include_str!("shaders/color_cycle.wgsl")
    ),
    covers: same,
    reads: same,
    passes: |v, _| {
        if v.number("amount") == 0.0 {
            return Vec::new();
        }
        vec![Pass::new("fs_color_cycle")]
    },
};

const fn gamma(id: &'static str) -> Param {
    Param::number(id, 1.0, [0.01, 100.0], [0.1, 4.0])
}

const fn gain(id: &'static str) -> Param {
    Param::number(id, 1.0, [0.0, 100.0], [0.0, 4.0])
}

/// The middle, black and white of all colours, and then of each.
pub static GAMMA_GAIN: Description = Description {
    id: "gamma_gain",
    category: Category::Color,
    params: &[
        gamma("gamma"),
        Param::signed("pedestal"),
        gain("gain"),
        gamma("red_gamma"),
        Param::signed("red_pedestal"),
        gain("red_gain"),
        gamma("green_gamma"),
        Param::signed("green_pedestal"),
        gain("green_gain"),
        gamma("blue_gamma"),
        Param::signed("blue_pedestal"),
        gain("blue_gain"),
    ],
    shader: include_str!("shaders/gamma_gain.wgsl"),
    covers: same,
    reads: same,
    passes: |v, _| {
        if usual(&GAMMA_GAIN, v) {
            return Vec::new();
        }
        vec![Pass::new("fs_gamma_gain")]
    },
};

pub(crate) const INKS: &[(&str, &str)] = &[
    ("reds_cyan", "section_reds"),
    ("yellows_cyan", "section_yellows"),
    ("greens_cyan", "section_greens"),
    ("cyans_cyan", "section_cyans"),
    ("blues_cyan", "section_blues"),
    ("magentas_cyan", "section_magentas"),
    ("whites_cyan", "section_whites"),
    ("neutrals_cyan", "section_neutrals"),
    ("blacks_cyan", "section_blacks"),
];

/// More or less ink in the colours of one range.
pub static SELECTIVE_COLOR: Description = Description {
    id: "selective_color",
    category: Category::Color,
    params: &[
        Param::new(
            "way",
            ParamKind::Menu {
                default: 0,
                // In parts of the ink that is there, or of a full one.
                items: &["relative", "absolute"],
            },
        ),
        Param::signed("reds_cyan"),
        Param::signed("reds_magenta"),
        Param::signed("reds_yellow"),
        Param::signed("reds_black"),
        Param::signed("yellows_cyan"),
        Param::signed("yellows_magenta"),
        Param::signed("yellows_yellow"),
        Param::signed("yellows_black"),
        Param::signed("greens_cyan"),
        Param::signed("greens_magenta"),
        Param::signed("greens_yellow"),
        Param::signed("greens_black"),
        Param::signed("cyans_cyan"),
        Param::signed("cyans_magenta"),
        Param::signed("cyans_yellow"),
        Param::signed("cyans_black"),
        Param::signed("blues_cyan"),
        Param::signed("blues_magenta"),
        Param::signed("blues_yellow"),
        Param::signed("blues_black"),
        Param::signed("magentas_cyan"),
        Param::signed("magentas_magenta"),
        Param::signed("magentas_yellow"),
        Param::signed("magentas_black"),
        Param::signed("whites_cyan"),
        Param::signed("whites_magenta"),
        Param::signed("whites_yellow"),
        Param::signed("whites_black"),
        Param::signed("neutrals_cyan"),
        Param::signed("neutrals_magenta"),
        Param::signed("neutrals_yellow"),
        Param::signed("neutrals_black"),
        Param::signed("blacks_cyan"),
        Param::signed("blacks_magenta"),
        Param::signed("blacks_yellow"),
        Param::signed("blacks_black"),
    ],
    shader: include_str!("shaders/selective_color.wgsl"),
    covers: same,
    reads: same,
    passes: |v, _| {
        if usual(&SELECTIVE_COLOR, v) {
            return Vec::new();
        }
        vec![Pass::new("fs_selective_color")]
    },
};

/// Dull colours get stronger first, and those of skin less.
pub static VIBRANCE: Description = Description {
    id: "vibrance",
    category: Category::Color,
    params: &[Param::signed("vibrance"), Param::signed("saturation")],
    shader: concat!(
        include_str!("shaders/hue.wgsl"),
        include_str!("shaders/vibrance.wgsl")
    ),
    covers: same,
    reads: same,
    passes: |v, _| {
        if usual(&VIBRANCE, v) {
            return Vec::new();
        }
        vec![Pass::new("fs_vibrance")]
    },
};
