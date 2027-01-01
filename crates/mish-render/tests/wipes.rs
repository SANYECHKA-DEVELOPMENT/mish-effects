// SPDX-License-Identifier: GPL-3.0-only
//! Transitions, the mirror and the offset against what they are by definition.

mod common;

use common::{B, at, render_with};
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

const W: i32 = 120;
const H: i32 = 80;
/// Where the layer lies in a frame of 200 by 150.
const X: i32 = 40;
const Y: i32 = 30;

/// A picture of 120 by 80 with nothing alike in it, whole up to its edges.
fn scene(kind: &str, values: Own<'_>) -> (B, Id, LayerRef) {
    let mut b = B::new();
    b.depth(BitDepth::ThirtyTwo, false, None);
    let inner = b.comp(W as u32, H as u32, [0.0; 3]);
    b.solid(inner, [0.2, 0.2, 0.2, 1.0], W as u32, H as u32, [0.0; 2]);
    for (i, x) in (0..W).step_by(8).enumerate() {
        let v = f64::from(x) / f64::from(W);
        let color = [0.1 + 0.8 * v, 0.3, 0.9 - 0.7 * v, 1.0];
        let top = (i as f64 * 13.0) % 50.0;
        b.solid(inner, color, 8, 24, [f64::from(x), top]);
    }
    let c = b.comp(200, 150, [0.0; 3]);
    let kind_of = LayerKind::Comp { item: inner };
    let l = b.layer(c, kind_of, [f64::from(X), f64::from(Y)]);
    if !kind.is_empty() {
        add(&mut b, l, kind, values);
    }
    (b, c, l)
}

fn see(e: &mut Engine, b: &B, c: Id, downsample: u32) -> (u32, Vec<f32>) {
    let s = RenderSettings {
        transparent: true,
        downsample,
        ..RenderSettings::default()
    };
    render_with(e, b.p(), c, 0, &s)
}

/// Every pixel of the frame against the picture without the effect: `want` gives how much of
/// which of its pixels is there.
fn compare(e: &mut Engine, what: &str, got: &(B, Id), want: impl Fn(i32, i32) -> (f32, i32, i32)) {
    let (plain, c, _) = scene("", &[]);
    let (w, before) = see(e, &plain, c, 1);
    let (_, px) = see(e, &got.0, got.1, 1);
    let mut worst = (0.0f32, 0, 0);
    for y in Y..Y + H {
        for x in X..X + W {
            let (part, fx, fy) = want(x - X, y - Y);
            let from = at(&before, w, (fx + X) as u32, (fy + Y) as u32);
            let own = at(&px, w, x as u32, y as u32);
            for i in 0..4 {
                let off = (own[i] - from[i] * part).abs();
                if off > worst.0 {
                    worst = (off, x - X, y - Y);
                }
            }
        }
    }
    println!("{what}: {worst:?}");
    assert!(worst.0 < 4e-3, "{what}: {worst:?}");
}

fn smooth(t: f64) -> f32 {
    let t = t.clamp(0.0, 1.0);
    (t * t * (3.0 - 2.0 * t)) as f32
}

#[test]
fn a_linear_wipe_crosses_the_layer() {
    let Some(mut e) = common::engine() else {
        return;
    };
    for (done, angle, feather) in [(25.0, 90.0, 0.0), (60.0, 90.0, 30.0), (40.0, 215.0, 20.0)] {
        let values = [
            ("completion", n(done)),
            ("angle", n(angle)),
            ("feather", n(feather)),
        ];
        let (b, c, _) = scene("linear_wipe", &values);
        let (sin, cos) = f64::to_radians(angle).sin_cos();
        let along = |x: f64, y: f64| x * sin - y * cos;
        let (w, h) = (f64::from(W), f64::from(H));
        let ends = [0.0, along(w, 0.0), along(0.0, h), along(w, h)];
        let first = ends.iter().copied().fold(f64::MAX, f64::min);
        let last = ends.iter().copied().fold(f64::MIN, f64::max);
        let soft = f64::max(feather, 1.0);
        let edge = first - soft + done / 100.0 * (last - first + soft);
        compare(&mut e, "linear", &(b, c), |x, y| {
            let d = along(f64::from(x) + 0.5, f64::from(y) + 0.5);
            (smooth((d - edge) / soft), x, y)
        });
    }
}

