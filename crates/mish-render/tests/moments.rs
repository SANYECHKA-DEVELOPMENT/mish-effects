// SPDX-License-Identifier: GPL-3.0-only
//! Effects that read other moments of a layer: that they show what is there at that time, and that
//! no picture outlives a change in a frame it was made of.

mod common;

use common::{B, at, engine, render, render_with};
use mish_core::effect::Effect;
use mish_core::layer::{LayerKind, Switch, props};
use mish_core::project::BitDepth;
use mish_core::property::{PropGroup, Property};
use mish_core::{Command, Id, LayerRef, Time, Value};
use mish_render::{Engine, RenderSettings};

const W: u32 = 200;
const H: u32 = 60;
const FRAME: i64 = common::S / 30;
const RED: [f64; 4] = [0.8, 0.3, 0.1, 1.0];

type Own<'a> = &'a [(&'a str, Value)];

fn n(v: f64) -> Value {
    Value::Scalar(v)
}

/// So many frames, in seconds.
fn frames(n: f64) -> Value {
    Value::Scalar(n / 30.0)
}

fn add(b: &mut B, at: LayerRef, kind: &str, values: Own<'_>) -> Id {
    let id = b.p().peek_id();
    let layers = &b.p().comp(at.comp).expect("comp").layers;
    let index = layers[&at.layer].effects.len();
    let mut props = PropGroup::default();
    for (name, v) in values {
        props.insert(&[(*name).to_owned()], Property::new(v.clone()));
    }
    let effect = Effect::new(id, kind);
    b.ap(Command::AddEffect {
        at,
        index,
        effect,
        props,
    });
    id
}

fn switch(b: &mut B, at: LayerRef, switch: Switch, on: bool) {
    b.ap(Command::SetSwitch { at, switch, on });
}

fn base() -> (B, Id) {
    let mut b = B::new();
    b.depth(BitDepth::ThirtyTwo, false, None);
    let c = b.comp(W, H, [0.0; 3]);
    (b, c)
}

/// It goes four pixels to the right each frame.
fn runner(b: &mut B, c: Id) -> LayerRef {
    let l = b.solid(c, RED, 12, 12, [0.0, 20.0]);
    for f in [0, 40] {
        let to = Value::Vec3([4.0 * f as f64, 20.0, 0.0]);
        b.key(l, props::POSITION, Time(f * FRAME), to);
    }
    l
}

/// The runner in a composition of its own. Effects get a layer as it is before it is placed: where
/// the layer itself moves to is no part of its picture.
fn running(b: &mut B, c: Id) -> LayerRef {
    let inner = b.comp(W, H, [0.0; 3]);
    runner(b, inner);
    b.layer(c, LayerKind::Comp { item: inner }, [0.0; 2])
}

fn worst(a: &[f32], b: &[f32]) -> f32 {
    assert_eq!(a.len(), b.len());
    let far = a.iter().zip(b).map(|(a, b)| (a - b).abs());
    far.fold(
        0.0,
        |m, d| if d.is_nan() { f32::INFINITY } else { m.max(d) },
    )
}

fn see(e: &mut Engine, b: &B, c: Id, frame: i64) -> Vec<f32> {
    render(e, b.p(), c, frame).1
}

/// Solids that stand still, each with its opacity, the lowest first.
fn standing(all: &[(f64, f64)]) -> (B, Id) {
    let (mut b, c) = base();
    for (x, opacity) in all {
        let l = b.solid(c, RED, 12, 12, [*x, 20.0]);
        b.set(l, props::OPACITY, n(opacity * 100.0));
    }
    (b, c)
}

const TWO: [(&str, Value); 4] = [
    ("delay", Value::Scalar(2.0 / 30.0)),
    ("count", Value::Scalar(3.0)),
    ("strength", Value::Scalar(80.0)),
    ("fade", Value::Scalar(50.0)),
];

/// The keys of the layer itself move all of it, with what it shows of other moments.
#[test]
fn the_place_of_the_layer_is_that_of_now() {
    let Some(mut e) = engine() else {
        return;
    };
    let (mut plain, p) = base();
    runner(&mut plain, p);
    let (mut b, c) = base();
    let l = runner(&mut b, c);
    add(&mut b, l, "posterize_time", &[("rate", n(5.0))]);
    let far = worst(&see(&mut e, &b, c, 10), &see(&mut e, &plain, p, 10));
    assert!(far < 1e-6, "{far}");
}

#[test]
fn echoes_are_where_the_layer_was() {
    let Some(mut e) = engine() else {
        return;
    };
    let (mut b, c) = base();
    let l = running(&mut b, c);
    add(&mut b, l, "echo", &TWO);
    let got = see(&mut e, &b, c, 20);
    let (b, still) = standing(&[(56.0, 0.2), (64.0, 0.4), (72.0, 0.8), (80.0, 1.0)]);
    let far = worst(&got, &see(&mut e, &b, still, 0));
    assert!(far < 1e-5, "{far}");

    // Before its first frame there is no layer to be seen.
    let (mut b, c) = base();
    let l = running(&mut b, c);
    add(&mut b, l, "echo", &TWO);
    let got = see(&mut e, &b, c, 3);
    let (b, still) = standing(&[(4.0, 0.8), (12.0, 1.0)]);
    let far = worst(&got, &see(&mut e, &b, still, 0));
    assert!(far < 1e-5, "{far}");
}

/// What the effects above make is echoed too, and those below work on all of it.
#[test]
fn the_order_of_the_effects_counts() {
    let Some(mut e) = engine() else {
        return;
    };
    let blur = [("radius", n(5.0))];
    let mut all = Vec::new();
    for order in [["gaussian_blur", "echo"], ["echo", "gaussian_blur"]] {
        let (mut b, c) = base();
        let l = running(&mut b, c);
        for kind in order {
            let own: Own<'_> = if kind == "echo" { &TWO } else { &blur };
            add(&mut b, l, kind, own);
        }
        all.push(see(&mut e, &b, c, 20));
    }
    let of = |blurred: bool| {
        let (mut b, c) = base();
        for (x, o) in [(56.0, 0.2), (64.0, 0.4), (72.0, 0.8), (80.0, 1.0)] {
            let l = b.solid(c, RED, 12, 12, [x, 20.0]);
            b.set(l, props::OPACITY, n(o * 100.0));
            if blurred {
                add(&mut b, l, "gaussian_blur", &blur);
            }
        }
        (b, c)
    };
    let (b, c) = of(true);
    let far = worst(&all[0], &see(&mut e, &b, c, 0));
    assert!(far < 1e-4, "blurred, then echoed: {far}");
    // Blurred together, as a composition of all of them.
    let (mut b, inner) = of(false);
    let out = b.comp(W, H, [0.0; 3]);
    let l = b.layer(out, LayerKind::Comp { item: inner }, [0.0; 2]);
    add(&mut b, l, "gaussian_blur", &blur);
    let far = worst(&all[1], &see(&mut e, &b, out, 0));
    assert!(far < 1e-4, "echoed, then blurred: {far}");
}

/// Five pictures a second out of thirty: six frames are the same, and are drawn once.
#[test]
fn posterized_time_stands_still_and_is_drawn_once() {
    let Some(mut e) = engine() else {
        return;
    };
    let (mut plain, p) = base();
    runner(&mut plain, p);
    let (mut b, c) = base();
    let l = running(&mut b, c);
    add(&mut b, l, "posterize_time", &[("rate", n(5.0))]);
    let key = |b: &B, f: i64| {
        let t = Time(f * FRAME);
        let plan = mish_render::plan::plan(b.p(), c, t, &RenderSettings::default());
        plan.expect("plan").key
    };
    for f in [0, 5, 6, 11, 14, 29] {
        let from = f / 6 * 6;
        let far = worst(&see(&mut e, &b, c, f), &see(&mut e, &plain, p, from));
        assert_eq!(far, 0.0, "frame {f}");
    }
    // The first of them is the layer as it is, the others are all of one picture.
    for f in 8..12 {
        assert_eq!(key(&b, f), key(&b, 7), "frame {f}");
    }
    assert_ne!(key(&b, 13), key(&b, 7));
}

/// Black is before, white is after, and what the map leaves out is now.
#[test]
fn a_map_chooses_the_moment() {
    let Some(mut e) = engine() else {
        return;
    };
    let (mut plain, p) = base();
    runner(&mut plain, p);
    for (light, frame) in [(0.0, 11), (0.25, 13), (0.5, 15), (0.75, 17), (1.0, 19)] {
        for mix in [0, 1] {
            let (mut b, c) = base();
            let map = b.solid(c, [light, light, light, 1.0], 9, 9, [0.0; 2]);
            switch(&mut b, map, Switch::Visible, false);
            let l = running(&mut b, c);
            let own = [
                ("map", Value::Layer(Some(map.layer))),
                ("time", frames(4.0)),
                ("steps", n(30.0)),
                ("mix", Value::Enum(mix)),
            ];
            add(&mut b, l, "time_displacement", &own);
            let far = worst(&see(&mut e, &b, c, 15), &see(&mut e, &plain, p, frame));
            assert!(far < 1e-4, "{light}, mixed {mix}: {far}");
        }
    }
}

/// All that is below it, and nothing that is above.
#[test]
fn an_adjustment_layer_echoes_what_is_below() {
    let Some(mut e) = engine() else {
        return;
    };
    let build = |effects: &[&str]| {
        let (mut b, c) = base();
        runner(&mut b, c);
        let a = b.solid(c, [1.0; 4], W, H, [0.0; 2]);
        switch(&mut b, a, Switch::Adjustment, true);
        for kind in effects {
            let own: Own<'_> = match *kind {
                "echo" => &[
                    ("delay", Value::Scalar(4.0 / 30.0)),
                    ("count", Value::Scalar(1.0)),
                    ("strength", Value::Scalar(50.0)),
                    ("mode", Value::Enum(2)),
                ],
                "posterize_time" => &[("rate", Value::Scalar(5.0))],
                _ => &[],
            };
            add(&mut b, a, kind, own);
        }
        b.solid(c, [0.0, 0.0, 1.0, 1.0], 6, 6, [150.0, 0.0]);
        (b, c)
    };
    let (b, c) = build(&["echo"]);
    let (w, px) = render(&mut e, b.p(), c, 20);
    // The layer itself, its echo, and the one above it.
    let seen = |x: u32| at(&px, w, x, 26)[0];
    assert!((seen(86) - 0.8).abs() < 1e-5, "{}", seen(86));
    assert!((seen(70) - 0.4).abs() < 1e-5, "{}", seen(70));
    assert!(at(&px, w, 152, 2)[2] > 0.999);
    let (b, c) = build(&["posterize_time"]);
    let (plain, p) = build(&[]);
    let far = worst(&see(&mut e, &b, c, 22), &see(&mut e, &plain, p, 18));
    assert!(far < 1e-6, "{far}");
    // Below another effect it shows what that one made at the time.
    let (b, c) = build(&["invert", "posterize_time"]);
    let (plain, p) = build(&["invert"]);
    let far = worst(&see(&mut e, &b, c, 22), &see(&mut e, &plain, p, 18));
    assert!(far < 1e-6, "{far}");
}

/// Nothing a neighbouring frame was made of may stay after it is changed.
#[test]
fn a_change_in_a_neighbouring_frame_is_noticed() {
    let Some(mut warm) = engine() else {
        return;
    };
    let (mut b, inner) = base();
    let l = runner(&mut b, inner);
    let c = b.comp(W, H, [0.0; 3]);
    let outer = b.layer(c, LayerKind::Comp { item: inner }, [0.0; 2]);
    add(&mut b, outer, "echo", &TWO);
    let first = see(&mut warm, &b, c, 20);
    // Frame 20 itself stays as it was, and so does all of what frame 18 is.
    for f in [18, 20] {
        let to = Value::Vec3([4.0 * f as f64, 20.0, 0.0]);
        b.key(l, props::POSITION, Time(f * FRAME), to);
    }
    let same = worst(&first, &see(&mut warm, &b, c, 20));
    assert!(same < 1e-6, "{same}");
    b.key(
        l,
        props::POSITION,
        Time(16 * FRAME),
        Value::Vec3([64.0, 40.0, 0.0]),
    );
    let after = see(&mut warm, &b, c, 20);
    assert!(worst(&first, &after) > 0.1, "it still shows the old one");
    let mut cold = engine().expect("there was one");
    let far = worst(&after, &see(&mut cold, &b, c, 20));
    assert!(far < 1e-6, "{far}");
}

/// Effects one under the other that each read dozens of moments of the one above.
#[test]
fn many_of_them_neither_hang_nor_fill_the_memory() {
    let Some(mut e) = engine() else {
        return;
    };
    let (mut b, c) = base();
    let l = running(&mut b, c);
    let own = [("delay", frames(1.0)), ("count", n(8.0)), ("fade", n(0.0))];
    for _ in 0..3 {
        add(&mut b, l, "echo", &own);
    }
    let budget = 4 << 20;
    e.set_cache_budget(budget);
    let start = std::time::Instant::now();
    let got = see(&mut e, &b, c, 35);
    println!("three times eight echoes: {:?}", start.elapsed());
    assert!(start.elapsed().as_secs() < 60);
    assert!(got.iter().all(|v| v.is_finite()));
    assert!(e.cache_bytes() <= budget, "{}", e.cache_bytes());
    // With as many as anybody would add, all that is to be drawn is still known at once.
    for _ in 0..12 {
        add(&mut b, l, "echo", &own);
    }
    let start = std::time::Instant::now();
    let settings = RenderSettings::default();
    let plan = mish_render::plan::plan(b.p(), c, Time(35 * FRAME), &settings);
    assert!(plan.expect("plan").footage().is_empty());
    assert!(start.elapsed().as_secs() < 20, "{:?}", start.elapsed());
}

/// At half the size it is the same picture, smaller; with motion blur there is an echo as well.
#[test]
fn it_follows_the_resolution() {
    let Some(mut e) = engine() else {
        return;
    };
    let (mut b, c) = base();
    let l = running(&mut b, c);
    add(&mut b, l, "echo", &TWO);
    let half = RenderSettings {
        downsample: 2,
        ..RenderSettings::default()
    };
    let (w, px) = render_with(&mut e, b.p(), c, 20, &half);
    assert_eq!(w, W / 2);
    let seen = at(&px, w, 35, 13)[0];
    // Only the second echo is there, 4 pixels after the last one.
    assert!((seen - 0.4 * 0.8).abs() < 0.01, "{seen}");
}

/// How long a frame of 3840 by 2160 takes with them while it plays, and the first one, for which
/// nothing is there yet. Run alone and in release, see docs/BENCH.md.
#[test]
#[ignore = "a measurement"]
fn time_of_moments_in_4k() {
    let Some(mut e) = engine() else {
        return;
    };
    let count = |v: f64| ("count", n(v));
    type Scene<'a> = (&'a str, &'a str, Vec<(&'a str, Value)>);
    let scenes: [Scene<'_>; 6] = [
        ("six echoes", "echo", vec![("delay", frames(2.0))]),
        (
            "sixty-four echoes",
            "echo",
            vec![("delay", frames(1.0)), count(64.0), ("fade", n(0.0))],
        ),
        ("posterized", "posterize_time", vec![]),
        ("25 moments", "time_displacement", vec![]),
        (
            "65 moments",
            "time_displacement",
            vec![("time", n(2.0)), ("mix", Value::Enum(1))],
        ),
        ("nothing", "gaussian_blur", vec![("radius", n(0.0))]),
    ];
    for (name, kind, own) in scenes {
        e.clear_cache();
        let (mut b, _) = base();
        b.depth(BitDepth::Sixteen, false, None);
        let inner = b.comp(3840, 2160, [0.0; 3]);
        for i in 0..5 {
            let color = [0.2 * f64::from(i), 0.5, 0.3, 1.0];
            let l = b.solid(inner, color, 900, 900, [0.0; 2]);
            for f in [0, 60] {
                let to = [50.0 * f as f64, 200.0 * f64::from(i), 0.0];
                b.key(l, props::POSITION, Time(f * FRAME), Value::Vec3(to));
            }
        }
        let c = b.comp(3840, 2160, [0.1; 3]);
        let l = b.layer(c, LayerKind::Comp { item: inner }, [0.0; 2]);
        add(&mut b, l, kind, &own);
        let mut took = Vec::new();
        for f in 25..50 {
            let start = std::time::Instant::now();
            let (s, none) = (RenderSettings::default(), mish_render::CancelToken::new());
            let t = Time(f * FRAME);
            let made = e.render(b.p(), c, t, &s, &mish_render::NoMedia, &none);
            made.expect("render");
            let done = wgpu::PollType::wait_indefinitely();
            e.gpu().device.poll(done).expect("the GPU answers");
            took.push(start.elapsed().as_secs_f64() * 1e3);
        }
        let first = took.remove(0);
        took.sort_by(f64::total_cmp);
        let (median, worst) = (took[took.len() / 2], took[took.len() - 1]);
        println!("{name}: first {first:.1} ms, then median {median:.1} ms, worst {worst:.1} ms");
    }
}

