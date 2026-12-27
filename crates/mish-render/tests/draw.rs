// SPDX-License-Identifier: GPL-3.0-only
//! What effects draw, against the same worked out here.

mod common;

use common::{B, at, render_with, scrambled};
use mish_core::drawing::{Mask, MaskMode};
use mish_core::effect::Effect;
use mish_core::layer::Switch;
use mish_core::project::BitDepth;
use mish_core::property::{PropGroup, Property};
use mish_core::value::BezierPath;
use mish_core::{Command, Id, LayerRef, Value};
use mish_render::{Engine, RenderSettings};
use std::f64::consts::TAU;

type Own<'a> = &'a [(&'a str, Value)];

const W: u32 = 160;
const H: u32 = 120;
/// Around the layer there are so many pixels of nothing.
const EDGE: u32 = 10;
/// The colour of the layer, and how much of it is there.
const BELOW: [f64; 4] = [0.2, 0.4, 0.6, 0.5];

fn n(v: f64) -> Value {
    Value::Scalar(v)
}

fn xy(x: f64, y: f64) -> Value {
    Value::Vec2([x, y])
}

/// The masks that every layer with a stroke has, with their corners. They cut nothing.
const TRIANGLE: [[f64; 2]; 3] = [[30.3, 20.2], [120.5, 35.7], [60.1, 100.4]];
const BENT: [[f64; 2]; 3] = [[20.0, 110.0], [80.0, 92.0], [150.0, 105.0]];
/// Around this place, so far away.
const ROUND: ([f64; 2], f64) = ([95.0, 70.0], 30.0);

fn masks() -> [BezierPath; 3] {
    let straight = |all: &[[f64; 2]], closed| BezierPath {
        vertices: all.to_vec(),
        in_tangents: vec![[0.0; 2]; all.len()],
        out_tangents: vec![[0.0; 2]; all.len()],
        closed,
        ..BezierPath::default()
    };
    let ([x, y], r) = ROUND;
    let k = r * 0.552_284_75;
    let circle = BezierPath {
        vertices: vec![[x + r, y], [x, y + r], [x - r, y], [x, y - r]],
        in_tangents: vec![[0.0, -k], [k, 0.0], [0.0, k], [-k, 0.0]],
        out_tangents: vec![[0.0, k], [-k, 0.0], [0.0, -k], [k, 0.0]],
        closed: true,
        ..BezierPath::default()
    };
    [straight(&TRIANGLE, true), straight(&BENT, false), circle]
}

/// Gives a layer those masks.
fn masked(b: &mut B, at: LayerRef) -> Vec<Id> {
    let add = |(index, path)| {
        let id = b.p().peek_id();
        let mask = Mask {
            mode: MaskMode::None,
            ..Mask::new(id, "m")
        };
        let props = Mask::props(path);
        b.ap(Command::AddMask {
            at,
            index,
            mask,
            props,
        });
        id
    };
    masks().into_iter().enumerate().map(add).collect()
}

/// `Value::Mask(Some(Id(1)))` is the first of [`masks`], and so on.
fn scene(kind: &str, values: Own<'_>) -> (B, Id) {
    let mut b = B::new();
    b.depth(BitDepth::ThirtyTwo, false, None);
    let c = b.comp(W + 2 * EDGE, H + 2 * EDGE, [0.0; 3]);
    let l = b.solid(c, BELOW, W, H, [f64::from(EDGE); 2]);
    if !kind.is_empty() {
        let masks = match kind {
            "mask_stroke" => masked(&mut b, l),
            _ => Vec::new(),
        };
        let id = b.p().peek_id();
        let mut props = PropGroup::default();
        for (name, v) in values {
            let v = match v {
                Value::Mask(Some(Id(n))) => {
                    let own = masks.get(*n as usize - 1).copied();
                    Value::Mask(own.or(Some(Id(9999))))
                }
                v => v.clone(),
            };
            props.insert(&[(*name).to_owned()], Property::new(v));
        }
        b.ap(Command::AddEffect {
            at: l,
            index: 0,
            effect: Effect::new(id, kind),
            props,
        });
    }
    (b, c)
}

fn see(e: &mut Engine, kind: &str, values: Own<'_>, downsample: u32) -> (u32, Vec<f32>) {
    let (b, c) = scene(kind, values);
    let s = RenderSettings {
        transparent: true,
        downsample,
        ..RenderSettings::default()
    };
    render_with(e, b.p(), c, 0, &s)
}

/// How much is drawn on every pixel of the layer: with the drawing alone that is its alpha.
/// Beside the layer there has to be nothing.
fn parts(e: &mut Engine, kind: &str, values: Own<'_>) -> Vec<f64> {
    let mut own = values.to_vec();
    own.push(("blend", Value::Enum(2)));
    let (w, px) = see(e, kind, &own, 1);
    let mut out = Vec::new();
    for y in 0..H + 2 * EDGE {
        for x in 0..W + 2 * EDGE {
            let a = f64::from(at(&px, w, x, y)[3]);
            let on = (EDGE..EDGE + W).contains(&x) && (EDGE..EDGE + H).contains(&y);
            if on {
                out.push(a);
            } else {
                assert!(a == 0.0, "{kind} {x} {y}: {a} beside the layer");
            }
        }
    }
    out
}

/// Against a shape that a place is in or not, looked at in many places of each pixel.
#[track_caller]
fn covered(
    e: &mut Engine,
    kind: &str,
    values: Own<'_>,
    most: f64,
    is_in: impl Fn(f64, f64) -> bool,
) {
    const N: u32 = 16;
    let got = parts(e, kind, values);
    let (mut worst, mut sum) = (0.0f64, 0.0);
    for y in 0..H {
        for x in 0..W {
            let mut count = 0;
            for i in 0..N * N {
                let sub = |v: u32| (f64::from(v) + 0.5) / f64::from(N);
                if is_in(f64::from(x) + sub(i % N), f64::from(y) + sub(i / N)) {
                    count += 1;
                }
            }
            let want = f64::from(count) / f64::from(N * N);
            let own = got[(y * W + x) as usize];
            let off = (own - want).abs();
            assert!(off < most, "{kind} {x} {y}: {own}, not {want}");
            worst = worst.max(off);
            sum += want;
        }
    }
    let mean = sum / f64::from(W * H);
    println!("{kind}: worst {worst:.4}, {mean:.3} of it");
    assert!(mean > 0.01 && mean < 0.99, "there is something to see");
}

#[test]
fn a_checkerboard_and_a_grid_cover_what_they_should() {
    let Some(mut e) = common::engine() else {
        return;
    };
    for [w, h] in [[20.0, 12.0], [7.3, 11.9], [2.5, 3.1]] {
        let own = [
            ("anchor", xy(33.4, 21.7)),
            ("width", n(w)),
            ("height", n(h)),
        ];
        covered(&mut e, "checkerboard", &own, 0.07, |x, y| {
            let odd = ((x - 33.4) / w).floor() + ((y - 21.7) / h).floor();
            odd.rem_euclid(2.0) == 0.0
        });
        for border in [1.7, 0.4] {
            let mut own = own.to_vec();
            own.push(("border", n(border)));
            covered(&mut e, "grid", &own, 0.07, |x, y| {
                let near = |v: f64, size: f64| {
                    let v = v.rem_euclid(size);
                    v.min(size - v) < border / 2.0
                };
                near(x - 33.4, w) || near(y - 21.7, h)
            });
        }
    }
    // As small as pixels it is an even grey, not a pattern of its own.
    let own = [
        ("width", n(1.0)),
        ("height", n(1.0)),
        ("anchor", xy(0.5, 0.5)),
    ];
    let even = parts(&mut e, "checkerboard", &own);
    assert!(even.iter().all(|v| (v - 0.5).abs() < 1e-3));
}

#[test]
fn an_ellipse_a_ring_and_what_is_around_them() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let center = ("center", xy(71.3, 58.6));
    let far = |x: f64, y: f64| (x - 71.3).hypot(y - 58.6);
    let own = [center.clone(), ("width", n(90.0)), ("height", n(90.0))];
    covered(&mut e, "ellipse", &own, 0.1, |x, y| far(x, y) < 45.0);
    let mut ring = own.to_vec();
    ring.push(("thickness", n(7.0)));
    covered(&mut e, "ellipse", &ring, 0.1, |x, y| {
        (far(x, y) - 45.0).abs() < 3.5
    });
    ring.push(("invert", Value::Enum(1)));
    covered(&mut e, "ellipse", &ring, 0.1, |x, y| {
        (far(x, y) - 45.0).abs() >= 3.5
    });
    let flat = [center.clone(), ("width", n(130.0)), ("height", n(60.0))];
    covered(&mut e, "ellipse", &flat, 0.12, |x, y| {
        ((x - 71.3) / 65.0).powi(2) + ((y - 58.6) / 30.0).powi(2) < 1.0
    });
    // Half of a soft edge lies inside, half outside.
    let soft = [
        center,
        ("width", n(80.0)),
        ("height", n(80.0)),
        ("feather", n(20.0)),
    ];
    let got = parts(&mut e, "ellipse", &soft);
    for x in 0..W {
        let there = far(f64::from(x) + 0.5, 58.5);
        let want = (0.5 - (there - 40.0) / 20.0).clamp(0.0, 1.0);
        let own = got[(58 * W + x) as usize];
        assert!((own - want).abs() < 1e-3, "{x}: {own}, not {want}");
    }
}

/// Over the layer, only where it is, and without it.
#[test]
fn a_drawing_goes_with_the_layer_as_it_is_told() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let color = [0.9, 0.3, 0.1];
    let [r, g, b, a] = BELOW;
    let below = [r * a, g * a, b * a, a];
    for (blend, amount) in [(0, 1.0), (0, 0.4), (1, 1.0), (1, 0.4), (2, 0.4)] {
        let own = [
            ("width", n(500.0)),
            ("height", n(500.0)),
            ("color", Value::Color([color[0], color[1], color[2], 1.0])),
            ("blend", Value::Enum(blend)),
            ("amount", n(amount * 100.0)),
        ];
        let (w, px) = see(&mut e, "ellipse", &own, 1);
        let got = at(&px, w, EDGE + 40, EDGE + 40).map(f64::from);
        let want: [f64; 4] = std::array::from_fn(|i| {
            let paint = if i < 3 { color[i] } else { 1.0 };
            match blend {
                0 => below[i] * (1.0 - amount) + paint * amount,
                1 if i < 3 => below[i] * (1.0 - amount) + paint * a * amount,
                1 => a,
                _ => paint * amount,
            }
        });
        for i in 0..4 {
            assert!(
                (got[i] - want[i]).abs() < 1e-3,
                "{blend} {amount}: {got:?}, not {want:?}"
            );
        }
    }
    let (_, plain) = see(&mut e, "", &[], 1);
    for kind in [
        "checkerboard",
        "grid",
        "ellipse",
        "beam",
        "cells",
        "lightning",
    ] {
        assert_eq!(
            see(&mut e, kind, &[("amount", n(0.0))], 1).1,
            plain,
            "{kind}"
        );
    }
    let dark = [("brightness", n(0.0))];
    assert_eq!(see(&mut e, "lens_flare", &dark, 1).1, plain, "no light");
}