#[test]
fn a_radial_wipe_goes_around_like_a_clock() {
    let Some(mut e) = common::engine() else {
        return;
    };
    // A quarter from the top: which quarters of the layer are gone.
    for (way, gone) in [(0, [1, -1]), (1, [-1, -1])] {
        let (b, c, _) = scene(
            "radial_wipe",
            &[("completion", n(25.0)), ("way", Value::Enum(way))],
        );
        let (plain, pc, _) = scene("", &[]);
        let (w, before) = see(&mut e, &plain, pc, 1);
        let (_, px) = see(&mut e, &b, c, 1);
        for y in (Y..Y + H).step_by(3) {
            for x in (X..X + W).step_by(3) {
                let away = [x - X - W / 2, y - Y - H / 2];
                if away.iter().any(|v| v.abs() < 3) {
                    continue;
                }
                let part = if away.map(i32::signum) == gone {
                    0.0
                } else {
                    1.0
                };
                let own = at(&px, w, x as u32, y as u32);
                let from = at(&before, w, x as u32, y as u32);
                for i in 0..4 {
                    assert!(
                        (own[i] - part * from[i]).abs() < 2e-3,
                        "{way}: {away:?} {own:?}"
                    );
                }
            }
        }
    }
    // Both ways: as much on the left as on the right, and half of it below the middle.
    let (b, c, _) = scene(
        "radial_wipe",
        &[("completion", n(50.0)), ("way", Value::Enum(2))],
    );
    let (w, px) = see(&mut e, &b, c, 1);
    let alpha = |x: i32, y: i32| at(&px, w, (X + x) as u32, (Y + y) as u32)[3];
    assert_eq!([alpha(20, 10), alpha(100, 10)], [0.0; 2]);
    assert_eq!([alpha(20, 70), alpha(100, 70)], [1.0; 2]);
}

#[test]
fn a_gradient_wipe_takes_the_dark_parts_first() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let light = |c: [f32; 4]| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
    let (plain, pc, _) = scene("", &[]);
    let (w, before) = see(&mut e, &plain, pc, 1);
    for invert in [0, 1] {
        for done in [20.0, 30.0, 45.0, 75.0] {
            let values = [("completion", n(done)), ("invert", Value::Enum(invert))];
            let (b, c, _) = scene("gradient_wipe", &values);
            let (_, px) = see(&mut e, &b, c, 1);
            let mut kept = 0;
            for y in Y..Y + H {
                for x in X..X + W {
                    let from = light(at(&before, w, x as u32, y as u32));
                    let from = if invert == 1 { 1.0 - from } else { from };
                    let edge = done as f32 / 100.0;
                    if (from - edge).abs() < 5e-3 {
                        continue;
                    }
                    let a = at(&px, w, x as u32, y as u32)[3];
                    assert_eq!(a, f32::from(u8::from(from > edge)), "{done} {from}");
                    kept += a as i32;
                }
            }
            println!("{invert} {done}: {kept} left");
        }
    }
}

