// SPDX-License-Identifier: GPL-3.0-only
//! Effects that look at the picture before they change its tones, and the vignette of a grade.

mod common;

use common::{B, at, close, render_with};
use mish_core::effect::Effect;
use mish_core::project::BitDepth;
use mish_core::property::{PropGroup, Property};
use mish_core::{Command, Id, LayerRef, Value};
use mish_render::{Engine, RenderSettings};

const SIZE: [u32; 2] = [256, 160];

fn n(v: f64) -> Value {
    Value::Scalar(v)
}

fn rgb([r, g, b]: [f64; 3]) -> Value {
    Value::Color([r, g, b, 1.0])
}

fn add(b: &mut B, at: LayerRef, index: usize, kind: &str, values: &[(&str, Value)]) {
    let id = b.p().peek_id();
    let mut props = PropGroup::default();
    for (name, v) in values {
        props.insert(&[(*name).to_owned()], Property::new(v.clone()));
    }
    b.ap(Command::AddEffect {
        at,
        index,
        effect: Effect::new(id, kind),
        props,
    });
}

/// A layer that goes from one colour on the left to another on the right.
fn ramp(linear: bool, from: [f64; 3], to: [f64; 3]) -> (B, Id, LayerRef) {
    let mut b = B::new();
    b.depth(BitDepth::ThirtyTwo, linear, None);
    let c = b.comp(SIZE[0], SIZE[1], [0.0; 3]);
    let l = b.solid(c, [1.0; 4], SIZE[0], SIZE[1], [0.0; 2]);
    let values = [
        ("start", Value::Vec2([0.0, 0.0])),
        ("end", Value::Vec2([f64::from(SIZE[0]), 0.0])),
        ("start_color", rgb(from)),
        ("end_color", rgb(to)),
    ];
    add(&mut b, l, 0, "gradient", &values);
    (b, c, l)
}

fn see(e: &mut Engine, b: &B, c: Id, s: &RenderSettings) -> (u32, Vec<f32>) {
    render_with(e, b.p(), c, 0, s)
}

#[test]
fn black_and_white_are_found() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let whole = RenderSettings::default();
    let (from, to) = ([0.3, 0.2, 0.1], [0.7, 0.9, 0.5]);
    for (way, name) in ["levels", "contrast", "color"].iter().enumerate() {
        let (mut b, c, l) = ramp(false, from, to);
        let cut = [("cut_black", n(0.0)), ("cut_white", n(0.0))];
        let mut values = vec![("way", Value::Enum(way as u32))];
        values.extend(cut);
        add(&mut b, l, 1, "auto_tones", &values);
        let (w, px) = see(&mut e, &b, c, &whole);
        for x in [3, 60, 128, 200, 252] {
            let t = (f64::from(x) + 0.5) / f64::from(SIZE[0]);
            let own = [0, 1, 2].map(|i| from[i] + (to[i] - from[i]) * t);
            let want = match way {
                // Each goes from black to white, and so all are one grey.
                0 | 2 => [t; 3],
                _ => own.map(|v| (v - 0.1) / 0.8),
            };
            let [r, g, b] = want.map(|v| v as f32);
            let got = at(&px, w, x, 80);
            assert!(
                close(got, [r, g, b, 1.0], 0.015),
                "{name} at {x}: {got:?}, not {want:?}"
            );
        }
        // A part of the frame, and a smaller one, have found the same.
        let part = RenderSettings {
            region: Some([100, 40, 32, 32]),
            ..RenderSettings::default()
        };
        let (pw, ppx) = see(&mut e, &b, c, &part);
        assert!(
            close(at(&ppx, pw, 16, 16), at(&px, w, 116, 56), 1e-4),
            "{name}"
        );
        let half = RenderSettings {
            downsample: 2,
            ..RenderSettings::default()
        };
        let (hw, hpx) = see(&mut e, &b, c, &half);
        assert!(
            close(at(&hpx, hw, 58, 28), at(&px, w, 116, 56), 0.01),
            "{name}"
        );
    }
}

/// The middle of a channel that lies too high comes down to that of the others.
#[test]
fn a_cast_goes_away() {
    let Some(mut e) = common::engine() else {
        return;
    };
    for linear in [false, true] {
        let (mut b, c, l) = ramp(linear, [0.0; 3], [1.0; 3]);
        add(
            &mut b,
            l,
            1,
            "levels",
            &[("channel", Value::Enum(3)), ("gamma", n(1.6))],
        );
        add(&mut b, l, 2, "auto_tones", &[("way", Value::Enum(2))]);
        let (w, px) = see(&mut e, &b, c, &RenderSettings::default());
        for x in [40, 128, 220] {
            let [r, g, b, _] = at(&px, w, x, 80);
            assert!(
                (r - g).abs() < 1e-3 && (b - r).abs() < 0.02,
                "linear {linear}, {x}: {r} {g} {b}"
            );
        }
    }
}

