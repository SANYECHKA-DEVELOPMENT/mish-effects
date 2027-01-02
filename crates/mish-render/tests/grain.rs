// SPDX-License-Identifier: GPL-3.0-only
//! Noise and grain: made, matched to a film whose grain is known, and taken away; the middle of
//! the pixels around, against the same counted out here.

mod common;

use common::{B, Rng, at, engine, scrambled, smooth};
use mish_core::effect::Effect;
use mish_core::layer::LayerKind;
use mish_core::project::{AlphaMode, BitDepth, Footage, FootageMeta};
use mish_core::property::{PropGroup, Property};
use mish_core::{Command, FrameRate, Id, LayerRef, Time, Value};
use mish_render::{CancelToken, Engine, Image, Media, NoMedia, RenderSettings};
use std::collections::HashMap;
use std::sync::Arc;

const W: u32 = 480;
const H: u32 = 270;

/// The films of a project by their items: a picture for every frame.
#[derive(Default)]
struct Films(HashMap<Id, Vec<Arc<Image>>>);

impl Media for Films {
    fn frame(&self, id: Id, seconds: f64) -> Option<Arc<Image>> {
        let n = (seconds * 30.0 + 1e-3).floor().max(0.0) as usize;
        let own = self.0.get(&id)?;
        own.get(n.min(own.len() - 1)).cloned()
    }
}

/// A film whose frames are these, over all of the composition. Each name is another film for the
/// cache.
fn film(
    b: &mut B,
    all: &mut Films,
    c: Id,
    name: &str,
    [w, h]: [u32; 2],
    px: &[Vec<f32>],
) -> LayerRef {
    let item = b.p().peek_id();
    let mut footage = Footage::file(format!("/{name}.mov"));
    footage.alpha = AlphaMode::Premultiplied;
    footage.meta = Some(FootageMeta {
        width: w,
        height: h,
        frames: px.len() as u64,
        frame_rate: FrameRate::FPS_30,
        duration: Time(px.len() as i64 * common::S / 30),
        has_video: true,
        has_audio: false,
        still: px.len() == 1,
        sounds: Vec::new(),
        layers: Vec::new(),
    });
    b.ap(Command::AddFootage {
        id: item,
        name: name.into(),
        parent: None,
        footage,
    });
    let made = px.iter().map(|p| Arc::new(Image::new(w, h, p.clone())));
    all.0.insert(item, made.collect());
    b.layer(c, LayerKind::Footage { item }, [0.0; 2])
}

fn effect(b: &mut B, at: LayerRef, kind: &str, values: &[(&str, Value)]) {
    let id = b.p().peek_id();
    let mut props = PropGroup::default();
    for (name, v) in values {
        props.insert(&[(*name).to_owned()], Property::new(v.clone()));
    }
    b.ap(Command::AddEffect {
        at,
        index: 0,
        effect: Effect::new(id, kind),
        props,
    });
}

fn n(v: f64) -> Value {
    Value::Scalar(v)
}

fn see(e: &mut Engine, b: &B, c: Id, media: &dyn Media, frame: i64) -> Vec<f32> {
    let settings = RenderSettings {
        transparent: true,
        ..RenderSettings::default()
    };
    let t = FrameRate::FPS_30.frame_to_time(frame);
    let made = e
        .render(b.p(), c, t, &settings, media, &CancelToken::new())
        .expect("render");
    e.read_f32(&made).expect("read")
}

fn base(size: [u32; 2]) -> (B, Id) {
    let mut b = B::new();
    b.depth(BitDepth::ThirtyTwo, false, None);
    let c = b.comp(size[0], size[1], [0.0; 3]);
    (b, c)
}

/// For whoever wants to look at them: `MISH_GRAIN_TO` is a folder.
fn keep(name: &str, px: &[f32]) {
    if let Some(dir) = std::env::var_os("MISH_GRAIN_TO") {
        let bytes = px.iter().map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8);
        let img = image::RgbaImage::from_raw(W, H, bytes.collect()).expect("size");
        img.save(std::path::Path::new(&dir).join(format!("{name}.png")))
            .expect("write");
    }
}