/// Whatever the values: the layer is whole at 0 and gone at 100 %, at every resolution.
#[test]
fn wipes_begin_with_all_and_end_with_nothing() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let all: [(&str, Own<'_>); 15] = [
        ("linear_wipe", &[("feather", Value::Scalar(300.0))]),
        ("linear_wipe", &[("angle", Value::Scalar(33.0))]),
        ("radial_wipe", &[("feather", Value::Scalar(80.0))]),
        ("radial_wipe", &[("way", Value::Enum(2))]),
        ("gradient_wipe", &[("softness", Value::Scalar(70.0))]),
        ("blinds", &[]),
        ("blinds", &[("feather", Value::Scalar(300.0))]),
        ("blinds", &[("width", Value::Scalar(1.0))]),
        ("block_dissolve", &[("softness", Value::Scalar(60.0))]),
        ("block_dissolve", &[("feather", Value::Scalar(100.0))]),
        ("iris", &[("feather", Value::Scalar(120.0))]),
        ("iris", &[("star", Value::Scalar(80.0))]),
        ("iris", &[("way", Value::Enum(1))]),
        ("cards", &[]),
        ("cards", &[("perspective", Value::Scalar(0.0))]),
    ];
    let (plain, pc, _) = scene("", &[]);
    for (kind, values) in all {
        let with = |done: f64| {
            let mut own = values.to_vec();
            own.push(("completion", n(done)));
            scene(kind, &own)
        };
        for downsample in [1, 2, 4] {
            let whole = see(&mut e, &plain, pc, downsample).1;
            let (b, c, _) = with(0.0);
            assert_eq!(see(&mut e, &b, c, downsample).1, whole, "{kind}");
            let (b, c, _) = with(100.0);
            let left = see(&mut e, &b, c, downsample).1;
            assert!(left.iter().all(|v| *v == 0.0), "{kind}");
            // It is on its way without a jump at either end.
            let sum = |px: &[f32]| px.chunks_exact(4).map(|p| f64::from(p[3])).sum::<f64>();
            let (b, c, _) = with(0.05);
            let near = sum(&see(&mut e, &b, c, downsample).1) / sum(&whole);
            assert!(near > 0.985, "{kind}, {downsample}: {near}");
            let (b, c, _) = with(99.95);
            let near = sum(&see(&mut e, &b, c, downsample).1) / sum(&whole);
            assert!(near < 0.015, "{kind}, {downsample}: {near}");
        }
    }
}

#[test]
fn every_slat_of_a_blind_goes_alike() {
    let Some(mut e) = common::engine() else {
        return;
    };
    for (done, angle, width, feather) in [
        (25.0, 90.0, 20.0, 0.0),
        (40.0, 180.0, 16.0, 6.0),
        (70.0, 305.0, 23.5, 0.0),
        (50.0, 0.0, 9.0, 40.0),
    ] {
        let values = [
            ("completion", n(done)),
            ("angle", n(angle)),
            ("width", n(width)),
            ("feather", n(feather)),
        ];
        let (b, c, _) = scene("blinds", &values);
        let (sin, cos) = f64::to_radians(angle).sin_cos();
        let along = |x: f64, y: f64| x * sin - y * cos;
        let (w, h) = (f64::from(W), f64::from(H));
        let ends = [0.0, along(w, 0.0), along(0.0, h), along(w, h)];
        let first = ends.iter().copied().fold(f64::MAX, f64::min);
        let soft = f64::max(feather, 1.0);
        compare(&mut e, "blinds", &(b, c), |x, y| {
            let d = along(f64::from(x) + 0.5, f64::from(y) + 0.5) - first;
            // Counted: how many of many places around are in the part of a slat that is left.
            let many = 4000;
            let left = (0..many).filter(|i| {
                let at = d + ((f64::from(*i) + 0.5) / f64::from(many) - 0.5) * soft;
                (at / width).rem_euclid(1.0) >= done / 100.0
            });
            (left.count() as f32 / many as f32, x, y)
        });
    }
}