/// How opaque a layer is trembles, but not how it fades or where it goes.
#[test]
fn a_trembling_matte_gets_calm() {
    let Some(mut e) = engine() else {
        return;
    };
    let all = [0.5, 0.7, 0.45, 0.5, 0.2, 0.55, 0.5, 0.95, 0.4, 0.6];
    for (each, amount, limit) in [(1, 1.0, 1.0), (2, 1.0, 1.0), (3, 0.6, 1.0), (1, 1.0, 0.25)] {
        let (mut b, c) = base();
        let inner = b.comp(W, H, [0.0; 3]);
        let l = b.solid(inner, RED, W, H, [0.0; 2]);
        for (f, a) in all.iter().enumerate() {
            b.key(l, props::OPACITY, Time(f as i64 * FRAME), n(100.0 * a));
        }
        let l = b.layer(c, LayerKind::Comp { item: inner }, [0.0; 2]);
        let values = [
            ("frames", n(f64::from(each))),
            ("amount", n(100.0 * amount)),
            ("limit", n(100.0 * limit)),
        ];
        add(&mut b, l, "matte_steady", &values);
        let see = RenderSettings {
            transparent: true,
            ..RenderSettings::default()
        };
        for (f, own) in all.iter().enumerate() {
            // Before the beginning it is as it is now. Behind the last key it stays.
            let mut near: Vec<f64> = (-each..=each)
                .map(|i| match f as i32 + i {
                    n if n < 0 => *own,
                    n => all[(n as usize).min(all.len() - 1)],
                })
                .collect();
            near.sort_by(f64::total_cmp);
            let by = near[each as usize] - own;
            let part = (2.0 - by.abs() / limit).clamp(0.0, 1.0);
            let want = own + by * part * amount;
            let (w, px) = render_with(&mut e, b.p(), c, f as i64, &see);
            let got = at(&px, w, 50, 30);
            for i in 0..4 {
                let want = (RED[i] * want) as f32;
                assert!(
                    (got[i] - want).abs() < 1e-3,
                    "{each}, {f}: {got:?}, not {want}"
                );
            }
        }
    }
    // What moves by more than it is wide is no tremble either.
    let (mut b, c) = base();
    let l = running(&mut b, c);
    let want: Vec<_> = (0..6).map(|f| render(&mut e, b.p(), c, f)).collect();
    add(&mut b, l, "matte_steady", &[("frames", n(3.0))]);
    for (f, want) in want.iter().enumerate() {
        let got = render(&mut e, b.p(), c, f as i64);
        assert!(worst(&got.1, &want.1) < 1e-4, "frame {f}");
    }
}
