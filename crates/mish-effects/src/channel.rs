// SPDX-License-Identifier: GPL-3.0-only
//! Effects on the channels of a picture: red, green, blue and how opaque it is.

use crate::{Category, Description, Input, PLACE, Param, ParamKind, Pass, same};

/// Where a channel comes from, by the place in here: those of the layer, those of the other one,
/// and all or nothing.
const FROM: &[&str] = &[
    "red",
    "green",
    "blue",
    "alpha",
    "lightness",
    "other_red",
    "other_green",
    "other_blue",
    "other_alpha",
    "other_lightness",
    "full",
    "none",
];

const fn from(id: &'static str, default: u32) -> Param {
    Param::new(
        id,
        ParamKind::Menu {
            default,
            items: FROM,
        },
    )
}

/// Each channel is taken from any other, of this layer or another one.
pub static CHANNELS: Description = Description {
    id: "channels",
    category: Category::Channel,
    params: &[
        from("red", 0),
        from("green", 1),
        from("blue", 2),
        from("alpha", 3),
        Param::new("map", ParamKind::Layer),
        PLACE,
    ],
    shader: concat!(
        include_str!("shaders/beside.wgsl"),
        include_str!("shaders/channels.wgsl")
    ),
    covers: same,
    reads: same,
    passes: |v, _| match v.other() {
        Some(_) => vec![Pass {
            inputs: vec![Input::Source, Input::Layer],
            work: 2.0,
            ..Pass::new("fs_channels_of")
        }],
        None => vec![Pass::new("fs_channels")],
    },
};

/// The channels hold hue, saturation and lightness instead of red, green and blue, for what then works
/// on one of them alone. Used again it makes a picture of them.
pub static CHANNEL_SPACE: Description = Description {
    id: "channel_space",
    category: Category::Channel,
    params: &[
        Param::new(
            "space",
            ParamKind::Menu {
                default: 0,
                items: &["hsl", "hsv", "yuv"],
            },
        ),
        Param::new("back", ParamKind::Switch { default: false }),
    ],
    shader: concat!(
        include_str!("shaders/hue.wgsl"),
        include_str!("shaders/channel_space.wgsl")
    ),
    covers: same,
    reads: same,
    passes: |_, _| vec![Pass::new("fs_channel_space")],
};

/// Turns channels around: white becomes black.
pub static INVERT: Description = Description {
    id: "invert",
    category: Category::Channel,
    params: &[
        Param::new(
            "channel",
            ParamKind::Menu {
                default: 0,
                items: &["rgb", "red", "green", "blue", "alpha", "lightness"],
            },
        ),
        Param::percent("amount", 100.0),
    ],
    shader: include_str!("shaders/invert.wgsl"),
    covers: same,
    reads: same,
    passes: |v, _| {
        if v.number("amount") == 0.0 {
            return Vec::new();
        }
        vec![Pass::new("fs_invert")]
    },
};

/// Another layer says how opaque this one is, or this one itself by its colours.
pub static LAYER_MATTE: Description = Description {
    id: "layer_matte",
    category: Category::Channel,
    params: &[
        Param::new("map", ParamKind::Layer),
        PLACE,
        Param::new(
            "channel",
            ParamKind::Menu {
                default: 0,
                items: &["alpha", "lightness", "red", "green", "blue"],
            },
        ),
        Param::new("invert", ParamKind::Switch { default: false }),
        // What is transparent already stays so.
        Param::new("keep_own", ParamKind::Switch { default: true }),
    ],
    shader: concat!(
        include_str!("shaders/beside.wgsl"),
        include_str!("shaders/layer_matte.wgsl")
    ),
    covers: same,
    reads: same,
    passes: |v, _| match v.other() {
        Some(_) => vec![Pass {
            inputs: vec![Input::Source, Input::Layer],
            work: 2.0,
            ..Pass::new("fs_matte_of")
        }],
        None => vec![Pass::new("fs_matte_of_itself")],
    },
};

/// Takes the black away from fire, smoke and flares that were made in front of it. Over black it is
/// the same picture again.
pub static UNMULT: Description = Description {
    id: "unmult",
    category: Category::Channel,
    params: &[Param::percent("black", 0.0)],
    shader: include_str!("shaders/unmult.wgsl"),
    covers: same,
    reads: same,
    passes: |_, _| vec![Pass::new("fs_unmult")],
};
