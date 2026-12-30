// SPDX-License-Identifier: GPL-3.0-only
//! Blurs and sharpening against what they are by definition, worked out here point by point.

mod common;

use common::{B, at, close, render_with};
use mish_color::{linear_to_srgb, srgb_to_linear};
use mish_core::effect::Effect;
use mish_core::layer::{LayerKind, Switch, props};
use mish_core::project::BitDepth;
use mish_core::property::{PropGroup, Property};
use mish_core::{Command, Id, LayerRef, Value};
use mish_render::{Engine, RenderSettings};

type Own<'a> = &'a [(&'a str, Value)];

fn add(b: &mut B, at: LayerRef, kind: &str, values: Own<'_>) {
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

const COLOR: [f64; 3] = [0.9, 0.5, 0.2];

/// A solid of 100 by 60 at 150, 120 in a frame of 400 by 300, with the effect.
fn scene(kind: &str, values: Own<'_>) -> (B, Id, LayerRef) {
    let mut b = B::new();
    b.depth(BitDepth::ThirtyTwo, false, None);
    let c = b.comp(400, 300, [0.0; 3]);
    let color = [COLOR[0], COLOR[1], COLOR[2], 1.0];
    let l = b.solid(c, color, 100, 60, [150.0, 120.0]);
    add(&mut b, l, kind, values);
    (b, c, l)
}

fn see(e: &mut Engine, b: &B, c: Id) -> (u32, Vec<f32>) {
    let s = RenderSettings {
        transparent: true,
        ..RenderSettings::default()
    };
    render_with(e, b.p(), c, 0, &s)
}

/// The solid at a place on it, read as a picture is: straight between the middles of its
/// pixels. `size` is that of the picture.
fn read(p: [f64; 2], size: [f64; 2]) -> f64 {
    let ramp = |x: f64| (x + 0.5).clamp(0.0, 1.0);
    let row = |i: usize| ramp(p[i]) - ramp(p[i] - size[i]);
    row(0) * row(1)
}

fn inside(p: [f64; 2]) -> f64 {
    read(p, [100.0, 60.0])
}

/// The mean of what `of` gives for all numbers from -0.5 to 0.5.
fn average(of: impl Fn(f64) -> f64) -> f64 {
    let steps = 8000;
    let at = |i: i32| (f64::from(i) + 0.5) / f64::from(steps) - 0.5;
    (0..steps).map(|i| of(at(i))).sum::<f64>() / f64::from(steps)
}

/// The mean of the solid in all the places of `to`.
fn mean(to: impl Fn(f64) -> [f64; 2]) -> f64 {
    average(|t| inside(to(t)))
}

/// All pixels in steps of 7 against `want`, which gets a place on the solid. Beside an edge a
/// pixel is a mean itself, so the mean of all differences counts, and the largest.
fn compare(e: &mut Engine, b: &B, c: Id, what: &str, want: impl Fn([f64; 2]) -> f64) {
    let (w, px) = see(e, b, c);
    let (mut sum, mut worst, mut count) = (0.0, (0.0, 0, 0), 0.0);
    for y in (0..300).step_by(7) {
        for x in (0..400).step_by(7) {
            let p = [f64::from(x) + 0.5 - 150.0, f64::from(y) + 0.5 - 120.0];
            let (got, a) = (at(&px, w, x, y), want(p));
            let off = (f64::from(got[3]) - a).abs();
            for i in 0..3 {
                let own = f64::from(got[i]) - COLOR[i] * f64::from(got[3]);
                assert!(own.abs() < 2e-3, "{what}: the colour at {x} {y}: {got:?}");
            }
            sum += off;
            count += 1.0;
            if off > worst.0 {
                worst = (off, x, y);
            }
        }
    }
    let mean = sum / count;
    println!("{what}: mean {mean:.5}, worst {worst:?}");
    assert!(mean < 2e-3 && worst.0 < 0.03, "{what}: {mean}, {worst:?}");
}

#[test]
fn a_directional_blur_is_the_mean_along_a_line() {
    let Some(mut e) = common::engine() else {
        return;
    };
    for (turn, long) in [(90.0, 20.0), (0.0, 31.0), (30.0, 60.0), (120.0, 150.0)] {
        let own = [("direction", n(turn)), ("length", n(long))];
        let (b, c, _) = scene("directional_blur", &own);
        let (s, k) = f64::to_radians(turn).sin_cos();
        compare(&mut e, &b, c, &format!("{turn} {long}"), |p| {
            mean(|t| [p[0] + 2.0 * long * t * s, p[1] - 2.0 * long * t * k])
        });
    }
}

#[test]
fn a_spin_is_the_mean_of_all_turns() {
    let Some(mut e) = common::engine() else {
        return;
    };
    for (center, angle) in [
        ([50.0, 30.0], 40.0),
        ([10.0, -20.0], 90.0),
        ([50.0, 30.0], 359.0),
    ] {
        let own = [("center", Value::Vec2(center)), ("angle", n(angle))];
        let (b, c, _) = scene("spin_blur", &own);
        compare(&mut e, &b, c, &format!("{center:?} {angle}"), |p| {
            let q = [p[0] - center[0], p[1] - center[1]];
            mean(|t| {
                let (s, k) = (t * angle.to_radians()).sin_cos();
                let to = [q[0] * k - q[1] * s, q[0] * s + q[1] * k];
                [center[0] + to[0], center[1] + to[1]]
            })
        });
    }
}

/// An adjustment layer works in pixels of the frame. If it is stretched, the turns are still
/// round for the layer.
#[test]
fn a_spin_is_round_on_a_stretched_layer() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let mut b = B::new();
    b.depth(BitDepth::ThirtyTwo, false, None);
    let c = b.comp(400, 300, [0.0; 3]);
    let color = [COLOR[0], COLOR[1], COLOR[2], 1.0];
    b.solid(c, color, 100, 60, [150.0, 120.0]);
    let over = b.solid(c, [1.0; 4], 200, 300, [0.0, 0.0]);
    b.set(over, props::SCALE, Value::Vec3([200.0, 100.0, 100.0]));
    b.ap(Command::SetSwitch {
        at: over,
        switch: Switch::Adjustment,
        on: true,
    });
    add(&mut b, over, "spin_blur", &[("angle", n(120.0))]);
    compare(&mut e, &b, c, "stretched", |p| {
        // From the middle of the frame, in pixels of the layer.
        let q = [(p[0] - 50.0) / 2.0, p[1] - 30.0];
        mean(|t| {
            let (s, k) = (t * f64::to_radians(120.0)).sin_cos();
            let to = [q[0] * k - q[1] * s, q[0] * s + q[1] * k];
            [50.0 + to[0] * 2.0, 30.0 + to[1]]
        })
    });
}

#[test]
fn a_zoom_is_the_mean_of_all_sizes() {
    let Some(mut e) = common::engine() else {
        return;
    };
    for (center, amount) in [
        ([50.0, 30.0], 30.0),
        ([0.0, 60.0], 80.0),
        ([140.0, 10.0], 60.0),
    ] {
        let own = [("center", Value::Vec2(center)), ("amount", n(amount))];
        let (b, c, _) = scene("zoom_blur", &own);
        compare(&mut e, &b, c, &format!("{center:?} {amount}"), |p| {
            mean(|t| {
                let k = (t * amount / 100.0).exp();
                [0, 1].map(|i| center[i] + (p[i] - center[i]) * k)
            })
        });
    }
}

/// How far the opening goes in this direction, from its corners and not as the effect does it.
fn is_open(q: [f64; 2], sides: u32, turn: f64) -> bool {
    if sides < 3 {
        return q[0].hypot(q[1]) <= 1.0;
    }
    let corner = |i: u32| {
        let a = turn + f64::from(i) * std::f64::consts::TAU / f64::from(sides);
        [a.sin(), -a.cos()]
    };
    (0..sides).all(|i| {
        let (a, b) = (corner(i), corner(i + 1));
        (b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0]) >= 0.0
    })
}

#[test]
fn a_lens_makes_its_opening_of_every_point() {
    let Some(mut e) = common::engine() else {
        return;
    };
    for (shape, radius, turn) in [
        (0, 9.0, 0.0),
        (0, 30.0, 0.0),
        (4, 40.0, 20.0),
        (1, 70.0, 180.0),
    ] {
        let own = [
            ("shape", Value::Enum(shape)),
            ("radius", n(radius)),
            ("rotation", n(turn)),
        ];
        let (b, c, _) = scene("lens_blur", &own);
        let sides = if shape == 0 { 0 } else { shape + 2 };
        let grid = 160;
        let at = |i: i32| (f64::from(i) + 0.5) / f64::from(grid) * 2.0 - 1.0;
        let all: Vec<[f64; 2]> = (0..grid)
            .flat_map(|y| (0..grid).map(move |x| [x, y].map(at)))
            .filter(|q| is_open(*q, sides, turn.to_radians()))
            .collect();
        compare(&mut e, &b, c, &format!("{shape} {radius}"), |p| {
            // What a point sees lies the other way round than what it is seen by; the frame
            // of the effect looks at the opening itself.
            let seen = all
                .iter()
                .map(|q| [p[0] + q[0] * radius, p[1] + q[1] * radius]);
            seen.map(inside).sum::<f64>() / all.len() as f64
        });
    }
}

/// White and black halves: between them there is half of the light, not of the number.
#[test]
fn a_lens_counts_light() {
    let Some(mut e) = common::engine() else {
        return;
    };
    for linear in [false, true] {
        for gain in [0.0, 300.0] {
            let mut b = B::new();
            b.depth(BitDepth::ThirtyTwo, linear, None);
            let inner = b.comp(200, 100, [0.0; 3]);
            b.solid(inner, [1.0; 4], 100, 100, [0.0, 0.0]);
            b.solid(inner, [0.0, 0.0, 0.0, 1.0], 100, 100, [100.0, 0.0]);
            let c = b.comp(200, 100, [0.0; 3]);
            let l = b.layer(c, LayerKind::Comp { item: inner }, [0.0, 0.0]);
            add(
                &mut b,
                l,
                "lens_blur",
                &[("radius", n(8.0)), ("highlights", n(gain))],
            );
            let (w, px) = see(&mut e, &b, c);
            // The pixels beside the border are half a pixel away from it.
            let got = (at(&px, w, 99, 50)[0] + at(&px, w, 100, 50)[0]) / 2.0;
            let light = 0.5 * (1.0 + gain / 100.0);
            let want = if linear { light } else { linear_to_srgb(light) };
            assert!(
                (f64::from(got) - want).abs() < 0.02,
                "{linear} {gain}: {got}, not {want}"
            );
        }
    }
    assert!((srgb_to_linear(linear_to_srgb(0.5)) - 0.5).abs() < 1e-6);
}

/// How much of an edge at 0 is left at `x`, right of it, by a blur of this radius.
fn edge(x: f64, radius: f64) -> f64 {
    let bell = |v: f64| ((-0.5 * (3.0 * v / radius).powi(2)).exp() - 0.011_109).max(0.0);
    let steps = 4000;
    let at = |i: i32| (f64::from(i) + 0.5) / f64::from(steps) * 2.0 * radius - radius;
    let all: f64 = (0..steps).map(|i| bell(at(i))).sum();
    let there: f64 = (0..steps).map(at).filter(|v| *v > x).map(bell).sum();
    there / all
}

fn bar(x: f64, wide: f64, radius: f64) -> f64 {
    edge(-x, radius) - edge(wide - x, radius)
}

#[test]
fn a_gaussian_blur_goes_the_ways_it_is_told() {
    let Some(mut e) = common::engine() else {
        return;
    };
    for radius in [6.0, 40.0, 130.0] {
        for ways in 0..3 {
            let own = [("radius", n(radius)), ("directions", Value::Enum(ways))];
            let (b, c, _) = scene("gaussian_blur", &own);
            compare(&mut e, &b, c, &format!("{radius} {ways}"), |p| {
                let row = |x: f64, wide: f64, on: bool| {
                    if on {
                        bar(x, wide, radius)
                    } else {
                        f64::from(u8::from((0.0..wide).contains(&x)))
                    }
                };
                row(p[0], 100.0, ways != 2) * row(p[1], 60.0, ways != 1)
            });
        }
    }
}

/// Along one axis alone the picture is not made smaller, however wide the blur is.
#[test]
fn a_very_wide_blur_along_one_axis_has_no_stripes() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let mut b = B::new();
    b.depth(BitDepth::ThirtyTwo, false, None);
    let c = b.comp(1200, 40, [0.0; 3]);
    // Narrower than the steps of the blur.
    let l = b.solid(c, [1.0; 4], 8, 40, [600.0, 0.0]);
    let own = [("radius", n(1500.0)), ("directions", Value::Enum(1))];
    add(&mut b, l, "gaussian_blur", &own);
    let (w, px) = see(&mut e, &b, c);
    for x in (10..1190).step_by(13) {
        let bell = |v: f64| (-0.5 * v * v).exp() - 0.011_109;
        let all: f64 = (0..6000).map(|i| bell(f64::from(i) / 1000.0 - 3.0)).sum();
        let want = bell((f64::from(x) + 0.5 - 604.0) / 500.0) * 8.0 / (all * 0.5);
        let got = f64::from(at(&px, w, x, 20)[3]);
        assert!((got / want - 1.0).abs() < 0.05, "{x}: {got}, not {want}");
    }
}

