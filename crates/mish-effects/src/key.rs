// SPDX-License-Identifier: GPL-3.0-only
//! Keys: what makes a part of the layer transparent by its colour, and what takes the light of
//! a coloured screen off the subject.

use crate::matte::{Edge, KEY_SHIFT, KEY_SOFTNESS, SIDES};
use crate::{
    Area, Category, Description, Input, PLACE, Param, ParamKind, Pass, Unit, Values, blur, same,
};

/// A cloth or a wall of green, as cameras see it.
const SCREEN: Param = Param::new(
    "color",
    ParamKind::Color {
        default: [0.15, 0.65, 0.25, 1.0],
    },
);

/// The picture, or how much of each pixel is kept.
pub(crate) const VIEW: Param = Param::new(
    "view",
    ParamKind::Menu {
        default: 0,
        items: &["result", "matte"],
    },
);

/// How far a pixel looks for the subject and the screen: two pixels at least, for in a smaller
/// picture the edges are no thinner than that.
fn edge(v: &Values) -> [f64; 2] {
    v.pair("edge")
        .map(|n| if n > 0.0 { n.max(2.0) + 1.0 } else { 0.0 })
}

/// The area of a key whose edge is moved and made soft.
fn edged(v: &Values, area: Area) -> Area {
    Edge::of_key(v).around(area)
}

const INVERT: Param = Param::new("invert", ParamKind::Switch { default: false });

const TOLERANCE: Param = Param::percent("tolerance", 10.0);

/// Takes a green, blue or red screen away from behind somebody, also behind what is half
/// transparent, and with it the light of the screen that is mixed into the edges.
pub static SCREEN_KEY: Description = Description {
    id: "screen_key",
    category: Category::Key,
    params: &[
        SCREEN,
        // Colours in which another channel is as strong stay whole: yellow before a green screen.
        Param::percent("protect", 100.0),
        Param::of("gain", Unit::Percent, 100.0, [0.0, 400.0], [0.0, 200.0]),
        // How far the edges between the subject and the screen reach.
        Param::of("edge", Unit::Pixels, 4.0, [0.0, 50.0], [0.0, 20.0]),
        Param::percent("clip_black", 0.0),
        Param::percent("clip_white", 100.0),
        KEY_SHIFT,
        KEY_SOFTNESS,
        SIDES,
        VIEW,
    ],
    shader: concat!(
        include_str!("shaders/screen.wgsl"),
        include_str!("shaders/matte_edge.wgsl"),
        include_str!("shaders/screen_key.wgsl")
    ),
    covers: edged,
    reads: |v, a| blur::around(edged(v, a), edge(v)),
    passes: |v, _| {
        if v.pair("edge")[0] == 0.0 {
            return Edge::of_key(v).after_key(vec![Pass {
                work: 2.0,
                ..Pass::new("fs_screen_key")
            }]);
        }
        Edge::of_key(v).after_key(vec![
            Pass::new("fs_screen_parts"),
            Pass {
                inputs: vec![Input::Source, Input::Pass(0)],
                work: 8.0,
                ..Pass::new("fs_screen_edges")
            },
        ])
    },
};

/// Takes away what is like one colour.
pub static COLOR_KEY: Description = Description {
    id: "color_key",
    category: Category::Key,
    params: &[
        SCREEN,
        TOLERANCE,
        Param::percent("softness", 10.0),
        INVERT,
        KEY_SHIFT,
        KEY_SOFTNESS,
        SIDES,
        VIEW,
    ],
    shader: concat!(
        include_str!("shaders/key.wgsl"),
        include_str!("shaders/matte_edge.wgsl"),
        include_str!("shaders/color_key.wgsl")
    ),
    covers: edged,
    reads: edged,
    passes: |v, _| Edge::of_key(v).after_key(vec![Pass::new("fs_color_key")]),
};

/// Keeps the objects that were chosen in a rendered picture. Which pixel has which is in its file.
pub static CRYPTOMATTE: Description = Description {
    id: "cryptomatte",
    category: Category::Key,
    params: &[
        Param::new("layer", ParamKind::ObjectLayer),
        Param::new("group", ParamKind::ObjectSet),
        Param::new("objects", ParamKind::Objects),
        INVERT,
        Param::new(
            "view",
            ParamKind::Menu {
                default: 0,
                items: &["result", "matte", "colours"],
            },
        ),
    ],
    shader: concat!(
        include_str!("shaders/key.wgsl"),
        include_str!("shaders/cryptomatte.wgsl")
    ),
    covers: same,
    reads: same,
    passes: |v, _| {
        // With nothing chosen yet the picture stays, to choose something in it.
        let none = v.objects().is_none_or(|o| o.names.trim().is_empty());
        if none && v.choice("view") == 0 {
            return Vec::new();
        }
        vec![Pass {
            inputs: vec![Input::Source, Input::Layer],
            work: 2.0,
            ..Pass::new("fs_cryptomatte")
        }]
    },
};

