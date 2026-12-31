// SPDX-License-Identifier: GPL-3.0-only
//! Effects that bend the picture. Each says which place of the picture is seen at a place of the
//! result, by a formula of its own; `shaders/warp.wgsl` does the rest.

use crate::motion::{around, corners, whole};
use crate::{
    Area, Category, Description, Input, PLACE, Param, ParamKind, Pass, Picture, Unit, Values, grown,
};

/// Every place there is: for a formula that brings one here from anywhere.
const EVERYWHERE: Area = [-1e7, -1e7, 1e7, 1e7];
const TURNS: [f64; 2] = [-360_000.0, 360_000.0];
const CENTER: Param = Param::new("center", ParamKind::Point { default: [0.5; 2] });

/// Which edges of the layer stay where they are. `pinned.wgsl` goes by the places in here.
const HELD: ParamKind = ParamKind::Menu {
    default: 0,
    items: &[
        "none",
        "all",
        "sides",
        "top_bottom",
        "left",
        "top",
        "right",
        "bottom",
    ],
};

const fn length(id: &'static str, default: f64, slider: [f64; 2]) -> Param {
    Param::of(id, Unit::Pixels, default, [0.0, 10_000.0], slider)
}

const fn shift(id: &'static str, default: f64) -> Param {
    let slider = [-200.0, 200.0];
    Param::of(id, Unit::Pixels, default, [-10_000.0, 10_000.0], slider)
}

/// In pixels of the layer, for a formula that counts in them.
const fn own(id: &'static str, default: f64, range: [f64; 2], slider: [f64; 2]) -> Param {
    Param::of(id, Unit::None, default, range, slider)
}

fn disc(v: &Values, [rx, ry]: [f64; 2]) -> Area {
    let [x, y] = v.pair("center");
    [x - rx, y - ry, x + rx, y + ry]
}

/// What an area becomes if all within `part` can be anywhere in it.
fn stirred(area: Area, part: Area) -> Area {
    let meets = area[0] < part[2] && part[0] < area[2] && area[1] < part[3] && part[1] < area[3];
    if meets {
        grown(around(corners(part), area), [2.0; 2])
    } else {
        area
    }
}

fn bent(work: f64) -> Vec<Pass> {
    vec![Pass {
        work,
        ..Pass::new("fs_warp")
    }]
}

/// The middle comes nearer, or goes away. The edge of the ellipse stays.
pub static BULGE: Description = Description {
    id: "bulge",
    category: Category::Distort,
    params: &[
        CENTER,
        length("horizontal", 200.0, [0.0, 1000.0]),
        length("vertical", 200.0, [0.0, 1000.0]),
        Param::of(
            "amount",
            Unit::Percent,
            50.0,
            [-100.0, 100.0],
            [-100.0, 100.0],
        ),
    ],
    shader: concat!(
        include_str!("shaders/bulge.wgsl"),
        include_str!("shaders/places.wgsl"),
        include_str!("shaders/warp.wgsl")
    ),
    covers: |v, a| stirred(a, disc(v, [v.pair("horizontal")[0], v.pair("vertical")[1]])),
    reads: |v, a| stirred(a, disc(v, [v.pair("horizontal")[0], v.pair("vertical")[1]])),
    passes: |v, _: &Picture| {
        let flat = v.pair("horizontal")[0] <= 0.0 || v.pair("vertical")[1] <= 0.0;
        if flat || v.number("amount") == 0.0 {
            return Vec::new();
        }
        bent(6.0)
    },
};

/// Turned around a point, the more the nearer to it.
pub static TWIRL: Description = Description {
    id: "twirl",
    category: Category::Distort,
    params: &[
        CENTER,
        length("radius", 300.0, [0.0, 1000.0]),
        Param::of("angle", Unit::Turns, 90.0, TURNS, [-720.0, 720.0]),
    ],
    shader: concat!(
        include_str!("shaders/turns.wgsl"),
        include_str!("shaders/twirl.wgsl"),
        include_str!("shaders/places.wgsl"),
        include_str!("shaders/warp.wgsl")
    ),
    covers: |v, a| stirred(a, disc(v, v.pair("radius"))),
    reads: |v, a| stirred(a, disc(v, v.pair("radius"))),
    passes: |v, _: &Picture| {
        if v.number("radius") <= 0.0 || v.number("angle") == 0.0 {
            return Vec::new();
        }
        bent(8.0)
    },
};