#[test]
fn a_blur_can_leave_the_outline() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let mut b = B::new();
    b.depth(BitDepth::ThirtyTwo, false, None);
    let inner = b.comp(200, 100, [0.0; 3]);
    b.solid(inner, [1.0, 0.0, 0.0, 1.0], 100, 60, [20.0, 20.0]);
    b.solid(inner, [0.0, 0.0, 1.0, 1.0], 60, 60, [120.0, 20.0]);
    let c = b.comp(200, 100, [0.0; 3]);
    let l = b.layer(c, LayerKind::Comp { item: inner }, [0.0, 0.0]);
    let own = [("radius", n(30.0)), ("keep_shape", Value::Enum(1))];
    add(&mut b, l, "gaussian_blur", &own);
    let (w, px) = see(&mut e, &b, c);
    assert_eq!(at(&px, w, 15, 50), [0.0; 4], "nothing beside it");
    assert_eq!(at(&px, w, 100, 15), [0.0; 4], "nothing above it");
    assert!(
        close(at(&px, w, 21, 21), [1.0, 0.0, 0.0, 1.0], 2e-3),
        "as full as before"
    );
    let x = 110;
    let red = edge(f64::from(x) + 0.5 - 120.0, 30.0) as f32;
    let got = at(&px, w, x, 50);
    assert!(
        close(got, [red, 0.0, 1.0 - red, 1.0], 6e-3),
        "{got:?}, not {red}"
    );
}

