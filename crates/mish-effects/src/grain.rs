// SPDX-License-Identifier: GPL-3.0-only
//! Noise and grain: made, measured in another layer, and taken away.
//!
//! How strong grain is, is found by the picture itself: `shaders/bands.wgsl` takes it apart into
//! bands, each twice as coarse as the one before, and looks at the calm places in it.

use crate::{
    Area, Category, Description, Input, PLACE, Param, ParamKind, Pass, Picture, Unit, Values,
    grown, same, union,
};
use mish_core::Time;

const SEED: Param = Param::number("seed", 0.0, [0.0, 100_000.0], [0.0, 1000.0]);
/// New in every frame of the composition, or the same in all.
const MOVES: Param = Param::new("moves", ParamKind::Switch { default: true });

/// How much noise there is: parts of what lies between black and white.
const fn amount(default: f64) -> Param {
    let range = [0.0, 1000.0];
    Param::of("amount", Unit::Percent, default, range, [0.0, 50.0])
}

/// The number of the frame, for noise that is another in each. The same frame always has the same.
fn frame(v: &Values) -> f32 {
    if v.choice(MOVES.id) == 0 {
        return 0.0;
    }
    let clock = v.clock();
    // What an `f32` still counts.
    (clock.now.0.div_euclid(clock.frame.0.max(1)) % (1 << 24)) as f32
}

/// Something else in every pixel.
pub static NOISE: Description = Description {
    id: "noise",
    category: Category::Noise,
    params: &[
        amount(10.0),
        Param::new(
            "kind",
            ParamKind::Menu {
                default: 0,
                items: &["even", "bell"],
            },
        ),
        Param::new("color", ParamKind::Switch { default: true }),
        MOVES,
        SEED,
    ],
    shader: concat!(
        include_str!("shaders/smooth_noise.wgsl"),
        include_str!("shaders/grain.wgsl"),
        include_str!("shaders/noise.wgsl")
    ),
    covers: same,
    reads: same,
    passes: |v, _| {
        if v.number("amount") <= 0.0 {
            return Vec::new();
        }
        vec![Pass {
            numbers: [frame(v), 0.0, 0.0, 0.0],
            work: 2.0,
            ..Pass::new("fs_noise")
        }]
    },
};

/// Grain like that of film: soft, of any size, and not as strong in the lights.
pub static GRAIN: Description = Description {
    id: "grain",
    category: Category::Noise,
    params: &[
        amount(5.0),
        // In pixels of the layer, which is what it is counted in.
        Param::number("size", 1.5, [0.5, 100.0], [0.5, 10.0]),
        Param::percent("color", 50.0),
        Param::of("shadows", Unit::Percent, 100.0, [0.0, 400.0], [0.0, 200.0]),
        Param::of("midtones", Unit::Percent, 100.0, [0.0, 400.0], [0.0, 200.0]),
        Param::of(
            "highlights",
            Unit::Percent,
            50.0,
            [0.0, 400.0],
            [0.0, 200.0],
        ),
        MOVES,
        SEED,
    ],
    shader: concat!(
        include_str!("shaders/smooth_noise.wgsl"),
        include_str!("shaders/grain.wgsl"),
        include_str!("shaders/add_grain.wgsl")
    ),
    covers: same,
    reads: same,
    passes: |v, _| {
        if v.number("amount") <= 0.0 {
            return Vec::new();
        }
        vec![Pass {
            numbers: [frame(v), 0.0, 0.0, 0.0],
            work: 12.0,
            ..Pass::new("fs_grain")
        }]
    },
};

/// How far a pixel looks for the coarsest band.
const COARSE: f64 = 32.0;
/// Of a layer that is far larger than what is in sight only this much around it is measured.
const MEASURED: f64 = 2048.0;

/// The whole layer, so that a part of it has the grain that all of it has.
fn whole(v: &Values, area: Area) -> Area {
    whole_and(v, area, COARSE)
}

/// The whole layer, and this much around the area.
pub(crate) fn whole_and(v: &Values, area: Area, around: f64) -> Area {
    let [corner, across, down] = v.layer();
    let mut all = grown(area, [around; 2]);
    for (i, j) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
        let [x, y] = [0, 1].map(|k| corner[k] + across[k] * i + down[k] * j);
        all = union(all, [x, y, x, y]);
    }
    let most = grown(area, [MEASURED; 2]);
    [
        all[0].max(most[0]),
        all[1].max(most[1]),
        all[2].min(most[2]),
        all[3].min(most[3]),
    ]
}

/// What a picture that was taken apart is made of.
struct Bands {
    /// It, and four that are ever coarser: a band is what one has more than the next.
    levels: [Input; 5],
    /// How strong the bands of the brightness are in the shadows, the middle and the lights.
    bright: [Input; 3],
    /// How strong all of them are together.
    whole: Input,
    /// How strong those of the two differences are, in parts of that.
    color: [Input; 2],
}