#[test]
fn blocks_go_one_by_one() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let (plain, pc, _) = scene("", &[]);
    let (w, before) = see(&mut e, &plain, pc, 1);
    let mut last = [true; 150];
    for done in [10.0, 35.0, 60.0, 90.0] {
        let values = [
            ("completion", n(done)),
            ("width", n(8.0)),
            ("height", n(8.0)),
        ];
        let (b, c, _) = scene("block_dissolve", &values);
        let (_, px) = see(&mut e, &b, c, 1);
        let mut now = [false; 150];
        for y in 0..H {
            for x in 0..W {
                let (fx, fy) = ((X + x) as u32, (Y + y) as u32);
                let (own, from) = (at(&px, w, fx, fy), at(&before, w, fx, fy));
                let block = (y / 8 * 15 + x / 8) as usize;
                let whole = own[3] > 0.5;
                if x % 8 == 0 && y % 8 == 0 {
                    now[block] = whole;
                }
                // All of a block is there or nothing, up to its edges.
                assert_eq!(whole, now[block], "{x} {y}");
                let want = if whole { from } else { [0.0; 4] };
                assert!(common::close(own, want, 1e-3), "{x} {y}: {own:?}");
            }
        }
        // None comes back, and as many are gone as it says.
        assert!(now.iter().zip(&last).all(|(now, last)| *last || !now));
        let left = now.iter().filter(|v| **v).count() as f64 / 150.0;
        assert!((left - 1.0 + done / 100.0).abs() < 0.1, "{done}: {left}");
        last = now;
    }
}

/// Against a star made of its points, and whether a place is inside by its turns around it.
#[test]
fn an_iris_is_a_star() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let size = |v: i32| f64::from(v);
    for (points, deep, angle, center, way) in [
        (4.0, 0.0, 45.0, [60.0, 40.0], 0),
        (3.0, 0.0, 0.0, [30.0, 50.0], 1),
        (5.0, 50.0, 20.0, [70.0, 35.0], 0),
        (9.0, 30.0, -50.0, [60.0, 40.0], 1),
    ] {
        let count = points as u32 * 2;
        let corner = |i: u32| {
            let turn = f64::to_radians(angle) + f64::from(i) * std::f64::consts::PI / points;
            let inner = (std::f64::consts::PI / points).cos() * (1.0 - deep / 100.0);
            let far = if i.is_multiple_of(2) { 1.0 } else { inner };
            [turn.sin() * far, -turn.cos() * far]
        };
        let inside = |p: [f64; 2], r: f64| {
            let q = [(p[0] - center[0]) / r, (p[1] - center[1]) / r];
            let mut odd = false;
            for i in 0..count {
                let (a, b) = (corner(i), corner((i + 1) % count));
                if (a[1] > q[1]) != (b[1] > q[1]) {
                    let x = a[0] + (q[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
                    odd ^= q[0] < x;
                }
            }
            odd
        };
        // The smallest star with the whole layer in it: by halves, along its edge.
        let (mut small, mut large) = (1.0, 5000.0);
        for _ in 0..40 {
            let r = 0.5 * (small + large);
            let all = (0..=480).all(|i| {
                let t = f64::from(i) / 480.0;
                let (w, h) = (size(W), size(H));
                let edge = [[t * w, 0.0], [t * w, h], [0.0, t * h], [w, t * h]];
                edge.iter().all(|p| inside(*p, r))
            });
            if all {
                large = r;
            } else {
                small = r;
            }
        }
        for done in [20.0, 50.0, 80.0] {
            let values = [
                ("completion", n(done)),
                ("points", n(points)),
                ("star", n(deep)),
                ("angle", n(angle)),
                ("center", Value::Vec2(center)),
                ("way", Value::Enum(way)),
            ];
            let (b, c, _) = scene("iris", &values);
            let (w, px) = see(&mut e, &b, c, 1);
            let part = if way == 1 {
                1.0 - done / 100.0
            } else {
                done / 100.0
            };
            let r = large * part;
            let mut seen = [0; 2];
            for y in 0..H {
                for x in 0..W {
                    let p = [size(x) + 0.5, size(y) + 0.5];
                    let (less, more) = (inside(p, r * 0.94 - 1.0), inside(p, r * 1.06 + 1.0));
                    if less != more {
                        continue;
                    }
                    let a = at(&px, w, (X + x) as u32, (Y + y) as u32)[3];
                    let want = f32::from(u8::from(less == (way == 1)));
                    assert!((a - want).abs() < 1e-3, "{points} {done} {x} {y}: {a}");
                    seen[usize::from(less)] += 1;
                }
            }
            assert!(seen.iter().all(|n| *n > 20), "{points} {done}: {seen:?}");
        }
    }
}

/// All cards at once, without perspective: each is as narrow as a turned card is.
#[test]
fn cards_turn_about_their_middle() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let (plain, pc, _) = scene("", &[]);
    let (w, before) = see(&mut e, &plain, pc, 1);
    let sum = |px: &[f32]| px.chunks_exact(4).map(|p| f64::from(p[3])).sum::<f64>();
    for turn in 0..4 {
        for done in [30.0, 60.0, 85.0] {
            let values = [
                ("completion", n(done)),
                ("columns", n(3.0)),
                ("rows", n(7.0)),
                ("turn", Value::Enum(turn)),
                ("together", n(100.0)),
                ("perspective", n(0.0)),
                ("shade", n(0.0)),
            ];
            let (b, c, _) = scene("cards", &values);
            let (_, px) = see(&mut e, &b, c, 1);
            let s = done / 200.0;
            let cos = (std::f64::consts::PI * s * s * (3.0 - 2.0 * s)).cos();
            let left = sum(&px) / sum(&before);
            assert!(
                (left - cos).abs() < 0.01,
                "{turn} {done}: {left}, not {cos}"
            );
            // The middle line stays where it is. Seven rows do not meet between pixels, and no
            // line is left there.
            if turn < 2 {
                for y in 0..H {
                    let own = at(&px, w, (X + 60) as u32, (Y + y) as u32);
                    assert!(own[3] > 0.99, "{done} {y}: {own:?}");
                }
            }
        }
    }
}

