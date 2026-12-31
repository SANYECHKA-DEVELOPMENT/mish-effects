// SPDX-License-Identifier: GPL-3.0-only
//! The blending modes that an effect can have inside, by what they are called and by their numbers in
//! `modes.wgsl`.

use crate::{Param, ParamKind, Values};

const MODES: [(&str, u32); 26] = [
    ("normal", 0),
    ("darken", 3),
    ("multiply", 4),
    ("color_burn", 5),
    ("linear_burn", 7),
    ("darker_color", 8),
    ("add", 14),
    ("lighten", 10),
    ("screen", 11),
    ("color_dodge", 12),
    ("lighter_color", 15),
    ("overlay", 16),
    ("soft_light", 17),
    ("hard_light", 18),
    ("linear_light", 19),
    ("vivid_light", 20),
    ("pin_light", 21),
    ("hard_mix", 22),
    ("difference", 23),
    ("exclusion", 25),
    ("subtract", 26),
    ("divide", 27),
    ("hue", 28),
    ("saturation", 29),
    ("color", 30),
    ("luminosity", 31),
];
/// Their names, in the order in which projects count them.
pub static MODE_NAMES: [&str; 26] = NAMES;

const NAMES: [&str; 26] = {
    let mut out = [""; 26];
    let mut i = 0;
    while i < out.len() {
        out[i] = MODES[i].0;
        i += 1;
    }
    out
};

/// A menu of them.
pub(crate) const fn menu(id: &'static str) -> Param {
    Param::new(
        id,
        ParamKind::Menu {
            default: 0,
            items: &NAMES,
        },
    )
}

/// The number that the shader has for the chosen one.
pub(crate) fn number(v: &Values, id: &str) -> f32 {
    MODES.get(v.choice(id) as usize).map_or(0.0, |m| m.1 as f32)
}