#[test]
fn a_beam_goes_from_one_point_to_the_other() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let (start, end) = ([20.0, 30.0], [130.0, 95.0]);
    let way = [end[0] - start[0], end[1] - start[1]];
    let long = f64::hypot(way[0], way[1]);
    for time in [0.0, 20.0, 50.0, 85.0, 100.0] {
        let own = [
            ("start", xy(start[0], start[1])),
            ("end", xy(end[0], end[1])),
            ("length", n(40.0)),
            ("time", n(time)),
            ("start_width", n(8.0)),
            ("end_width", n(16.0)),
            ("softness", n(0.0)),
        ];
        let got = parts(&mut e, "beam", &own);
        let last = time / 100.0 * 1.4;
        let (a, b) = (f64::clamp(last - 0.4, 0.0, 1.0), f64::clamp(last, 0.0, 1.0));
        for y in 0..H {
            for x in 0..W {
                let d = [f64::from(x) + 0.5 - start[0], f64::from(y) + 0.5 - start[1]];
                let t = ((d[0] * way[0] + d[1] * way[1]) / long / long).clamp(a, b);
                let far = f64::hypot(d[0] - way[0] * t, d[1] - way[1] * t);
                let half = 4.0 + 4.0 * t;
                let own = got[(y * W + x) as usize];
                if b - a < 1e-6 || far > half + 1.0 {
                    assert!(own < 1e-3, "{time}, {x} {y}: {own}");
                } else if far < half - 1.0 {
                    assert!(own > 0.999, "{time}, {x} {y}: {own}");
                }
            }
        }
        let lit = got.iter().sum::<f64>();
        assert_eq!(lit > 1.0, b - a > 1e-6, "{time}: {lit}");
    }
}