/// Behind the cards another layer comes up, the right way round.
#[test]
fn cards_have_another_layer_on_their_back() {
    let Some(mut e) = common::engine() else {
        return;
    };
    for place in [0, 1] {
        let with = |done: f64| {
            let (mut b, c, l) = scene("", &[]);
            let inner = b.comp(W as u32, H as u32, [0.0; 3]);
            b.solid(inner, [0.9, 0.1, 0.1, 1.0], 60, 80, [0.0; 2]);
            b.solid(inner, [0.1, 0.9, 0.1, 1.0], 60, 80, [60.0, 0.0]);
            let kind = LayerKind::Comp { item: inner };
            let other = b.layer(c, kind, [f64::from(X), f64::from(Y)]);
            b.ap(Command::SetSwitch {
                at: other,
                switch: Switch::Visible,
                on: false,
            });
            let values = [
                ("completion", n(done)),
                ("columns", n(4.0)),
                ("rows", n(2.0)),
                ("together", n(100.0)),
                ("shade", n(0.0)),
                ("perspective", n(0.0)),
                ("back", Value::Layer(Some(other.layer))),
                ("place", Value::Enum(place)),
            ];
            add(&mut b, l, "cards", &values);
            (b, c)
        };
        for done in [80.0, 100.0] {
            let (b, c) = with(done);
            let (w, px) = see(&mut e, &b, c, 1);
            // The middles of the four columns.
            for (x, want) in [
                (15, [0.9, 0.1, 0.1, 1.0]),
                (45, [0.9, 0.1, 0.1, 1.0]),
                (75, [0.1, 0.9, 0.1, 1.0]),
                (105, [0.1, 0.9, 0.1, 1.0]),
            ] {
                let own = at(&px, w, (X + x) as u32, (Y + 30) as u32);
                assert!(
                    common::close(own, want, 2e-3),
                    "{place} {done} {x}: {own:?}"
                );
            }
            if done == 100.0 {
                for y in Y..Y + H {
                    for x in X..X + W {
                        assert!(at(&px, w, x as u32, y as u32)[3] > 0.999, "{x} {y}");
                    }
                }
            }
        }
    }
}