/// Nothing is made of a picture that has one tone, or none.
#[test]
fn one_tone_stays() {
    let Some(mut e) = common::engine() else {
        return;
    };
    for color in [[0.0; 3], [0.02, 0.01, 0.03], [0.5; 3], [1.0; 3]] {
        for way in 0..3 {
            let (mut b, c, l) = ramp(false, color, color);
            add(&mut b, l, 1, "auto_tones", &[("way", Value::Enum(way))]);
            let (w, px) = see(&mut e, &b, c, &RenderSettings::default());
            let [r, g, bl] = color.map(|v| v as f32);
            let got = at(&px, w, 100, 80);
            assert!(
                close(got, [r, g, bl, 1.0], 0.01),
                "{color:?}, {way}: {got:?}"
            );
        }
        for way in 0..2 {
            let (mut b, c, l) = ramp(false, color, color);
            add(&mut b, l, 1, "equalize", &[("way", Value::Enum(way))]);
            let (w, px) = see(&mut e, &b, c, &RenderSettings::default());
            let [r, g, bl] = color.map(|v| v as f32);
            let got = at(&px, w, 100, 80);
            assert!(
                close(got, [r, g, bl, 1.0], 1e-3),
                "{color:?}, {way}: {got:?}"
            );
        }
    }
}

/// Wherever the tones of a picture lie, they are spread from black to white.
#[test]
fn tones_are_spread_evenly() {
    let Some(mut e) = common::engine() else {
        return;
    };
    for linear in [false, true] {
        for way in 0..2u32 {
            // Most of it is dark, and each channel lies elsewhere.
            let (mut b, c, l) = ramp(false, [0.05, 0.1, 0.02], [0.6, 0.7, 0.9]);
            let bend = [("gamma", n(0.5))];
            add(&mut b, l, 1, "levels", &bend);
            b.depth(BitDepth::ThirtyTwo, linear, None);
            add(&mut b, l, 2, "equalize", &[("way", Value::Enum(way))]);
            let (w, px) = see(&mut e, &b, c, &RenderSettings::default());
            let shown = |c: [f32; 4]| {
                [c[0], c[1], c[2]].map(|v| {
                    let v = f64::from(v);
                    if linear {
                        mish_color::linear_to_srgb(v)
                    } else {
                        v
                    }
                })
            };
            for x in [3, 30, 60, 128, 200, 252] {
                // As far as it is from the left, so much of the picture is darker.
                let t = (f64::from(x) + 0.5) / f64::from(SIZE[0]);
                let [r, g, bl] = shown(at(&px, w, x, 80));
                let what = format!("linear {linear}, way {way}, {x}: {r} {g} {bl}, not {t}");
                if way == 0 {
                    let light = 0.2126 * r + 0.7152 * g + 0.0722 * bl;
                    assert!((light - t).abs() < 0.02, "{what}");
                    assert!(r.max(g).max(bl) < 1.001, "{what}");
                } else {
                    assert!([r, g, bl].iter().all(|v| (v - t).abs() < 0.02), "{what}");
                }
            }
            // A part of the frame, a small one too, and a smaller frame have found the same.
            for region in [[100, 40, 32, 32], [110, 50, 12, 12]] {
                let part = RenderSettings {
                    region: Some(region),
                    ..RenderSettings::default()
                };
                let (pw, ppx) = see(&mut e, &b, c, &part);
                let [x, y] = [116 - region[0], 56 - region[1]];
                let (got, all) = (at(&ppx, pw, x, y), at(&px, w, 116, 56));
                assert!(close(got, all, 2e-3), "{region:?}: {got:?}, not {all:?}");
            }
            let half = RenderSettings {
                downsample: 2,
                ..RenderSettings::default()
            };
            let (hw, hpx) = see(&mut e, &b, c, &half);
            let (got, all) = (at(&hpx, hw, 58, 28), at(&px, w, 116, 56));
            assert!(close(got, all, 0.015), "half: {got:?}, not {all:?}");
        }
    }
}

/// What the effect makes of a wide place of one brightness.
fn opened(x: f64, shadows: f64, highlights: f64) -> f64 {
    let dark = (1.0 - x / 0.5).max(0.0);
    let x = (x * (2.0 * shadows * dark * dark).exp2()).min(1.0);
    let bright = (1.0 - (1.0 - x) / 0.5).max(0.0);
    x - 0.2 * highlights * bright * bright
}