/// As if it were drawn on a ball, or in a bowl.
pub static SPHERIZE: Description = Description {
    id: "spherize",
    category: Category::Distort,
    params: &[
        CENTER,
        length("radius", 300.0, [0.0, 1000.0]),
        Param::of(
            "amount",
            Unit::Percent,
            100.0,
            [-100.0, 100.0],
            [-100.0, 100.0],
        ),
    ],
    shader: concat!(
        include_str!("shaders/turns.wgsl"),
        include_str!("shaders/spherize.wgsl"),
        include_str!("shaders/places.wgsl"),
        include_str!("shaders/warp.wgsl")
    ),
    covers: |v, a| stirred(a, disc(v, v.pair("radius"))),
    reads: |v, a| stirred(a, disc(v, v.pair("radius"))),
    passes: |v, _: &Picture| {
        if v.number("radius") <= 0.0 || v.number("amount") == 0.0 {
            return Vec::new();
        }
        bent(8.0)
    },
};

/// Rings that go out from a point. They run with the phase: a turn takes them one ring on.
pub static RIPPLE: Description = Description {
    id: "ripple",
    category: Category::Distort,
    params: &[
        CENTER,
        own("radius", 400.0, [0.0, 10_000.0], [0.0, 1000.0]),
        Param::new(
            "kind",
            ParamKind::Menu {
                default: 0,
                items: &["straight", "round"],
            },
        ),
        own("width", 60.0, [1.0, 10_000.0], [2.0, 300.0]),
        own("height", 15.0, [-1000.0, 1000.0], [-100.0, 100.0]),
        Param::of("phase", Unit::Turns, 0.0, TURNS, [0.0, 360.0]),
    ],
    shader: concat!(
        include_str!("shaders/turns.wgsl"),
        include_str!("shaders/ripple.wgsl"),
        include_str!("shaders/places.wgsl"),
        include_str!("shaders/warp.wgsl")
    ),
    covers: higher,
    reads: higher,
    passes: |v, _: &Picture| {
        if v.number("radius") <= 0.0 || v.number("height") == 0.0 {
            return Vec::new();
        }
        bent(10.0)
    },
};

/// Everything can be moved as far as the waves are high.
fn higher(v: &Values, area: Area) -> Area {
    let high = v.number("height").abs();
    grown(area, v.scale().map(|s| high * s + 2.0))
}

/// Waves that run through the layer and move it to their sides.
pub static WAVE: Description = Description {
    id: "wave",
    category: Category::Distort,
    params: &[
        Param::new(
            "kind",
            ParamKind::Menu {
                default: 0,
                items: &["sine", "triangle", "square", "sawtooth", "circles", "noise"],
            },
        ),
        own("height", 15.0, [-1000.0, 1000.0], [-100.0, 100.0]),
        own("width", 80.0, [1.0, 10_000.0], [2.0, 500.0]),
        // The way they run, clockwise from above.
        Param::new("direction", ParamKind::Angle { default: 90.0 }),
        Param::of("phase", Unit::Turns, 0.0, TURNS, [0.0, 360.0]),
        Param::new("pin", HELD),
    ],
    shader: concat!(
        include_str!("shaders/turns.wgsl"),
        include_str!("shaders/pinned.wgsl"),
        include_str!("shaders/smooth_noise.wgsl"),
        include_str!("shaders/wave.wgsl"),
        include_str!("shaders/places.wgsl"),
        include_str!("shaders/warp.wgsl")
    ),
    covers: higher,
    reads: higher,
    passes: |v, _: &Picture| {
        if v.number("height") == 0.0 {
            return Vec::new();
        }
        bent(12.0)
    },
};