/// The nearest of all points, found by looking at all of them.
#[test]
fn every_place_belongs_to_the_nearest_point() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let two = |c: [i64; 2], seed: u32| {
        let h = scrambled([c[0], c[1], 0], seed);
        [
            f64::from(h >> 16) / 65535.0,
            f64::from(h & 0xffff) / 65535.0,
        ]
    };
    for (kind, disorder, turn) in [(0, 100.0, 0.0), (1, 80.0, 130.0), (2, 100.0, 500.0)] {
        let own = [
            ("kind", Value::Enum(kind)),
            ("size", n(17.0)),
            ("offset", xy(5.0, 3.0)),
            ("disorder", n(disorder)),
            ("evolution", n(turn)),
            ("seed", n(9.0)),
            ("blend", Value::Enum(2)),
        ];
        let (w, px) = see(&mut e, "cells", &own, 1);
        for (x, y) in (0..H)
            .step_by(3)
            .flat_map(|y| (0..W).step_by(3).map(move |x| (x, y)))
        {
            let p = [
                (f64::from(x) + 0.5 - 5.0) / 17.0,
                (f64::from(y) + 0.5 - 3.0) / 17.0,
            ];
            let mut all: Vec<(f64, [f64; 2], [i64; 2])> = Vec::new();
            for i in -2..13 {
                for j in -2..13 {
                    let r = two([i, j], 9);
                    let at = |k: usize, c: i64| {
                        let round = (TAU * (turn / 360.0 + r[k])).sin();
                        c as f64 + 0.5 + 0.5 * disorder / 100.0 * round
                    };
                    let there = [at(0, i), at(1, j)];
                    let far = (there[0] - p[0]).hypot(there[1] - p[1]);
                    all.push((far, there, [i, j]));
                }
            }
            all.sort_by(|a, b| a.0.total_cmp(&b.0));
            let (a, b) = (all[0], all[1]);
            let want = match kind {
                0 => 1.0 - a.0,
                // Twice as far as the nearest line that lies half way to another point.
                1 => {
                    let lines = all[1..].iter().map(|o| {
                        let between = (a.1[0] - o.1[0]).hypot(a.1[1] - o.1[1]);
                        (o.0 * o.0 - a.0 * a.0) / between
                    });
                    lines.fold(1.0, f64::min)
                }
                _ if b.0 - a.0 < 1e-3 => continue,
                _ => two(a.2, 9 + 7919)[0],
            };
            let own = f64::from(at(&px, w, EDGE + x, EDGE + y)[0]);
            let want = want.clamp(0.0, 1.0);
            assert!(
                (own - want).abs() < 2e-3,
                "{kind} {x} {y}: {own}, not {want}"
            );
        }
    }
    // After a whole turn all of them are back.
    let at = |turn: f64| [("size", n(20.0)), ("evolution", n(turn))];
    let (_, first) = see(&mut e, "cells", &at(0.0), 1);
    let (_, half) = see(&mut e, "cells", &at(180.0), 1);
    let (_, whole) = see(&mut e, "cells", &at(360.0), 1);
    let far = |b: &[f32]| {
        first
            .iter()
            .zip(b)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f32::max)
    };
    assert!(
        far(&whole) < 1e-3 && far(&half) > 0.1,
        "{} {}",
        far(&whole),
        far(&half)
    );
}