/// Grain of a deviation of 1 in each colour: `soft` is that of the bell it is smoothed with, in
/// pixels. The same in all colours, or another in each.
fn grain(seed: u64, soft: f64, color: bool) -> Vec<[f32; 3]> {
    let mut rng = Rng(seed);
    let (w, h) = (W as usize, H as usize);
    let mut parts: Vec<Vec<f64>> = Vec::new();
    for _ in 0..if color { 3 } else { 1 } {
        let mut one: Vec<f64> = (0..w * h)
            .map(|_| (0..12).map(|_| rng.unit()).sum::<f64>() - 6.0)
            .collect();
        let reach = (3.0 * soft).ceil() as i64;
        let bell: Vec<f64> = (-reach..=reach)
            .map(|i| {
                if soft == 0.0 {
                    1.0
                } else {
                    (-0.5 * (i as f64 / soft).powi(2)).exp()
                }
            })
            .collect();
        let size = bell.iter().map(|v| v * v).sum::<f64>().sqrt();
        for (dx, dy) in [(1, 0), (0, 1)] {
            let from = one.clone();
            for y in 0..h as i64 {
                for x in 0..w as i64 {
                    let sum = bell.iter().enumerate().map(|(i, k)| {
                        let by = i as i64 - reach;
                        let x = (x + by * dx).rem_euclid(w as i64);
                        let y = (y + by * dy).rem_euclid(h as i64);
                        k * from[(y * w as i64 + x) as usize]
                    });
                    one[(y * w as i64 + x) as usize] = sum.sum::<f64>() / size;
                }
            }
        }
        parts.push(one);
    }
    (0..w * h)
        .map(|i| [0, 1, 2].map(|c| parts[c % parts.len()][i] as f32))
        .collect()
}

/// A picture without grain: calm on the left, spots of all sizes and a disc with a sharp edge on
/// the right. `n` moves it.
fn scene(n: f64) -> Vec<f32> {
    let one = |x: u32, y: u32| {
        let (x, y) = (f64::from(x) - n, f64::from(y));
        let mut v = [
            0.15 + 0.6 * y / f64::from(H),
            0.4,
            0.55 - 0.3 * y / f64::from(H),
        ];
        if x > 260.0 {
            let of = |size: f64, i: u32| smooth([x / size, y / size, 0.5], i);
            let s = 0.35 * of(30.0, 1) + 0.25 * of(9.0, 2);
            v = v.map(|v| v + s);
        }
        if (x - 330.0).hypot(y - 130.0) < 60.0 {
            v = [0.85, 0.75, 0.3];
        }
        v.map(|v| v.clamp(0.02, 0.98) as f32)
    };
    let mut out = Vec::new();
    for (x, y) in (0..H).flat_map(|y| (0..W).map(move |x| (x, y))) {
        out.extend(one(x, y));
        out.push(1.0);
    }
    out
}

/// `strength` by how bright it is there.
fn with(clean: &[f32], g: &[[f32; 3]], strength: impl Fn(f32) -> f32) -> Vec<f32> {
    let mut out = clean.to_vec();
    for (p, g) in out.chunks_exact_mut(4).zip(g) {
        let s = strength((p[0] + p[1] + p[2]) / 3.0);
        for (v, g) in p.iter_mut().zip(g) {
            *v += g * s;
        }
    }
    out
}

/// What one picture has more than another, in a part of it.
fn more(a: &[f32], b: &[f32], [x0, y0, x1, y1]: [u32; 4]) -> Vec<[f64; 3]> {
    let mut out = Vec::new();
    for (x, y) in (y0..y1).flat_map(|y| (x0..x1).map(move |x| (x, y))) {
        let (a, b) = (at(a, W, x, y), at(b, W, x, y));
        out.push([0, 1, 2].map(|i| f64::from(a[i]) - f64::from(b[i])));
    }
    out
}