/// The layer bent into a disc, its upper edge in the middle, or a disc laid out flat.
pub static POLAR: Description = Description {
    id: "polar",
    category: Category::Distort,
    params: &[
        Param::new(
            "kind",
            ParamKind::Menu {
                default: 0,
                items: &["to_disc", "to_flat"],
            },
        ),
        Param::percent("amount", 100.0),
    ],
    shader: concat!(
        include_str!("shaders/turns.wgsl"),
        include_str!("shaders/tiles.wgsl"),
        include_str!("shaders/places.wgsl"),
        include_str!("shaders/polar.wgsl")
    ),
    covers: |v, a| grown(around(whole(v, [1.0; 2]), a), [1.0; 2]),
    reads: |v, a| grown(around(whole(v, [1.0; 2]), a), [2.0; 2]),
    passes: |v, _: &Picture| {
        if v.number("amount") <= 0.0 {
            return Vec::new();
        }
        vec![Pass {
            work: 16.0,
            ..Pass::new("fs_polar")
        }]
    },
};

/// What the glass can do with the picture under it, and the number of each in `modes.wgsl`.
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
const MODE_NAMES: [&str; 26] = {
    let mut out = [""; 26];
    let mut i = 0;
    while i < out.len() {
        out[i] = MODES[i].0;
        i += 1;
    }
    out
};

/// How far the glass reaches from its middle.
fn glass(v: &Values) -> [f64; 2] {
    let grown = match v.choice("link") {
        0 => 1.0,
        _ => v.number("magnification"),
    };
    v.pair("size").map(|r| r * grown)
}

/// A glass over a part of the picture.
pub static MAGNIFY: Description = Description {
    id: "magnify",
    category: Category::Distort,
    params: &[
        CENTER,
        Param::of(
            "magnification",
            Unit::Percent,
            150.0,
            [1.0, 10_000.0],
            [100.0, 600.0],
        ),
        length("size", 150.0, [0.0, 1000.0]),
        // What grows with the magnification. Without it the glass stays as large as it is.
        Param::new(
            "link",
            ParamKind::Menu {
                default: 0,
                items: &["none", "size", "size_and_feather"],
            },
        ),
        Param::new(
            "shape",
            ParamKind::Menu {
                default: 0,
                items: &["circle", "square"],
            },
        ),
        length("feather", 0.0, [0.0, 200.0]),
        Param::percent("opacity", 100.0),
        Param::new(
            "blend",
            ParamKind::Menu {
                default: 0,
                items: &MODE_NAMES,
            },
        ),
    ],
    shader: concat!(
        include_str!("shaders/places.wgsl"),
        include_str!("shaders/modes.wgsl"),
        include_str!("shaders/magnify.wgsl")
    ),
    covers: |v, a| stirred(a, disc(v, glass(v))),
    reads: |v, a| {
        let less = 1.0 / v.number("magnification");
        let (seen, there) = (glass(v), glass(v).map(|r| r * less.max(1.0)));
        let meets = stirred(a, disc(v, seen));
        if meets == a {
            a
        } else {
            grown(around(corners(disc(v, there)), meets), [2.0 + less; 2])
        }
    },
    passes: |v, _: &Picture| {
        let mode = MODES[v.choice("blend") as usize].1;
        let still = v.number("magnification") == 1.0 && mode == 0;
        if still || v.number("opacity") <= 0.0 || v.number("size") <= 0.0 {
            return Vec::new();
        }
        vec![Pass {
            numbers: [mode as f32, 0.0, 0.0, 0.0],
            work: 4.0,
            ..Pass::new("fs_magnify")
        }]
    },
};

const PINS: [(&str, [f64; 2]); 4] = [
    ("upper_left", [0.0, 0.0]),
    ("upper_right", [1.0, 0.0]),
    ("lower_left", [0.0, 1.0]),
    ("lower_right", [1.0, 1.0]),
];

const fn pin(i: usize) -> Param {
    let (id, default) = PINS[i];
    Param::new(id, ParamKind::Point { default })
}

