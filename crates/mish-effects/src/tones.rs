// SPDX-License-Identifier: GPL-3.0-only
//! Effects that look at the picture before they change its tones: at what is around a pixel, or
//! at all of it.

use crate::grain::whole_and;
use crate::{
    Area, Category, Description, Input, Param, ParamKind, Pass, Unit, Values, blur, grown, same,
};

/// Up to so many pixels of a side are looked at to find black and white. What is finer is
/// brought together first, so that noise does not count.
const LOOKED_AT: f64 = 480.0;

const fn cut(id: &'static str) -> Param {
    Param::of(id, Unit::Percent, 0.1, [0.0, 49.0], [0.0, 5.0])
}

/// How many times smaller the picture is made to be looked at. It goes by the size of the layer
/// in the picture, so a preview of half the size finds the same.
fn smaller(v: &Values) -> u32 {
    let [_, across, down] = v.layer();
    let long = across[0].hypot(across[1]).max(down[0].hypot(down[1]));
    let fits = [64, 32, 16, 8, 4, 2]
        .into_iter()
        .find(|s| long / f64::from(*s) >= LOOKED_AT);
    fits.unwrap_or(1)
}

/// Finds where black, white and the middle grey are, and puts them where they belong.
pub static AUTO: Description = Description {
    id: "auto_tones",
    category: Category::Color,
    params: &[
        Param::new(
            "way",
            ParamKind::Menu {
                default: 0,
                // Each channel by itself, all of them alike, or each and without a cast.
                items: &["levels", "contrast", "color"],
            },
        ),
        // The part of the picture that may become wholly black or white.
        cut("cut_black"),
        cut("cut_white"),
        Param::percent("amount", 100.0),
    ],
    shader: include_str!("shaders/auto_tones.wgsl"),
    covers: same,
    // A part of the layer gets what all of it gets.
    reads: |v, a| whole_and(v, a, 0.0),
    passes: |v, _| {
        if v.number("amount") == 0.0 {
            return Vec::new();
        }
        let (mut all, from) = blur::halved(Input::Source, 0, smaller(v));
        let first = all.len();
        // One pixel of each is worked out, so they are as small as they can be.
        let mut find = |part: f64, from_above: bool| {
            all.push(Pass {
                inputs: vec![from],
                shrink: 64,
                numbers: [part as f32, f32::from(u8::from(from_above)), 0.0, 0.0],
                work: 2.0,
                ..Pass::new("fs_find")
            });
        };
        find(v.number("cut_black"), false);
        find(v.number("cut_white"), true);
        find(0.5, false);
        let found = (first..first + 3).map(Input::Pass);
        all.push(Pass {
            inputs: std::iter::once(Input::Source).chain(found).collect(),
            work: 2.0,
            ..Pass::new("fs_auto")
        });
        all
    },
};

/// How many steps the row of tones has at most.
const STEPS: u32 = 256;

/// Spreads the tones evenly: each goes to where it is among all pixels from dark to bright.
pub static EQUALIZE: Description = Description {
    id: "equalize",
    category: Category::Color,
    params: &[
        Param::new(
            "way",
            ParamKind::Menu {
                default: 0,
                items: &["brightness", "channels"],
            },
        ),
        Param::percent("amount", 100.0),
    ],
    shader: include_str!("shaders/equalize.wgsl"),
    covers: same,
    // A part of the layer gets what all of it gets.
    reads: |v, a| whole_and(v, a, 0.0),
    passes: |v, picture| {
        if v.number("amount") == 0.0 {
            return Vec::new();
        }
        let (mut all, from) = blur::halved(Input::Source, 0, smaller(v));
        // The smallest picture that has room for a step in each pixel.
        let [w, h] = picture.size;
        let room = |s: u32| (w / s).max(1) * (h / s).max(1);
        let fits = [64, 32, 16, 8, 4, 2].into_iter();
        let shrink = fits.into_iter().find(|s| room(*s) >= STEPS).unwrap_or(1);
        let steps = room(shrink).min(STEPS);
        let numbers = [(w / shrink).max(1) as f32, steps as f32, 0.0, 0.0];
        all.push(Pass {
            inputs: vec![from],
            shrink,
            numbers,
            work: 2.0,
            ..Pass::new("fs_table")
        });
        let table = Input::Pass(all.len() - 1);
        all.push(Pass {
            // The second input is the table in both.
            inputs: vec![Input::Source, table],
            shrink: 64,
            numbers,
            ..Pass::new("fs_sure")
        });
        let sure = Input::Pass(all.len() - 1);
        all.push(Pass {
            inputs: vec![Input::Source, table, sure],
            numbers,
            work: 2.0,
            ..Pass::new("fs_equalize")
        });
        all
    },
};

fn around(v: &Values, a: Area) -> Area {
    let r = v.pair("radius");
    grown(blur::around(blur::around(a, r), r), [2.0; 2])
}

/// Opens the shadows and the highlights, by how bright it is around a pixel: what is fine keeps
/// its contrast, and an edge gets no halo.
pub static SHADOWS_HIGHLIGHTS: Description = Description {
    id: "shadows_highlights",
    category: Category::Color,
    params: &[
        Param::percent("shadows", 50.0),
        // How far up they go.
        Param::percent("shadow_tones", 50.0),
        Param::percent("highlights", 0.0),
        Param::percent("highlight_tones", 50.0),
        Param::of("radius", Unit::Pixels, 30.0, [0.0, 1000.0], [0.0, 200.0]),
        // How much stronger the colours get where it was changed.
        Param::signed("color"),
    ],
    shader: include_str!("shaders/shadows_highlights.wgsl"),
    covers: same,
    reads: around,
    passes: |v, _| {
        if v.number("shadows") == 0.0 && v.number("highlights") == 0.0 {
            return Vec::new();
        }
        let r = v.pair("radius");
        let mut all = vec![Pass::new("fs_seen")];
        let (more, soft) = blur::passes(Input::Pass(0), 1, r);
        all.extend(more);
        let small = all[all.len() - 1].shrink;
        all.push(Pass {
            inputs: vec![soft],
            shrink: small,
            ..Pass::new("fs_guide")
        });
        let guide = Input::Pass(all.len() - 1);
        let (more, soft) = blur::again(guide, all.len(), r, small);
        all.extend(more);
        all.push(Pass {
            inputs: vec![Input::Source, soft],
            work: 4.0,
            ..Pass::new("fs_open")
        });
        all
    },
};