#[test]
fn sharpening_adds_the_difference_to_a_blur() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let scene = |low: f64, high: f64, own: Own<'_>| {
        let mut b = B::new();
        b.depth(BitDepth::ThirtyTwo, false, None);
        let inner = b.comp(200, 100, [0.0; 3]);
        b.solid(inner, [high, high, high, 1.0], 100, 100, [0.0, 0.0]);
        b.solid(inner, [low, low, low, 1.0], 100, 100, [100.0, 0.0]);
        let c = b.comp(200, 100, [0.0; 3]);
        let l = b.layer(c, LayerKind::Comp { item: inner }, [0.0, 0.0]);
        add(&mut b, l, "sharpen", own);
        (b, c)
    };
    let own = [("amount", n(150.0)), ("radius", n(12.0))];
    let (b, c) = scene(0.3, 0.6, &own);
    let (w, px) = see(&mut e, &b, c);
    for x in [80, 91, 96, 99, 100, 104, 109, 120] {
        let far = f64::from(x) + 0.5 - 100.0;
        let v = if far < 0.0 { 0.6 } else { 0.3 };
        let soft = 0.3 + 0.3 * edge(far, 12.0);
        let want = (v + 1.5 * (v - soft)) as f32;
        let got = at(&px, w, x, 50);
        assert!(
            close(got, [want, want, want, 1.0], 5e-3),
            "{x}: {got:?}, not {want}"
        );
    }
    // Below the threshold nothing happens, and black gets no blacker.
    let noise = [own[0].clone(), own[1].clone(), ("threshold", n(20.0))];
    let (b, c) = scene(0.45, 0.55, &noise);
    let (w, px) = see(&mut e, &b, c);
    assert!(close(at(&px, w, 99, 50), [0.55, 0.55, 0.55, 1.0], 1e-3));
    let (b, c) = scene(0.0, 1.0, &own);
    let (w, px) = see(&mut e, &b, c);
    assert!(close(at(&px, w, 101, 50), [0.0, 0.0, 0.0, 1.0], 1e-3));
}