/// The deviation in green, how much a pixel is like the one beside it and like the one after that,
/// and how much red is like green.
fn kind_of(d: &[[f64; 3]], wide: usize) -> [f64; 4] {
    let mean = [0, 1, 2].map(|c| d.iter().map(|v| v[c]).sum::<f64>() / d.len() as f64);
    let of = |i: usize, c: usize| d[i][c] - mean[c];
    let sum = |f: &dyn Fn(usize) -> f64| {
        let all = (0..d.len()).filter(|i| i % wide < wide - 2);
        let (s, n) = all.fold((0.0, 0), |(s, n), i| (s + f(i), n + 1));
        s / f64::from(n)
    };
    let own = sum(&|i| of(i, 1) * of(i, 1));
    let red = sum(&|i| of(i, 0) * of(i, 0));
    [
        own.sqrt(),
        sum(&|i| of(i, 1) * of(i + 1, 1)) / own,
        sum(&|i| of(i, 1) * of(i + 2, 1)) / own,
        sum(&|i| of(i, 1) * of(i, 0)) / (own * red).sqrt(),
    ]
}

/// How alike two pictures are, in decibels.
fn alike(a: &[f32], b: &[f32]) -> f64 {
    let d = a.iter().zip(b).map(|(a, b)| f64::from(a - b).powi(2));
    -10.0
        * (d.sum::<f64>() / a.len() as f64 * 4.0 / 3.0)
            .max(1e-12)
            .log10()
}

#[test]
fn noise_is_its_formula() {
    let Some(mut e) = engine() else {
        return;
    };
    let (mut b, c) = base([40, 30]);
    let l = b.solid(c, [0.5, 0.4, 0.6, 1.0], 40, 30, [0.0; 2]);
    let own = [("amount", n(20.0)), ("seed", n(7.0))];
    effect(&mut b, l, "noise", &own);
    let mut before = Vec::new();
    for frame in [0, 1, 5] {
        let px = see(&mut e, &b, c, &NoMedia, frame);
        for (x, y) in [(0, 0), (3, 2), (39, 29), (17, 11)] {
            let h = scrambled([i64::from(x), i64::from(y), frame], 7);
            let want = [0.5, 0.4, 0.6].iter().enumerate().map(|(i, v)| {
                let u = f64::from((h >> (10 * i)) & 1023);
                (v + 0.2 * ((u + 0.5) / 512.0 - 1.0)) as f32
            });
            let got = at(&px, 40, x, y);
            for (g, w) in got.iter().zip(want) {
                assert!((g - w).abs() < 1e-4, "{x} {y} of {frame}: {got:?}, not {w}");
            }
        }
        assert_ne!(px, before, "another in each frame");
        before = px;
    }
    // The same however often it is drawn, and by whom.
    let mut other = engine().expect("the same as before");
    assert_eq!(before, see(&mut other, &b, c, &NoMedia, 5));
}

#[test]
fn grain_is_as_strong_and_as_large_as_it_says() {
    let Some(mut e) = engine() else {
        return;
    };
    let all = [0, 0, W, H];
    for (size, amount, color) in [(1.0, 5.0, 100.0), (2.0, 5.0, 0.0), (4.0, 8.0, 50.0)] {
        let (mut b, c) = base([W, H]);
        let l = b.solid(c, [0.5, 0.5, 0.5, 1.0], W, H, [0.0; 2]);
        let plain = see(&mut e, &b, c, &NoMedia, 3);
        let own = [
            ("amount", n(amount)),
            ("size", n(size)),
            ("color", n(color)),
        ];
        effect(&mut b, l, "grain", &own);
        let px = see(&mut e, &b, c, &NoMedia, 3);
        let [strength, near, _, same] = kind_of(&more(&px, &plain, all), W as usize);
        eprintln!("size {size}: {strength:.4}, beside {near:.2}, red like green {same:.2}");
        assert!(
            (strength / (amount / 100.0) - 1.0).abs() < 0.05,
            "{strength}"
        );
        // What two bells of that width have in common.
        let want = (-1.0 / (size * size)).exp();
        assert!((near - want).abs() < 0.12, "{near}, not {want}");
        let alike = if color == 0.0 {
            0.99..1.01
        } else {
            -0.03..0.85
        };
        assert!(alike.contains(&same), "{same}");
        assert_eq!(px, see(&mut e, &b, c, &NoMedia, 3));
        assert_ne!(px, see(&mut e, &b, c, &NoMedia, 4));
    }
    // It stands still if it is told to.
    let (mut b, c) = base([W, H]);
    let l = b.solid(c, [0.5, 0.5, 0.5, 1.0], W, H, [0.0; 2]);
    effect(&mut b, l, "grain", &[("moves", Value::Enum(0))]);
    let first = see(&mut e, &b, c, &NoMedia, 0);
    assert_eq!(first, see(&mut e, &b, c, &NoMedia, 9));
}