#[test]
fn lightning_goes_from_end_to_end_and_flickers() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let with = |more: &[(&'static str, Value)]| -> Vec<(&'static str, Value)> {
        let mut own = vec![
            ("start", xy(80.5, 10.5)),
            ("end", xy(80.5, 109.5)),
            ("width", n(3.0)),
            ("glow", n(12.0)),
            ("seed", n(5.0)),
        ];
        own.extend_from_slice(more);
        own
    };
    let bolt = parts(&mut e, "lightning", &with(&[("branches", n(0.0))]));
    let row =
        |px: &[f64], y: u32| -> Vec<f64> { (0..W).map(|x| px[(y * W + x) as usize]).collect() };
    let mut places = Vec::new();
    for y in 11..109 {
        let row = row(&bolt, y);
        let (x, most) = row
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .expect("a row");
        assert!(*most > 0.95, "it is whole at {y}: {most}");
        places.push(x as f64 + 0.5);
    }
    let aside = places.iter().map(|x| (x - 80.5).abs()).fold(0.0, f64::max);
    assert!(
        (places[0] - 80.5).abs() < 3.0 && (places[97] - 80.5).abs() < 3.0,
        "{places:?}"
    );
    assert!(aside > 3.0 && aside < 45.0, "it goes to its sides: {aside}");
    // Straight without them.
    let still = [("branches", n(0.0)), ("amplitude", n(0.0))];
    let line = parts(&mut e, "lightning", &with(&still));
    for y in 12..108 {
        let row = row(&line, y);
        assert!(row[80] > 0.999 && row[70] < 0.2 && row[60] == 0.0, "{y}");
    }
    let sum = |px: &[f64]| px.iter().sum::<f64>();
    let more = parts(&mut e, "lightning", &with(&[("branches", n(6.0))]));
    assert!(
        sum(&more) > 1.2 * sum(&bolt),
        "{} {}",
        sum(&more),
        sum(&bolt)
    );
    assert!(
        more.iter().zip(&bolt).all(|(a, b)| a - b > -1e-4),
        "the bolt stays"
    );
    let later = parts(
        &mut e,
        "lightning",
        &with(&[("branches", n(0.0)), ("evolution", n(90.0))]),
    );
    assert_ne!(later, bolt);
}