/// What is left at `x` of a bar from 0 to `wide` after so many even blurs of `radius` pixels to
/// either side, by adding up.
fn evened(wide: f64, radius: f64, times: usize) -> impl Fn(f64) -> f64 {
    const FINE: f64 = 20.0;
    let more = radius * times as f64 + 5.0;
    let count = ((wide + 2.0 * more) * FINE) as usize;
    let mut row: Vec<f64> = (0..count)
        .map(|i| (i as f64 + 0.5) / FINE - more)
        .map(|x| f64::from(u8::from((0.0..wide).contains(&x))))
        .collect();
    let side = (radius * FINE).round() as usize;
    for _ in 0..times {
        let mut sums = vec![0.0];
        for v in &row {
            sums.push(sums[sums.len() - 1] + v);
        }
        row = (0..count)
            .map(|i| sums[(i + side + 1).min(count)] - sums[i.saturating_sub(side)])
            .map(|v| v / (2 * side + 1) as f64)
            .collect();
    }
    move |x| {
        let i = ((x + more) * FINE).floor();
        row.get(i.max(0.0) as usize).copied().unwrap_or(0.0)
    }
}

#[test]
fn a_box_is_the_mean_of_a_rectangle_so_many_times() {
    let Some(mut e) = common::engine() else {
        return;
    };
    for (radius, times, ways) in [
        (6.0, 1, 0),
        (6.5, 2, 0),
        (40.0, 1, 0),
        (40.0, 1, 1),
        (25.0, 3, 0),
        (90.0, 2, 2),
        (150.0, 1, 0),
    ] {
        let own = [
            ("radius", n(radius)),
            ("iterations", n(times as f64)),
            ("directions", Value::Enum(ways)),
        ];
        let (b, c, _) = scene("box_blur", &own);
        let of = |wide: f64, on: bool| {
            if on {
                evened(wide, radius, times)
            } else {
                evened(wide, 0.0, 0)
            }
        };
        let (across, down) = (of(100.0, ways != 2), of(60.0, ways != 1));
        compare(&mut e, &b, c, &format!("{radius} {times} {ways}"), |p| {
            across(p[0]) * down(p[1])
        });
    }
}