/// Where a place of the layer goes, in parts of it, if the corners are held at the pins as a
/// camera would see them. Nowhere behind the horizon.
fn pinned(v: &Values, [x, y]: [f64; 2]) -> Option<[f64; 2]> {
    let [a, b, d, c] = PINS.map(|(id, _)| v.pair(id));
    let (one, two) = ([b[0] - c[0], b[1] - c[1]], [d[0] - c[0], d[1] - c[1]]);
    let away = [0, 1].map(|i| a[i] - b[i] + c[i] - d[i]);
    let whole = one[0] * two[1] - two[0] * one[1];
    if whole.abs() < 1e-9 {
        return None;
    }
    let g = (away[0] * two[1] - two[0] * away[1]) / whole;
    let h = (one[0] * away[1] - away[0] * one[1]) / whole;
    let w = g * x + h * y + 1.0;
    let to = |i: usize| (a[i] + (b[i] - a[i] + g * b[i]) * x + (d[i] - a[i] + h * d[i]) * y) / w;
    (w > 1e-3).then(|| [to(0), to(1)])
}

/// The corners are put where the pins are: on a screen, a wall, a sign.
pub static CORNER_PIN: Description = Description {
    id: "corner_pin",
    category: Category::Distort,
    params: &[pin(0), pin(1), pin(2), pin(3)],
    shader: concat!(
        include_str!("shaders/corner_pin.wgsl"),
        include_str!("shaders/places.wgsl"),
        include_str!("shaders/warp.wgsl")
    ),
    covers: |v, area| {
        let [corner, across, down] = v.layer();
        let size = across[0] * down[1] - across[1] * down[0];
        if size.abs() < 1e-9 {
            return EVERYWHERE;
        }
        let all = corners(area).map(|p| {
            let (x, y) = (p[0] - corner[0], p[1] - corner[1]);
            let part = [
                (x * down[1] - y * down[0]) / size,
                (across[0] * y - across[1] * x) / size,
            ];
            pinned(v, part)
        });
        let [Some(a), Some(b), Some(c), Some(d)] = all else {
            return EVERYWHERE;
        };
        grown(around([b, c, d], [a[0], a[1], a[0], a[1]]), [2.0; 2])
    },
    reads: |_, _| EVERYWHERE,
    passes: |v, _: &Picture| {
        let [corner, across, down] = v.layer();
        let still = PINS.iter().all(|(id, [x, y])| {
            let at = v.pair(id);
            (0..2).all(|i| (at[i] - corner[i] - across[i] * x - down[i] * y).abs() < 1e-6)
        });
        if still {
            return Vec::new();
        }
        bent(12.0)
    },
};

/// What a colour of the map can say. `displacement_map.wgsl` goes by the places in here.
const SAYS: &[&str] = &[
    "red",
    "green",
    "blue",
    "alpha",
    "luminance",
    "lightness",
    "saturation",
    "hue",
    "off",
];

/// Moved as another layer says: half bright leaves a place where it is.
pub static DISPLACEMENT_MAP: Description = Description {
    id: "displacement_map",
    category: Category::Distort,
    params: &[
        Param::new("map", ParamKind::Layer),
        PLACE,
        Param::new(
            "horizontal_by",
            ParamKind::Menu {
                default: 0,
                items: SAYS,
            },
        ),
        shift("horizontal", 30.0),
        Param::new(
            "vertical_by",
            ParamKind::Menu {
                default: 1,
                items: SAYS,
            },
        ),
        shift("vertical", 30.0),
        Param::new("wrap", ParamKind::Switch { default: false }),
    ],
    shader: concat!(
        include_str!("shaders/tiles.wgsl"),
        include_str!("shaders/places.wgsl"),
        include_str!("shaders/displacement_map.wgsl")
    ),
    covers: |v, a| {
        if v.is_on("wrap") {
            return a;
        }
        grown(a, farthest(v))
    },
    reads: |v, a| {
        if v.is_on("wrap") {
            return grown(around(whole(v, [1.0; 2]), a), [2.0; 2]);
        }
        grown(a, farthest(v).map(|n| n + 2.0))
    },
    passes: |v, _: &Picture| {
        if farthest(v) == [0.0; 2] {
            return Vec::new();
        }
        let (inputs, entry) = match v.other() {
            Some(_) => (vec![Input::Source, Input::Layer], "fs_displace_by"),
            None => (vec![Input::Source], "fs_displace"),
        };
        vec![Pass {
            inputs,
            work: 20.0,
            ..Pass::new(entry)
        }]
    },
};