#[test]
fn a_mirror_shows_one_side_on_the_other() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let (b, c, _) = scene("mirror", &[]);
    compare(&mut e, "left on the right", &(b, c), |x, y| {
        (1.0, x.min(W - 1 - x), y)
    });
    let (b, c, _) = scene("mirror", &[("angle", n(180.0))]);
    compare(&mut e, "right on the left", &(b, c), |x, y| {
        (1.0, x.max(W - 1 - x), y)
    });
    let center = Value::Vec2([60.0, 25.0]);
    let (b, c, _) = scene("mirror", &[("angle", n(90.0)), ("center", center)]);
    // Below 50 there is what would lie above the layer.
    compare(&mut e, "above below", &(b, c), |x, y| match 49 - y {
        up if y < 25 || up < 0 => (if y < 25 { 1.0 } else { 0.0 }, x, y),
        up => (1.0, x, up),
    });
}

#[test]
fn an_offset_brings_in_what_goes_out() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let center = |x: i32, y: i32| {
        let to = [f64::from(W / 2 + x), f64::from(H / 2 + y)];
        ("center", Value::Vec2(to))
    };
    for (x, y) in [(17, 0), (-31, 22), (W + 5, -3 * H - 7)] {
        let (b, c, _) = scene("offset", &[center(x, y)]);
        compare(&mut e, "offset", &(b, c), |px, py| {
            (1.0, (px - x).rem_euclid(W), (py - y).rem_euclid(H))
        });
    }
    // Not moved, or not to be seen: nothing to do.
    let (plain, pc, _) = scene("", &[]);
    let whole = see(&mut e, &plain, pc, 1).1;
    for own in [&[center(0, 0)][..], &[center(9, 9), ("original", n(100.0))]] {
        let (b, c, _) = scene("offset", own);
        assert_eq!(see(&mut e, &b, c, 1).1, whole);
    }
    // Between two pixels there is no seam: all of it is as opaque as before.
    let half = Value::Vec2([73.4, 51.7]);
    let (b, c, _) = scene("offset", &[("center", half)]);
    let (w, px) = see(&mut e, &b, c, 1);
    for y in Y..Y + H {
        for x in X..X + W {
            let a = at(&px, w, x as u32, y as u32)[3];
            assert!((a - 1.0).abs() < 1e-3, "{x} {y}: {a}");
        }
    }
}

/// On an adjustment layer the picture is the frame, and the layer may be turned in it: a wipe
/// goes along the layer.
#[test]
fn an_adjustment_layer_wipes_along_itself() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let mut b = B::new();
    b.depth(BitDepth::ThirtyTwo, false, None);
    let c = b.comp(200, 150, [0.0; 3]);
    b.solid(c, [1.0; 4], 200, 150, [0.0; 2]);
    let l = b.solid(c, [1.0; 4], 100, 60, [150.0, 25.0]);
    b.ap(Command::SetSwitch {
        at: l,
        switch: Switch::Adjustment,
        on: true,
    });
    // Its upper edge goes down from (150, 25), the layer is on the left of it.
    b.set(l, props::ROTATION_Z, n(90.0));
    add(&mut b, l, "linear_wipe", &[("completion", n(50.0))]);
    let (w, px) = see(&mut e, &b, c, 1);
    let alpha = |x: u32, y: u32| at(&px, w, x, y)[3];
    // The first half of its width, from y 25 to 75, is gone.
    assert!(alpha(120, 40) < 0.01, "{}", alpha(120, 40));
    assert!(alpha(120, 110) > 0.99, "{}", alpha(120, 110));
    assert!(alpha(40, 40) > 0.99, "beside the layer nothing changes");
}