fn add(all: &mut Vec<Pass>, p: Pass) -> Input {
    all.push(p);
    Input::Pass(all.len() - 1)
}

/// `from` and what is ever coarser.
fn levels(all: &mut Vec<Pass>, from: Input) -> [Input; 5] {
    let mut out = [from; 5];
    for i in 1..5 {
        out[i] = add(
            all,
            Pass {
                inputs: vec![out[i - 1]],
                numbers: [(1 << (i - 1)) as f32, 0.0, 0.0, 0.0],
                work: 12.0,
                ..Pass::new("fs_coarser")
            },
        );
    }
    out
}

/// Measures the grain of `from`, a picture that was taken apart.
fn measured(all: &mut Vec<Pass>, from: Input, picture: &Picture) -> Bands {
    let levels = levels(all, from);
    let side = picture.size[0].min(picture.size[1]);
    let tile = [16, 8, 4].into_iter().find(|t| side / t >= 4).unwrap_or(2);
    let energy: Vec<Input> = (0..3)
        .map(|part| {
            let mut own = add(
                all,
                Pass {
                    inputs: levels.to_vec(),
                    shrink: 2,
                    numbers: [part as f32, 0.0, 0.0, 0.0],
                    work: 10.0,
                    ..Pass::new("fs_energy")
                },
            );
            let mut shrink = 4;
            while shrink <= tile {
                own = add(
                    all,
                    Pass {
                        inputs: vec![own],
                        shrink,
                        ..Pass::new("fs_half")
                    },
                );
                shrink *= 2;
            }
            own
        })
        .collect();
    let coarsest = levels[4];
    let calm = add(
        all,
        Pass {
            inputs: vec![energy[0], coarsest],
            shrink: 16,
            numbers: [tile as f32, 0.0, 0.0, 0.0],
            ..Pass::new("fs_calm")
        },
    );
    let mut strength = |of: Input, tone: usize| {
        add(
            all,
            Pass {
                inputs: vec![of, energy[0], coarsest, calm],
                shrink: 16,
                numbers: [tile as f32, tone as f32, 0.0, 0.0],
                ..Pass::new("fs_strength")
            },
        )
    };
    let bright = [0, 1, 2].map(|tone| strength(energy[0], tone));
    let color = [1, 2].map(|part| strength(energy[part], 3));
    let whole = add(
        all,
        Pass {
            inputs: bright.to_vec(),
            shrink: 16,
            ..Pass::new("fs_whole")
        },
    );
    Bands {
        levels,
        bright,
        whole,
        color,
    }
}

/// Grain like that of another layer.
pub static MATCH_GRAIN: Description = Description {
    id: "match_grain",
    category: Category::Noise,
    params: &[
        Param::new("like", ParamKind::Layer),
        PLACE,
        Param::of("amount", Unit::Percent, 100.0, [0.0, 1000.0], [0.0, 200.0]),
        Param::of("color", Unit::Percent, 100.0, [0.0, 400.0], [0.0, 200.0]),
        MOVES,
        SEED,
    ],
    shader: concat!(
        include_str!("shaders/smooth_noise.wgsl"),
        include_str!("shaders/grain.wgsl"),
        include_str!("shaders/bands.wgsl"),
        include_str!("shaders/match_grain.wgsl")
    ),
    covers: same,
    reads: whole,
    passes: |v, picture| {
        if v.other().is_none() || v.number("amount") <= 0.0 {
            return Vec::new();
        }
        let mut all = vec![Pass {
            inputs: vec![Input::Layer],
            work: 3.0,
            ..Pass::new("fs_other")
        }];
        let other = measured(&mut all, Input::Pass(0), picture);
        let white = add(
            &mut all,
            Pass {
                inputs: Vec::new(),
                numbers: [frame(v), 0.0, 0.0, 0.0],
                work: 2.0,
                ..Pass::new("fs_white")
            },
        );
        let white = levels(&mut all, white);
        let made = |all: &mut Vec<Pass>, entry, of: &[Input]| {
            let mut inputs = white.to_vec();
            for one in of {
                inputs.push(add(
                    all,
                    Pass {
                        inputs: vec![*one],
                        shrink: 16,
                        ..Pass::new("fs_shares")
                    },
                ));
            }
            add(
                all,
                Pass {
                    inputs,
                    work: 4.0,
                    ..Pass::new(entry)
                },
            )
        };
        let bright = made(&mut all, "fs_bright_grain", &other.bright);
        let color = made(&mut all, "fs_color_grain", &other.color);
        all.push(Pass {
            inputs: vec![Input::Source, bright, color, other.whole],
            work: 2.0,
            ..Pass::new("fs_match_grain")
        });
        all
    },
};