#[test]
fn a_lens_adds_light_and_throws_it_across_the_middle() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let light = [40.5, 30.5];
    let with = |more: &[(&'static str, Value)]| -> Vec<(&'static str, Value)> {
        let mut own = vec![("light", xy(light[0], light[1])), ("size", n(60.0))];
        own.extend_from_slice(more);
        own
    };
    let (w, plain) = see(&mut e, "", &[], 1);
    let (_, lit) = see(&mut e, "lens_flare", &with(&[]), 1);
    let red = |px: &[f32], x: f64, y: f64| at(px, w, EDGE + x as u32, EDGE + y as u32)[0];
    assert!(
        lit.iter().zip(&plain).all(|(a, b)| a - b > -1e-5),
        "it takes nothing away"
    );
    assert!(red(&lit, light[0], light[1]) > 1.5);
    // The middle is at 80, 60: one of the spots lies across it.
    let across = [
        80.0 - (light[0] - 80.0) * 0.5,
        60.0 - (light[1] - 60.0) * 0.5,
    ];
    let (_, none) = see(&mut e, "lens_flare", &with(&[("ghosts", n(0.0))]), 1);
    let gain = |x: f64, y: f64| red(&lit, x, y) - red(&none, x, y);
    assert!(gain(across[0], across[1]) > 0.1 && gain(across[0], 120.0 - across[1]) < 0.01);
    // As many rays as it is told, turned as it is told.
    let rays = |e: &mut Engine, turn: f64| {
        let mut own = with(&[]);
        own.extend([("rays", n(4.0)), ("ghosts", n(0.0)), ("turn", n(turn))]);
        let (_, px) = see(e, "lens_flare", &own, 1);
        [0.0, 45.0f64].map(|a| {
            let (s, c) = a.to_radians().sin_cos();
            red(&px, light[0] + 25.0 * c, light[1] + 25.0 * s)
        })
    };
    let [ahead, between] = rays(&mut e, 0.0);
    assert!(ahead > between + 0.1, "{ahead} {between}");
    let [ahead, between] = rays(&mut e, 45.0);
    assert!(between > ahead + 0.1, "{ahead} {between}");
}