/// Two halves in a composition of 200 by 100, and what an effect makes of them.
fn halves(e: &mut Engine, left: [f64; 3], right: [f64; 3], kind: &str, own: Own<'_>) -> Vec<f32> {
    let mut b = B::new();
    b.depth(BitDepth::ThirtyTwo, false, None);
    let inner = b.comp(200, 100, [0.0; 3]);
    for (c, x) in [(left, 0.0), (right, 100.0)] {
        b.solid(inner, [c[0], c[1], c[2], 1.0], 100, 100, [x, 0.0]);
    }
    let c = b.comp(200, 100, [0.0; 3]);
    let l = b.layer(c, LayerKind::Comp { item: inner }, [0.0, 0.0]);
    add(&mut b, l, kind, own);
    see(e, &b, c).1
}

#[test]
fn every_channel_goes_its_own_way() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let radii = [0.0, 12.0, 40.0];
    let own = [("red", n(0.0)), ("green", n(12.0)), ("blue", n(40.0))];
    let px = halves(&mut e, [0.0; 3], [1.0; 3], "channel_blur", &own);
    for x in [50, 80, 95, 99, 100, 104, 111, 130] {
        let far = f64::from(x) + 0.5 - 100.0;
        let want = radii.map(|r| {
            if r > 0.0 {
                1.0 - edge(far, r)
            } else {
                f64::from(u8::from(far > 0.0))
            }
        });
        let got = at(&px, 200, x, 50);
        let want = [want[0] as f32, want[1] as f32, want[2] as f32, 1.0];
        assert!(close(got, want, 6e-3), "{x}: {got:?}, not {want:?}");
    }
    // The outline alone: the colour goes with it, and it is the usual blur.
    let (b, c, _) = scene("channel_blur", &[("alpha", n(30.0))]);
    compare(&mut e, &b, c, "alpha", |p| {
        bar(p[0], 100.0, 30.0) * bar(p[1], 60.0, 30.0)
    });
    // And a colour alone does not leave it.
    let (b, c, _) = scene("channel_blur", &[("green", n(30.0))]);
    compare(&mut e, &b, c, "green", inside);
}