/// Takes grain away, and leaves what is stronger than it.
pub static REMOVE_GRAIN: Description = Description {
    id: "remove_grain",
    category: Category::Noise,
    params: &[
        Param::of("amount", Unit::Percent, 100.0, [0.0, 1000.0], [0.0, 200.0]),
        Param::of("color", Unit::Percent, 100.0, [0.0, 1000.0], [0.0, 200.0]),
        // Also look at the frames beside this one.
        Param::new("frames", ParamKind::Switch { default: true }),
        Param::new(
            "view",
            ParamKind::Menu {
                default: 0,
                items: &["result", "grain"],
            },
        ),
    ],
    shader: concat!(
        include_str!("shaders/smooth_noise.wgsl"),
        include_str!("shaders/grain.wgsl"),
        include_str!("shaders/bands.wgsl"),
        include_str!("shaders/remove_grain.wgsl")
    ),
    covers: same,
    reads: whole,
    passes: |v, picture| {
        if v.number("amount") <= 0.0 && v.number("color") <= 0.0 {
            return Vec::new();
        }
        let mut all = vec![Pass {
            work: 2.0,
            ..Pass::new("fs_apart")
        }];
        let own = measured(&mut all, Input::Pass(0), picture);
        let clock = v.clock();
        let beside = [-1, 1].map(|n| {
            let t = Time(clock.now.0.saturating_add(n * clock.frame.0));
            let there = v.choice("frames") == 1 && clock.span[0] <= t && t < clock.span[1];
            there.then_some(t)
        });
        let mut from = own.levels;
        if beside.iter().any(Option::is_some) {
            let mut inputs = vec![Input::Pass(0)];
            inputs.extend(beside.map(|t| t.map_or(Input::Source, Input::Moment)));
            inputs.push(own.whole);
            inputs.extend(own.color);
            let there = beside.map(|t| f32::from(u8::from(t.is_some())));
            let mixed = add(
                &mut all,
                Pass {
                    inputs,
                    numbers: [there[0], there[1], 0.0, 0.0],
                    work: 40.0,
                    ..Pass::new("fs_frames")
                },
            );
            from = levels(&mut all, mixed);
        }
        let clean = |all: &mut Vec<Pass>, entry, of: &[Input]| {
            let inputs = from.iter().chain(of).copied().collect();
            add(
                all,
                Pass {
                    inputs,
                    work: 40.0,
                    ..Pass::new(entry)
                },
            )
        };
        let bright = clean(&mut all, "fs_clean_bright", &own.bright);
        let color = clean(
            &mut all,
            "fs_clean_color",
            &[own.color[0], own.color[1], own.whole],
        );
        all.push(Pass {
            inputs: vec![Input::Source, bright, color],
            work: 2.0,
            ..Pass::new("fs_remove_grain")
        });
        all
    },
};

#[cfg(test)]
mod tests {
    /// The numbers in `match_grain.wgsl` are what the filter of `fs_coarser` makes.
    #[test]
    fn the_bands_overlap_as_the_shader_has_it() {
        let text = include_str!("shaders/match_grain.wgsl");
        let own = |w: f64| (6.0 + 8.0 * w.cos() + 2.0 * (2.0 * w).cos()) / 16.0;
        // What is left of a wave after so many steps.
        let left = |n: i32, w: f64| (0..n).map(|i| own(w * f64::from(1 << i))).product::<f64>();
        const N: i32 = 128;
        let mut seen = [[[0.0; 4]; 4]; 4];
        for (x, y) in (0..N).flat_map(|y| (0..N).map(move |x| (x, y))) {
            let [x, y] = [x, y].map(|v| f64::from(v) * std::f64::consts::TAU / f64::from(N));
            let p = [0, 1, 2, 3, 4].map(|n| left(n, x) * left(n, y));
            let b = [0, 1, 2, 3].map(|i| p[i] - p[i + 1]);
            for (j, m) in seen.iter_mut().enumerate() {
                for (i, row) in m.iter_mut().enumerate() {
                    for (k, v) in row.iter_mut().enumerate() {
                        *v += b[j] * b[j] * b[i] * b[k] / f64::from(N * N);
                    }
                }
            }
        }
        for (j, m) in seen.iter().enumerate() {
            let name = format!("const SEEN_{j}: mat4x4<f32> = mat4x4<f32>(");
            let from = text.split(&name).last();

            let own = from.and_then(|t| t.split(')').next()).expect("there");
            let own: Vec<f64> = own
                .split(',')
                .filter_map(|v| v.trim().parse().ok())
                .collect();
            assert_eq!(own.len(), 16);
            for (a, b) in own.iter().zip(m.iter().flatten()) {
                assert!((a / b - 1.0).abs() < 1e-3, "{j}: {a}, not {b}");
            }
        }
    }
}