/// The view of [`CRYPTOMATTE`] in which every object has a colour.
pub const COLOURS: u32 = 2;

/// If the effect with these values shows every object in a colour of its own.
pub fn shows_colours(v: &Values) -> bool {
    *v.of() == CRYPTOMATTE && v.choice("view") == COLOURS
}

/// Keeps what is this light, or has this much of one colour.
pub static LUMA_KEY: Description = Description {
    id: "luma_key",
    category: Category::Key,
    params: &[
        Param::new(
            "channel",
            ParamKind::Menu {
                default: 0,
                items: &["lightness", "red", "green", "blue", "alpha"],
            },
        ),
        Param::percent("low", 20.0),
        Param::percent("low_softness", 10.0),
        Param::percent("high", 100.0),
        Param::percent("high_softness", 10.0),
        INVERT,
        KEY_SHIFT,
        KEY_SOFTNESS,
        SIDES,
        VIEW,
    ],
    shader: concat!(
        include_str!("shaders/key.wgsl"),
        include_str!("shaders/matte_edge.wgsl"),
        include_str!("shaders/luma_key.wgsl")
    ),
    covers: edged,
    reads: edged,
    passes: |v, _| Edge::of_key(v).after_key(vec![Pass::new("fs_luma_key")]),
};

/// Takes away a range of hues, as far as they are strong and bright enough.
pub static RANGE_KEY: Description = Description {
    id: "range_key",
    category: Category::Key,
    params: &[
        Param::of(
            "hue",
            Unit::Degrees,
            120.0,
            [-36000.0, 36000.0],
            [0.0, 360.0],
        ),
        Param::of("hue_width", Unit::Turns, 80.0, [0.0, 360.0], [0.0, 360.0]),
        Param::percent("saturation_low", 25.0),
        Param::percent("saturation_high", 100.0),
        Param::percent("brightness_low", 10.0),
        Param::percent("brightness_high", 100.0),
        Param::percent("softness", 10.0),
        INVERT,
        KEY_SHIFT,
        KEY_SOFTNESS,
        SIDES,
        VIEW,
    ],
    shader: concat!(
        include_str!("shaders/key.wgsl"),
        include_str!("shaders/hue.wgsl"),
        include_str!("shaders/matte_edge.wgsl"),
        include_str!("shaders/range_key.wgsl")
    ),
    covers: edged,
    reads: edged,
    passes: |v, _| Edge::of_key(v).after_key(vec![Pass::new("fs_range_key")]),
};

/// Keeps what is not as in another layer: a picture of the same place without the subject.
pub static DIFFERENCE_KEY: Description = Description {
    id: "difference_key",
    category: Category::Key,
    params: &[
        Param::new("map", ParamKind::Layer),
        PLACE,
        TOLERANCE,
        Param::percent("softness", 10.0),
        INVERT,
        KEY_SHIFT,
        KEY_SOFTNESS,
        SIDES,
        VIEW,
    ],
    shader: concat!(
        include_str!("shaders/key.wgsl"),
        include_str!("shaders/matte_edge.wgsl"),
        include_str!("shaders/difference_key.wgsl")
    ),
    covers: edged,
    reads: edged,
    passes: |v, _| {
        Edge::of_key(v).after_key(match v.other() {
            Some(_) => vec![Pass {
                inputs: vec![Input::Source, Input::Layer],
                work: 2.0,
                ..Pass::new("fs_difference_key")
            }],
            // Nothing to compare with: all of it is kept.
            None => vec![Pass::new("fs_difference_key_alone")],
        })
    },
};

/// Takes the light of a coloured screen off the subject. Nothing becomes transparent.
pub static SPILL: Description = Description {
    id: "spill",
    category: Category::Key,
    params: &[
        SCREEN,
        // Above 100 also what the screen has coloured without standing out of it.
        Param::of("amount", Unit::Percent, 100.0, [0.0, 200.0], [0.0, 200.0]),
        Param::percent("protect", 100.0),
        Param::new("keep_light", ParamKind::Switch { default: true }),
        // What the light that is kept is like: that of the new background.
        Param::new("tint", ParamKind::Color { default: [1.0; 4] }),
    ],
    shader: concat!(
        include_str!("shaders/screen.wgsl"),
        include_str!("shaders/spill.wgsl")
    ),
    covers: same,
    reads: same,
    passes: |v, _| {
        if v.number("amount") == 0.0 {
            return Vec::new();
        }
        vec![Pass::new("fs_spill")]
    },
};