/// Where nothing differs by as much as the threshold it is the usual blur, and an edge that does
/// stays as it is.
#[test]
fn a_surface_is_smooth_up_to_its_edges() {
    let Some(mut e) = common::engine() else {
        return;
    };
    for radius in [2.0, 9.0, 30.0] {
        let own = [("radius", n(radius)), ("threshold", n(100.0))];
        let px = halves(&mut e, [0.50; 3], [0.52; 3], "surface_blur", &own);
        for x in [70, 85, 94, 97, 99, 100, 102, 106, 120] {
            let far = f64::from(x) + 0.5 - 100.0;
            let want = 1.0 - edge(far, radius);
            let got = (f64::from(at(&px, 200, x, 50)[0]) - 0.50) / 0.02;
            assert!(
                (got - want).abs() < 0.035,
                "{radius} at {x}: {got}, not {want}"
            );
        }
        let own = [("radius", n(radius)), ("threshold", n(10.0))];
        let px = halves(&mut e, [0.2; 3], [0.35, 0.2, 0.2], "surface_blur", &own);
        for x in [0, 60, 98, 99] {
            assert!(close(at(&px, 200, x, 50), [0.2, 0.2, 0.2, 1.0], 1e-6));
            let got = at(&px, 200, 199 - x, 50);
            assert!(close(got, [0.35, 0.2, 0.2, 1.0], 1e-6), "{x}: {got:?}");
        }
    }
    // Only the line between the halves is shown, or it with them.
    for (view, ground) in [(1, 0.0), (2, 0.2)] {
        let own = [("threshold", n(10.0)), ("view", Value::Enum(view))];
        let px = halves(&mut e, [0.2; 3], [0.6; 3], "surface_blur", &own);
        for x in [0, 50, 98, 99] {
            let want = if x == 99 { 1.0 } else { ground };
            let got = at(&px, 200, x, 50);
            assert!(
                close(got, [want, want, want, 1.0], 1e-6),
                "{view} {x}: {got:?}"
            );
        }
    }
}

/// Of grain a tenth of the threshold high little is left.
#[test]
fn a_surface_loses_its_grain() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let rough = |e: &mut Engine, blur: bool| {
        let mut b = B::new();
        b.depth(BitDepth::ThirtyTwo, false, None);
        let c = b.comp(200, 100, [0.0; 3]);
        let l = b.solid(c, [0.5, 0.5, 0.5, 1.0], 200, 100, [0.0, 0.0]);
        if blur {
            let own = [("radius", n(12.0)), ("threshold", n(40.0))];
            add(&mut b, l, "surface_blur", &own);
        }
        add(&mut b, l, "noise", &[("amount", n(4.0))]);
        let (_, px) = see(e, &b, c);
        let own: Vec<f64> = px.chunks_exact(4).map(|p| f64::from(p[1])).collect();
        let mean = own.iter().sum::<f64>() / own.len() as f64;
        (own.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / own.len() as f64).sqrt()
    };
    let (before, after) = (rough(&mut e, false), rough(&mut e, true));
    println!("grain: {before} to {after}");
    assert!(before > 0.002 && after < before / 8.0, "{before} {after}");
}