/// The grain of a film with much going on in it goes onto a picture that has none.
#[test]
fn matched_grain_is_like_that_of_the_film() {
    let Some(mut e) = engine() else {
        return;
    };
    let clean = scene(0.0);
    for (name, soft, color, strength) in [
        ("fine", 0.0, true, 0.03),
        ("soft", 0.8, true, 0.03),
        ("coarse", 1.5, false, 0.05),
        ("faint", 0.8, false, 0.01),
    ] {
        let g = grain(11, soft, color);
        let shot = with(&clean, &g, |_| strength);
        let (mut b, c) = base([W, H]);
        let mut films = Films::default();
        let below = film(
            &mut b,
            &mut films,
            c,
            &format!("match-{name}"),
            [W, H],
            std::slice::from_ref(&shot),
        );
        let l = b.solid(c, [0.5, 0.45, 0.4, 1.0], W, H, [0.0; 2]);
        let plain = see(&mut e, &b, c, &films, 0);
        let own = [("like", Value::Layer(Some(below.layer)))];
        effect(&mut b, l, "match_grain", &own);
        let px = see(&mut e, &b, c, &films, 0);
        let all = [0, 0, W, H];
        let got = kind_of(&more(&px, &plain, all), W as usize);
        let want = kind_of(&more(&shot, &clean, all), W as usize);
        eprintln!("{name}: {got:.3?}, the film has {want:.3?}");
        assert!((got[0] / want[0] - 1.0).abs() < 0.15, "{name}");
        for i in 1..4 {
            assert!((got[i] - want[i]).abs() < 0.12, "{name}: {i}");
        }
        keep(&format!("match-{name}"), &px);
    }
}

/// Grain that is strong in the dark and weak in the light is so on another layer too.
#[test]
fn matched_grain_goes_by_the_brightness() {
    let Some(mut e) = engine() else {
        return;
    };
    let mut clean = Vec::new();
    for (x, _) in (0..H).flat_map(|y| (0..W).map(move |x| (x, y))) {
        let v = 0.1 + 0.8 * x as f32 / W as f32;
        clean.extend([v, v, v, 1.0]);
    }
    let strength = |v: f32| 0.06 - 0.05 * v;
    let shot = with(&clean, &grain(5, 0.6, true), strength);
    let (mut b, c) = base([W, H]);
    let mut films = Films::default();
    let below = film(
        &mut b,
        &mut films,
        c,
        "by-tone",
        [W, H],
        std::slice::from_ref(&shot),
    );
    let l = film(
        &mut b,
        &mut films,
        c,
        "by-tone-clean",
        [W, H],
        std::slice::from_ref(&clean),
    );
    let own = [("like", Value::Layer(Some(below.layer)))];
    effect(&mut b, l, "match_grain", &own);
    let px = see(&mut e, &b, c, &films, 0);
    for (x, v) in [(20, 0.15), (230, 0.5), (440, 0.85)] {
        let part = [x, 0, x + 30, H];
        let got = kind_of(&more(&px, &clean, part), 30)[0];
        let want = f64::from(strength(v));
        eprintln!("at {v}: {got:.4}, the film has {want:.4}");
        assert!((got / want - 1.0).abs() < 0.2, "{got}, not {want}");
    }
}