#[test]
fn shadows_and_highlights_are_opened_without_a_halo() {
    let Some(mut e) = common::engine() else {
        return;
    };
    for linear in [false, true] {
        let mut b = B::new();
        b.depth(BitDepth::ThirtyTwo, linear, None);
        let c = b.comp(SIZE[0], SIZE[1], [0.0; 3]);
        let l = b.solid(c, [1.0; 4], SIZE[0], SIZE[1], [0.0; 2]);
        // Dark on the left of a hard edge, bright on the right.
        let half = Value::Vec2([128.0, 0.0]);
        let edge = [
            ("start", half.clone()),
            ("end", Value::Vec2([128.01, 0.0])),
            ("start_color", rgb([0.1; 3])),
            ("end_color", rgb([0.9; 3])),
        ];
        add(&mut b, l, 0, "gradient", &edge);
        let values = [
            ("shadows", n(80.0)),
            ("highlights", n(60.0)),
            ("radius", n(20.0)),
        ];
        add(&mut b, l, 1, "shadows_highlights", &values);
        let (w, px) = see(&mut e, &b, c, &RenderSettings::default());
        for x in [2, 60, 100, 115, 124, 131, 140, 155, 200, 253] {
            let from = if x < 128 { 0.1 } else { 0.9 };
            let mut want = opened(from, 0.8, 0.6);
            if linear {
                want = mish_color::srgb_to_linear(want);
            }
            let got = at(&px, w, x, 80)[0];
            // Beside the edge the line fits a little less well than far from it.
            assert!(
                (f64::from(got) - want).abs() < 0.04,
                "linear {linear}, {x}: {got}, not {want}"
            );
        }
    }
}

/// Whatever is opened, what was brighter stays brighter.
#[test]
fn tones_keep_their_order() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let all = [
        (
            "shadows_highlights",
            vec![
                ("shadows", n(100.0)),
                ("highlights", n(100.0)),
                ("radius", n(0.0)),
            ],
        ),
        (
            "grade",
            vec![
                ("contrast", n(-100.0)),
                ("shadows", n(100.0)),
                ("highlights", n(-100.0)),
                ("whites", n(-100.0)),
                ("blacks", n(100.0)),
            ],
        ),
        (
            "grade",
            vec![
                ("contrast", n(100.0)),
                ("shadows", n(-100.0)),
                ("highlights", n(100.0)),
                ("whites", n(100.0)),
                ("blacks", n(-100.0)),
            ],
        ),
    ];
    for (kind, values) in all {
        let (mut b, c, l) = ramp(false, [0.0; 3], [1.0; 3]);
        add(&mut b, l, 1, kind, &values);
        let (w, px) = see(&mut e, &b, c, &RenderSettings::default());
        let row: Vec<f32> = (0..w).map(|x| at(&px, w, x, 80)[1]).collect();
        let back = row.windows(2).find(|v| v[1] < v[0] - 1e-5);
        assert!(back.is_none(), "{kind} {values:?}: {back:?}");
    }
}

#[test]
fn a_vignette_lies_on_the_layer() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let run = |e: &mut Engine, more: &[(&str, Value)], s: &RenderSettings| {
        let (mut b, c, l) = ramp(true, [0.5; 3], [0.5; 3]);
        let mut values = vec![("vignette", n(-50.0)), ("vignette_softness", n(40.0))];
        values.extend(more.iter().cloned());
        add(&mut b, l, 1, "grade", &values);
        see(e, &b, c, s)
    };
    let light = |t: f64| mish_color::srgb_to_linear(0.5) * (-2.0 * t).exp2();
    let smooth = |x: f64| {
        let t = ((x - 0.45) / 0.6).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    // Round as the layer is, round, and with corners.
    for (round, name) in [(0.0, "ellipse"), (100.0, "circle"), (-100.0, "frame")] {
        let whole = RenderSettings::default();
        let (w, px) = run(&mut e, &[("vignette_round", n(round))], &whole);
        for (x, y) in [(128, 80), (200, 80), (128, 140), (250, 10), (30, 40)] {
            let mut q = [
                (f64::from(x) + 0.5) / 128.0 - 1.0,
                (f64::from(y) + 0.5) / 80.0 - 1.0,
            ]
            .map(f64::abs);
            if round > 0.0 {
                q[1] *= 160.0 / 256.0;
            }
            let p = if round < 0.0 { 12.0 } else { 2.0 };
            let far = (q[0].powf(p) + q[1].powf(p)).powf(1.0 / p);
            let want = light(smooth(far));
            let got = at(&px, w, x, y)[1];
            assert!(
                (f64::from(got) - want).abs() < 2e-3,
                "{name} at {x}, {y}: {got}, not {want}"
            );
        }
        let part = RenderSettings {
            region: Some([180, 90, 60, 60]),
            ..RenderSettings::default()
        };
        let (pw, ppx) = run(&mut e, &[("vignette_round", n(round))], &part);
        assert!(
            close(at(&ppx, pw, 40, 40), at(&px, w, 220, 130), 1e-4),
            "{name}"
        );
    }
}