/// A lens whose map has one brightness, and one whose map has two.
#[test]
fn a_lens_goes_by_a_map_of_depth() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let build = |kind: Own<'_>, map: Option<[f64; 2]>| {
        let mut b = B::new();
        b.depth(BitDepth::ThirtyTwo, false, None);
        let c = b.comp(400, 300, [0.0; 3]);
        let by = map.map(|light| {
            let inner = b.comp(400, 300, [0.0; 3]);
            for (v, x) in light.into_iter().zip([0.0, 200.0]) {
                b.solid(inner, [v, v, v, 1.0], 200, 300, [x, 0.0]);
            }
            let l = b.layer(c, LayerKind::Comp { item: inner }, [0.0, 0.0]);
            b.ap(Command::SetSwitch {
                at: l,
                switch: Switch::Visible,
                on: false,
            });
            l
        });
        let color = [COLOR[0], COLOR[1], COLOR[2], 1.0];
        let l = b.solid(c, color, 100, 60, [150.0, 120.0]);
        let mut own = kind.to_vec();
        if let Some(by) = by {
            own.push(("map", Value::Layer(Some(by.layer))));
            own.push(("place", Value::Enum(1)));
        }
        add(&mut b, l, "lens_blur", &own);
        (b, c)
    };
    let mut show = |of: (B, Id)| see(&mut e, &of.0, of.1).1;
    for (radius, light, focus) in [
        (6.0, 1.0, 0.0),
        (30.0, 0.5, 0.0),
        (30.0, 0.0, 100.0),
        (60.0, 0.75, 25.0),
        (100.0, 1.0, 0.0),
        (100.0, 0.07, 0.0),
    ] {
        let own = [("radius", n(radius)), ("focus", n(focus))];
        let got = show(build(&own, Some([light; 2])));
        let far = radius * (light - focus / 100.0f64).abs();
        let want = show(build(&[("radius", n(far))], None));
        let (mut sum, mut worst) = (0.0, 0.0f32);
        for (a, b) in got.iter().zip(&want) {
            sum += f64::from((a - b).abs());
            worst = worst.max((a - b).abs());
        }
        let mean = sum / got.len() as f64;
        println!("{radius} {light} {focus}: mean {mean:.5}, worst {worst:.4}");
        assert!(
            mean < 2e-3 && worst < 0.04,
            "{radius} {light}: {mean} {worst}"
        );
    }
    // In focus on the left, and as with one brightness far on the right.
    let own = [("radius", n(24.0))];
    let got = show(build(&own, Some([0.0, 1.0])));
    let want = show(build(&own, None));
    for y in (90..210).step_by(7) {
        for x in [120, 149, 151, 180, 199] {
            let v = f32::from(u8::from(x >= 150 && (120..180).contains(&y)));
            let c = COLOR.map(|c| c as f32 * v);
            let got = at(&got, 400, x, y);
            assert!(close(got, [c[0], c[1], c[2], v], 2e-3), "{x} {y}: {got:?}");
        }
        for x in [226, 240, 255, 270] {
            let (got, want) = (at(&got, 400, x, y), at(&want, 400, x, y));
            assert!(close(got, want, 0.03), "{x} {y}: {got:?}, not {want:?}");
        }
    }
}

/// In a smaller preview and in parts of the frame it is the same picture.
#[test]
fn blurs_are_the_same_at_every_size() {
    let Some(mut e) = common::engine() else {
        return;
    };
    for (kind, own) in [
        ("box_blur", [("radius", n(50.0))]),
        ("channel_blur", [("alpha", n(50.0))]),
        ("gaussian_blur", [("radius", n(50.0))]),
        ("surface_blur", [("radius", n(50.0))]),
        ("directional_blur", [("length", n(70.0))]),
        ("spin_blur", [("angle", n(50.0))]),
        ("zoom_blur", [("amount", n(50.0))]),
        ("lens_blur", [("radius", n(36.0))]),
        ("sharpen", [("radius", n(40.0))]),
    ] {
        let (b, c, _) = scene(kind, &own);
        let (w, whole) = render_with(&mut e, b.p(), c, 0, &RenderSettings::default());
        for d in [2, 4] {
            let s = RenderSettings {
                downsample: d,
                ..RenderSettings::default()
            };
            let (pw, px) = render_with(&mut e, b.p(), c, 0, &s);
            let mut sum = 0.0;
            for (i, v) in px.chunks_exact(4).enumerate() {
                let (x, y) = (i as u32 % pw * d, i as u32 / pw * d);
                let mut all = 0.0;
                for k in 0..d * d {
                    all += at(&whole, w, x + k % d, y + k / d)[0];
                }
                sum += (all / (d * d) as f32 - v[0]).abs();
            }
            let mean = sum / (px.len() / 4) as f32;
            assert!(mean < 0.004, "{kind} 1/{d}: {mean}");
        }
        let region = [120, 90, 130, 100];
        let s = RenderSettings {
            region: Some(region),
            ..RenderSettings::default()
        };
        let (pw, px) = render_with(&mut e, b.p(), c, 0, &s);
        for (i, v) in px.chunks_exact(4).enumerate() {
            let (x, y) = (i as u32 % pw + region[0], i as u32 / pw + region[1]);
            let (v, all) = ([v[0], v[1], v[2], v[3]], at(&whole, w, x, y));
            assert!(close(all, v, 8e-3), "{kind} {x} {y}: {v:?}, not {all:?}");
        }
    }
}