fn farthest(v: &Values) -> [f64; 2] {
    let off = (SAYS.len() - 1) as f64;
    let by = |id: &str, says: &str, i: usize| {
        if v.number(says) == off {
            0.0
        } else {
            v.pair(id)[i].abs()
        }
    };
    [
        by("horizontal", "horizontal_by", 0),
        by("vertical", "vertical_by", 1),
    ]
}

/// Shaken by noise: heat over a road, a flag, ink in water.
pub static TURBULENT_DISPLACE: Description = Description {
    id: "turbulent_displace",
    category: Category::Distort,
    params: &[
        Param::new(
            "kind",
            ParamKind::Menu {
                default: 0,
                items: &["turbulent", "twist", "bulge", "horizontal", "vertical"],
            },
        ),
        shift("amount", 50.0),
        own("size", 100.0, [1.0, 10_000.0], [2.0, 600.0]),
        Param::new("offset", ParamKind::Point { default: [0.0; 2] }),
        own("complexity", 2.0, [1.0, 6.0], [1.0, 6.0]),
        Param::of("evolution", Unit::Turns, 0.0, TURNS, [0.0, 360.0]),
        own("seed", 0.0, [0.0, 100_000.0], [0.0, 1000.0]),
        Param::new("pin", HELD),
    ],
    shader: concat!(
        include_str!("shaders/pinned.wgsl"),
        include_str!("shaders/smooth_noise.wgsl"),
        include_str!("shaders/places.wgsl"),
        include_str!("shaders/turbulent_displace.wgsl")
    ),
    covers: |v, a| grown(a, v.pair("amount").map(f64::abs)),
    reads: |v, a| grown(a, v.pair("amount").map(|n| n.abs() + 2.0)),
    passes: |v, _: &Picture| {
        if v.number("amount") == 0.0 {
            return Vec::new();
        }
        vec![Pass {
            work: 8.0 + 20.0 * v.number("complexity"),
            ..Pass::new("fs_turbulent")
        }]
    },
};

/// What a wide lens does to straight lines, or that taken away again: one undoes the other.
pub static LENS_DISTORTION: Description = Description {
    id: "lens_distortion",
    category: Category::Distort,
    params: &[
        Param::of(
            "field_of_view",
            Unit::Degrees,
            60.0,
            [0.0, 170.0],
            [0.0, 170.0],
        ),
        Param::new("reverse", ParamKind::Switch { default: false }),
        Param::new(
            "along",
            ParamKind::Menu {
                default: 0,
                items: &["width", "height", "diagonal"],
            },
        ),
        CENTER,
    ],
    shader: concat!(
        include_str!("shaders/turns.wgsl"),
        include_str!("shaders/lens_distortion.wgsl"),
        include_str!("shaders/places.wgsl"),
        include_str!("shaders/warp.wgsl")
    ),
    // Straightened, the corners go out far beyond the frame. Bent, what is nearer than the edge
    // that it is measured to goes out as far as that at most.
    covers: |v, a| {
        if v.is_on("reverse") {
            return EVERYWHERE;
        }
        let ([_, across, down], scale) = (v.layer(), v.scale());
        let size = [across, down].map(|[x, y]| x.hypot(y));
        let size = [size[0] / scale[0], size[1] / scale[1]];
        let long = match v.number("along") as u32 {
            0 => size[0],
            1 => size[1],
            _ => size[0].hypot(size[1]),
        };
        stirred(a, disc(v, scale.map(|s| long / 2.0 * s)))
    },
    reads: |_, _| EVERYWHERE,
    passes: |v, _: &Picture| {
        if v.number("field_of_view") <= 0.0 {
            return Vec::new();
        }
        bent(12.0)
    },
};