/// A preview of half the size shows the same.
#[test]
fn drawings_are_the_same_at_half_the_size() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let some: [(&str, Vec<(&str, Value)>); 6] = [
        (
            "checkerboard",
            vec![("width", n(31.0)), ("height", n(23.0))],
        ),
        (
            "grid",
            vec![("width", n(31.0)), ("height", n(23.0)), ("border", n(6.0))],
        ),
        (
            "ellipse",
            vec![
                ("width", n(90.0)),
                ("height", n(60.0)),
                ("thickness", n(9.0)),
            ],
        ),
        (
            "beam",
            vec![("start_width", n(20.0)), ("end_width", n(30.0))],
        ),
        ("cells", vec![("size", n(40.0))]),
        ("lens_flare", vec![("size", n(90.0))]),
    ];
    for (kind, own) in &some {
        let (w, whole) = see(&mut e, kind, own, 1);
        let (hw, half) = see(&mut e, kind, own, 2);
        let mut sum = 0.0;
        let (sw, sh) = ((W + 2 * EDGE) / 2, (H + 2 * EDGE) / 2);
        for (x, y) in (0..sh).flat_map(|y| (0..sw).map(move |x| (x, y))) {
            let four = [(0, 0), (1, 0), (0, 1), (1, 1)];
            let mean = four.map(|(i, j)| at(&whole, w, 2 * x + i, 2 * y + j)[0]);
            let mean = mean.iter().sum::<f32>() / 4.0;
            sum += f64::from((at(&half, hw, x, y)[0] - mean).abs());
        }
        let off = sum / f64::from(sw * sh);
        println!("{kind}: {off:.4}");
        assert!(off < 0.012, "{kind}: {off}");
    }
}

/// As [`covered`]. In a pixel where two edges meet a stroke may be weaker than it should be, but
/// those are few.
#[track_caller]
fn stroked(e: &mut Engine, values: Own<'_>, is_in: impl Fn(f64, f64) -> bool) {
    const N: u32 = 8;
    let got = parts(e, "mask_stroke", values);
    let (mut few, mut sum) = (0, 0.0);
    for y in 0..H {
        for x in 0..W {
            let sub = |v: u32| (f64::from(v) + 0.5) / f64::from(N);
            let all = (0..N * N).map(|i| (f64::from(x) + sub(i % N), f64::from(y) + sub(i / N)));
            let count = all.filter(|(x, y)| is_in(*x, *y)).count();
            let want = count as f64 / f64::from(N * N);
            let own = got[(y * W + x) as usize];
            let off = own - want;
            assert!(off < 0.13 && off > -0.55, "{x} {y}: {own}, not {want}");
            few += u32::from(off < -0.13);
            sum += want;
        }
    }
    assert!(few < 25, "{few} pixels are too weak");
    assert!(sum > 100.0, "there is something to see");
}

/// How far a place is from the straight lines between these corners.
fn away(x: f64, y: f64, corners: &[[f64; 2]]) -> f64 {
    let far = |w: &[[f64; 2]]| {
        let ([a, b], [c, d]) = (w[0], w[1]);
        let long = (c - a).powi(2) + (d - b).powi(2);
        let t = (((x - a) * (c - a) + (y - b) * (d - b)) / long.max(1e-12)).clamp(0.0, 1.0);
        (x - a - (c - a) * t).hypot(y - b - (d - b) * t)
    };
    corners.windows(2).map(far).fold(f64::INFINITY, f64::min)
}

/// The corners of a line between two places on it, counted along it.
fn cut(corners: &[[f64; 2]], a: f64, b: f64) -> Vec<[f64; 2]> {
    let mut out = Vec::new();
    let mut before = 0.0;
    for w in corners.windows(2) {
        let long = (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
        let at = |v: f64| [0, 1].map(|i| w[0][i] + (w[1][i] - w[0][i]) * (v - before) / long);
        let (from, to) = (a.max(before), b.min(before + long));
        if from < to {
            out.extend([at(from), at(to)]);
        }
        before += long;
    }
    out
}

fn around(corners: &[[f64; 2]]) -> f64 {
    let long = |w: &[[f64; 2]]| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
    corners.windows(2).map(long).sum()
}

fn mask(n: u64) -> (&'static str, Value) {
    ("mask", Value::Mask(Some(Id(n))))
}

#[test]
fn a_stroke_covers_what_is_near_its_mask() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let closed = [TRIANGLE.as_slice(), &TRIANGLE[..1]].concat();
    let round = |x: f64, y: f64| (x - ROUND.0[0]).hypot(y - ROUND.0[1]) - ROUND.1;
    for wide in [2.4, 11.0] {
        let half = wide / 2.0;
        let own = |which| [mask(which), ("width", n(wide))];
        stroked(&mut e, &own(1), |x, y| away(x, y, &closed) < half);
        stroked(&mut e, &own(2), |x, y| away(x, y, &BENT) < half);
        stroked(&mut e, &own(3), |x, y| round(x, y).abs() < half);
        stroked(&mut e, &own(3)[1..], |x, y| {
            away(x, y, &closed).min(away(x, y, &BENT)) < half || round(x, y).abs() < half
        });
    }
    // Thinner than a pixel there is as much of it as there should be.
    for wide in [0.1, 0.4, 0.8] {
        let own = [mask(2), ("width", n(wide))];
        let sum: f64 = parts(&mut e, "mask_stroke", &own).iter().sum();
        let want = around(&BENT) * wide;
        assert!((sum / want - 1.0).abs() < 0.05, "{wide}: {sum}, not {want}");
    }
    // A mask that was deleted.
    let gone = parts(&mut e, "mask_stroke", &[mask(7)]);
    assert!(gone.iter().all(|v| *v == 0.0));
}