#[test]
fn grain_goes_and_the_picture_stays() {
    let Some(mut e) = engine() else {
        return;
    };
    for (name, soft, color, strength, gain) in [
        ("fine", 0.0, true, 0.04, 7.0),
        ("soft", 0.8, false, 0.03, 4.0),
    ] {
        // It moves by half a pixel a frame, so that the frames help where it is calm.
        let shots: Vec<_> = (0..3)
            .map(|i| {
                let g = grain(20 + i, soft, color);
                with(&scene(0.5 * i as f64), &g, |_| strength)
            })
            .collect();
        let clean = scene(0.5);
        let mut last = alike(&shots[1], &clean);
        eprintln!("{name}: {last:.1} dB as it is");
        for frames in [0, 1] {
            let (mut b, c) = base([W, H]);
            let mut films = Films::default();
            let l = film(
                &mut b,
                &mut films,
                c,
                &format!("clean-{name}"),
                [W, H],
                &shots,
            );
            effect(
                &mut b,
                l,
                "remove_grain",
                &[("frames", Value::Enum(frames))],
            );
            let px = see(&mut e, &b, c, &films, 1);
            let now = alike(&px, &clean);
            eprintln!("  {now:.1} dB, frames beside it: {frames}");
            assert!(now > last + if frames == 0 { gain } else { 0.5 }, "{name}");
            last = now;
            keep(&format!("clean-{name}-{frames}"), &px);
        }
        keep(&format!("shot-{name}"), &shots[1]);
    }
}

/// What is there in one frame alone, as bright as what is around it but of another colour, does not
/// get the colour of the frames beside it.
#[test]
fn another_colour_is_not_mixed_with_the_frames_beside() {
    let Some(mut e) = engine() else {
        return;
    };
    let (around, card) = ([0.5, 0.4, 0.3], [0.3, 0.4, 0.5]);
    let shots: Vec<_> = (0..3)
        .map(|i| {
            let mut clean = Vec::new();
            for (x, y) in (0..H).flat_map(|y| (0..W).map(move |x| (x, y))) {
                let on = i == 1 && (100..200).contains(&x) && (100..160).contains(&y);
                clean.extend(if on { card } else { around });
                clean.push(1.0);
            }
            with(&clean, &grain(30 + i, 0.0, true), |_| 0.03)
        })
        .collect();
    let (mut b, c) = base([W, H]);
    let mut films = Films::default();
    let l = film(&mut b, &mut films, c, "card", [W, H], &shots);
    effect(&mut b, l, "remove_grain", &[]);
    let px = see(&mut e, &b, c, &films, 1);
    for (x, y, want) in [(150, 130, card), (104, 104, card), (60, 60, around)] {
        let got = at(&px, W, x, y);
        for i in 0..3 {
            assert!((got[i] - want[i]).abs() < 0.03, "{x} {y}: {got:?}");
        }
    }
}

/// Where there is no grain nothing goes that is seen.
#[test]
fn a_picture_without_grain_is_left_alone() {
    let Some(mut e) = engine() else {
        return;
    };
    let clean = scene(0.0);
    let (mut b, c) = base([W, H]);
    let mut films = Films::default();
    let l = film(
        &mut b,
        &mut films,
        c,
        "no-grain",
        [W, H],
        std::slice::from_ref(&clean),
    );
    effect(&mut b, l, "remove_grain", &[]);
    let now = alike(&see(&mut e, &b, c, &films, 0), &clean);
    eprintln!("{now:.1} dB");
    assert!(now > 50.0, "{now}");
}

/// Some spots, half of them not opaque, some brighter than white.
fn random(w: u32, h: u32, opaque: bool) -> Vec<f32> {
    let mut rng = Rng(3);
    let mut out = Vec::new();
    for _ in 0..w * h {
        let a = if opaque || rng.unit() < 0.5 {
            1.0
        } else {
            (rng.unit() * 4.0).floor() / 4.0
        };
        out.extend((0..3).map(|_| (rng.unit() * 1.5 * a) as f32));
        out.push(a as f32);
    }
    out
}

#[test]
fn the_median_is_the_one_in_the_middle() {
    let Some(mut e) = engine() else {
        return;
    };
    let [w, h] = [40, 32];
    for (radius, opaque) in [
        (1.0, true),
        (2.0, true),
        (3.5, true),
        (5.0, true),
        (2.0, false),
    ] {
        let from = random(w, h, opaque);
        let (mut b, c) = base([w, h]);
        let mut films = Films::default();
        let name = format!("median-{opaque}");
        let l = film(
            &mut b,
            &mut films,
            c,
            &name,
            [w, h],
            std::slice::from_ref(&from),
        );
        effect(&mut b, l, "median", &[("radius", n(radius))]);
        let px = see(&mut e, &b, c, &films, 0);
        let mut far = 0.0f64;
        for (x, y) in (0..h).flat_map(|y| (0..w).map(move |x| (x, y))) {
            let own = at(&from, w, x, y);
            let got = at(&px, w, x, y);
            assert!((got[3] - own[3]).abs() < 1e-6);
            if own[3] == 0.0 {
                continue;
            }
            for i in 0..3 {
                let mut all = Vec::new();
                for (dx, dy) in (-5..=5).flat_map(|dy| (-5..=5).map(move |dx| (dx, dy))) {
                    let (x, y) = (i64::from(x) + dx, i64::from(y) + dy);
                    let share = radius + 0.5 - ((dx * dx + dy * dy) as f64).sqrt();
                    if x < 0 || y < 0 || x >= w.into() || y >= h.into() || share <= 0.0 {
                        continue;
                    }
                    let c = at(&from, w, x as u32, y as u32);
                    if c[3] > 0.0 {
                        let v = f64::from(c[i] / c[3]);
                        all.push((v, share.min(1.0) * f64::from(c[3])));
                    }
                }
                all.sort_by(|a, b| a.0.total_cmp(&b.0));
                let half = all.iter().map(|v| v.1).sum::<f64>() * 0.4999;
                let mut sum = 0.0;
                let want = all.iter().find(|v| {
                    sum += v.1;
                    sum > half
                });
                let want = want.expect("some").0;
                far = far.max((f64::from(got[i] / got[3]) - want).abs());
            }
        }
        eprintln!("radius {radius}: off by {far:.4} at most");
        // The part that is left at the end is a 512th of what there is, here 1.5.
        assert!(far < 1.5 / 512.0 + 1e-4, "{radius}: {far}");
    }
}

/// An edge stays where it is and as sharp, near and far, and what is small goes.
#[test]
fn a_wide_median_keeps_edges() {
    let Some(mut e) = engine() else {
        return;
    };
    let mut from = Vec::new();
    for (x, y) in (0..H).flat_map(|y| (0..W).map(move |x| (x, y))) {
        let hole = (x % 60) < 6 && (y % 60) < 6;
        let v = if (x < 240) != hole { 0.2 } else { 0.8 };
        from.extend([v, v, v, 1.0]);
    }
    for radius in [4.0, 12.0, 40.0, 100.0] {
        let (mut b, c) = base([W, H]);
        let mut films = Films::default();
        let l = film(
            &mut b,
            &mut films,
            c,
            "edge",
            [W, H],
            std::slice::from_ref(&from),
        );
        effect(&mut b, l, "median", &[("radius", n(radius))]);
        let px = see(&mut e, &b, c, &films, 0);
        let edge = (radius / 5.0 + 1.0) as u32;
        for x in [130, 239 - edge, 240 + edge, 350] {
            let got = at(&px, W, x, 135)[0];
            let want = if x < 240 { 0.2 } else { 0.8 };
            assert!((got - want).abs() < 0.03, "{radius}: {got} at {x}");
        }
        keep(&format!("median-{radius}"), &px);
    }
}