#[test]
fn a_part_of_a_stroke_goes_along_its_masks() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let closed = [TRIANGLE.as_slice(), &TRIANGLE[..1]].concat();
    let long = around(&closed);
    let of = |more: &[(&'static str, Value)], a: f64, b: f64| {
        let mut own = vec![("width", n(6.0)), ("start", n(a)), ("end", n(b))];
        own.extend_from_slice(more);
        own
    };
    for (a, b) in [(0.0, 30.0), (20.0, 85.0), (85.0, 20.0)] {
        let some = cut(
            &closed,
            f64::min(a, b) / 100.0 * long,
            f64::max(a, b) / 100.0 * long,
        );
        let own = of(&[mask(1)], a, b);
        stroked(&mut e, &own, |x, y| away(x, y, &some) < 3.0);
    }
    // All of them: one after the other, or each on its own.
    let circle = TAU * ROUND.1;
    let all = long + around(&BENT) + circle;
    let end = (long + 50.0) / all;
    let bent = cut(&BENT, 0.0, 50.0);
    stroked(&mut e, &of(&[], 0.0, end * 100.0), |x, y| {
        away(x, y, &closed).min(away(x, y, &bent)) < 3.0
    });
    let half = cut(&closed, 0.0, long / 2.0);
    let bent = cut(&BENT, 0.0, around(&BENT) / 2.0);
    let ([cx, cy], r) = ROUND;
    let own = of(&[("in_turn", Value::Enum(0))], 0.0, 50.0);
    stroked(&mut e, &own, |x, y| {
        // The circle goes down from its right side.
        let ends = (x - cx - r).hypot(y - cy).min((x - cx + r).hypot(y - cy));
        let ring = y >= cy && ((x - cx).hypot(y - cy) - r).abs() < 3.0;
        ring || ends < 3.0 || away(x, y, &half).min(away(x, y, &bent)) < 3.0
    });
    let none = parts(&mut e, "mask_stroke", &of(&[], 40.0, 40.0));
    assert!(none.iter().all(|v| *v == 0.0));
}

#[test]
fn dabs_and_soft_edges() {
    let Some(mut e) = common::engine() else {
        return;
    };
    // Every 12 along the line.
    let own = [mask(2), ("width", n(8.0)), ("spacing", n(150.0))];
    let line = around(&BENT);
    let dabs: Vec<[f64; 2]> = (0..)
        .map(|i| f64::from(i) * 12.0)
        .take_while(|v| *v < line)
        .map(|v| {
            if v == 0.0 {
                BENT[0]
            } else {
                cut(&BENT, 0.0, v)[..].last().copied().unwrap()
            }
        })
        .collect();
    stroked(&mut e, &own, |x, y| {
        dabs.iter().any(|d| (x - d[0]).hypot(y - d[1]) < 4.0)
    });
    // From the middle out it only gets less: whole up to where the soft part begins, half of it in
    // the middle of that, nothing from the edge on.
    for soft in [40.0, 100.0] {
        let own = [mask(3), ("width", n(40.0)), ("softness", n(soft))];
        let got = parts(&mut e, "mask_stroke", &own);
        let begins = 20.0 * (1.0 - soft / 100.0);
        for y in 0..H {
            for x in 0..W {
                let p = [
                    f64::from(x) + 0.5 - ROUND.0[0],
                    f64::from(y) + 0.5 - ROUND.0[1],
                ];
                let far = (p[0].hypot(p[1]) - ROUND.1).abs();
                let s = ((20.0 - far) / (20.0 - begins)).clamp(0.0, 1.0);
                let want = s * s * (3.0 - 2.0 * s);
                let own = got[(y * W + x) as usize];
                assert!(
                    (own - want).abs() < 0.03,
                    "{soft}, {x} {y}: {own}, not {want}"
                );
            }
        }
    }
}