#[test]
fn dust_goes_and_all_else_is_as_it_was() {
    let Some(mut e) = engine() else {
        return;
    };
    let clean = scene(0.0);
    let mut from = clean.clone();
    let mut rng = Rng(9);
    let mut dust = Vec::new();
    for _ in 0..40 {
        let (x, y) = (10 + rng.next() as u32 % 200, 10 + rng.next() as u32 % 250);
        dust.push((x, y));
        for i in [0, 1, W, W + 1] {
            let k = ((y * W + x + i) * 4) as usize;
            from[k..k + 3].copy_from_slice(&[1.0; 3]);
        }
    }
    let (mut b, c) = base([W, H]);
    let mut films = Films::default();
    let l = film(
        &mut b,
        &mut films,
        c,
        "dust",
        [W, H],
        std::slice::from_ref(&from),
    );
    let own = [("radius", n(4.0)), ("threshold", n(15.0))];
    effect(&mut b, l, "dust_and_scratches", &own);
    let px = see(&mut e, &b, c, &films, 0);
    for (x, y) in dust {
        let (got, want) = (at(&px, W, x, y), at(&clean, W, x, y));
        assert!(
            common::close(got, want, 0.02),
            "{x} {y}: {got:?}, not {want:?}"
        );
    }
    let same = px.chunks(4).zip(from.chunks(4));
    let same = same.filter(|(a, b)| a.iter().zip(*b).all(|(a, b)| (a - b).abs() < 1e-4));
    let part = same.count() as f64 / f64::from(W * H);
    eprintln!("{:.2} % as it was", 100.0 * part);
    assert!(part > 0.985, "{part}");
}

/// Each on a film in 4K. Run alone and in release, see docs/BENCH.md.
#[test]
#[ignore = "a measurement"]
fn time_in_4k() {
    let Some(mut e) = engine() else {
        return;
    };
    let [w, h] = [3840, 2160];
    let shots: Vec<Vec<f32>> = (0..12)
        .map(|i| {
            let mut rng = Rng(i);
            let one = |_| [0.4 + 0.1 * rng.unit() as f32, 0.45, 0.5, 1.0];
            (0..w * h).flat_map(one).collect()
        })
        .collect();
    for (name, kind, own) in [
        ("as it is", None, vec![]),
        ("noise", Some("noise"), vec![]),
        ("grain", Some("grain"), vec![]),
        ("matched", Some("match_grain"), vec![]),
        (
            "removed",
            Some("remove_grain"),
            vec![("frames", Value::Enum(0))],
        ),
        ("removed, three frames", Some("remove_grain"), vec![]),
        ("median 2", Some("median"), vec![]),
        ("median 40", Some("median"), vec![("radius", n(40.0))]),
        ("dust", Some("dust_and_scratches"), vec![]),
    ] {
        let (mut b, c) = base([w, h]);
        let mut films = Films::default();
        let l = film(&mut b, &mut films, c, "wide", [w, h], &shots);
        if let Some(kind) = kind {
            let mut own = own;
            if kind == "match_grain" {
                own.push(("like", Value::Layer(Some(l.layer))));
            }
            effect(&mut b, l, kind, &own);
        }
        let mut took = Vec::new();
        for frame in 0..12 {
            let start = std::time::Instant::now();
            let t = FrameRate::FPS_30.frame_to_time(frame);
            let s = RenderSettings::default();
            e.render(b.p(), c, t, &s, &films, &CancelToken::new())
                .expect("render");
            let done = wgpu::PollType::wait_indefinitely();
            e.gpu().device.poll(done).expect("the GPU answers");
            took.push(start.elapsed().as_secs_f64() * 1e3);
        }
        took.sort_by(f64::total_cmp);
        println!("{name}: median {:.1} ms, worst {:.1} ms", took[6], took[11]);
    }
}