/// The layer where the brush has been, and nothing else.
#[test]
fn a_stroke_shows_the_layer_where_it_has_been() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let with = |blend, amount| {
        [
            mask(1),
            ("width", n(14.0)),
            ("softness", n(50.0)),
            ("blend", Value::Enum(blend)),
            ("amount", n(amount)),
        ]
    };
    let (_, part) = see(&mut e, "mask_stroke", &with(2, 100.0), 1);
    let (_, plain) = see(&mut e, "", &[], 1);
    for amount in [100.0, 30.0] {
        let (_, got) = see(&mut e, "mask_stroke", &with(3, amount), 1);
        for (i, v) in got.iter().enumerate() {
            let want = plain[i] * part[i / 4 * 4 + 3] * amount as f32 / 100.0;
            assert!((v - want).abs() < 1e-3, "{i}: {v}, not {want}");
        }
    }
    assert!(
        see(&mut e, "mask_stroke", &with(3, 0.0), 1)
            .1
            .iter()
            .all(|v| *v == 0.0)
    );
    assert_eq!(see(&mut e, "mask_stroke", &with(0, 0.0), 1).1, plain);
}

/// In half the resolution it is the same picture, only smaller.
#[test]
fn a_stroke_is_the_same_in_half_the_resolution() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let own = [("width", n(9.0)), ("blend", Value::Enum(2))];
    let (w, whole) = see(&mut e, "mask_stroke", &own, 1);
    let (half, small) = see(&mut e, "mask_stroke", &own, 2);
    assert_eq!(half * 2, w);
    let (mut worst, mut few) = (0.0f32, 0);
    for y in 0..small.len() as u32 / 4 / half {
        for x in 0..half {
            let of = |i, j| at(&whole, w, 2 * x + i, 2 * y + j)[3];
            let want = (of(0, 0) + of(1, 0) + of(0, 1) + of(1, 1)) / 4.0;
            let off = (at(&small, half, x, y)[3] - want).abs();
            worst = worst.max(off);
            few += u32::from(off > 0.13);
        }
    }
    // Where edges meet, as in `stroked`.
    assert!(worst < 0.55 && few < 25, "{worst}, {few}");
}

/// On an adjustment layer it is drawn over what is below, where the masks are in the frame.
#[test]
fn an_adjustment_layer_has_a_stroke_too() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let mut b = B::new();
    b.depth(BitDepth::ThirtyTwo, false, None);
    let c = b.comp(W, H, [0.0; 3]);
    let _ = b.solid(c, [0.0, 0.0, 1.0, 1.0], W, H, [0.0; 2]);
    let l = b.solid(c, [1.0; 4], W, H, [0.0; 2]);
    b.ap(Command::SetSwitch {
        at: l,
        switch: Switch::Adjustment,
        on: true,
    });
    let own = masked(&mut b, l);
    let mut props = PropGroup::default();
    for (name, v) in [("mask", Value::Mask(Some(own[1]))), ("width", n(10.0))] {
        props.insert(&[name.to_owned()], Property::new(v));
    }
    let id = b.p().peek_id();
    b.ap(Command::AddEffect {
        at: l,
        index: 0,
        effect: Effect::new(id, "mask_stroke"),
        props,
    });
    let (w, px) = render_with(&mut e, b.p(), c, 0, &RenderSettings::default());
    for y in 0..H {
        for x in 0..W {
            let far = away(f64::from(x) + 0.5, f64::from(y) + 0.5, &BENT);
            let red = at(&px, w, x, y)[0];
            if far < 4.0 {
                assert!(red > 0.999, "{x} {y}: {red}");
            } else if far > 6.0 {
                assert!(red < 1e-3, "{x} {y}: {red}");
            }
        }
    }
}
