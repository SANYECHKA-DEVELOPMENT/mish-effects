// SPDX-License-Identifier: GPL-3.0-only
//! Edges of mattes that move and get soft, and small things that go: against the distances on paper.

mod common;

use common::{B, at, render_with};
use mish_core::effect::Effect;
use mish_core::layer::LayerKind;
use mish_core::project::BitDepth;
use mish_core::property::{PropGroup, Property};
use mish_core::{Command, LayerRef, Value};
use mish_render::{Engine, RenderSettings};

const W: u32 = 96;
const H: u32 = 80;
const SKIN: [f64; 4] = [0.8, 0.6, 0.4, 1.0];

/// Left, top, width and height.
type Piece = ([f64; 4], u32, u32, [f64; 2]);

fn n(v: f64) -> Value {
    Value::Scalar(v)
}

fn add(b: &mut B, at: LayerRef, kind: &str, values: &[(&str, Value)]) {
    let id = b.p().peek_id();
    let mut props = PropGroup::default();
    for (name, v) in values {
        props.insert(&[(*name).to_owned()], Property::new(v.clone()));
    }
    let effect = Effect::new(id, kind);
    b.ap(Command::AddEffect {
        at,
        index: 0,
        effect,
        props,
    });
}

/// These solids in a picture of their own, with the effect on it, and how it lies.
fn see(e: &mut Engine, pieces: &[Piece], kind: &str, values: &[(&str, Value)]) -> Vec<f32> {
    let mut b = B::new();
    b.depth(BitDepth::ThirtyTwo, false, None);
    let inner = b.comp(W, H, [0.0; 3]);
    for (color, w, h, place) in pieces {
        b.solid(inner, *color, *w, *h, *place);
    }
    let c = b.comp(W, H, [0.0; 3]);
    let l = b.layer(c, LayerKind::Comp { item: inner }, [0.0, 0.0]);
    if !kind.is_empty() {
        add(&mut b, l, kind, values);
    }
    let see = RenderSettings {
        transparent: true,
        ..RenderSettings::default()
    };
    render_with(e, b.p(), c, 0, &see).1
}

/// How far a place is from a box, below zero inside it.
fn from_box(p: [f64; 2], b: [f64; 4]) -> f64 {
    let x = (b[0] - p[0]).max(p[0] - b[2]);
    let y = (b[1] - p[1]).max(p[1] - b[3]);
    if x > 0.0 && y > 0.0 {
        x.hypot(y)
    } else {
        x.max(y)
    }
}

#[test]
fn an_edge_moves_by_as_much_as_it_is_told() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let (w, h) = (40.0, 30.0);
    let place = [28.0, 25.0];
    let piece = [(SKIN, w as u32, h as u32, place)];
    for by in [
        -12.0, -7.5, -3.0, -1.0, -0.5, 0.5, 1.0, 2.5, 6.0, 13.0, 21.0,
    ] {
        let px = see(&mut e, &piece, "matte_edge", &[("shift", n(by))]);
        // Inwards the corners stay sharp, outwards they get round.
        let less = f64::min(by, 0.0);
        let inner = [
            place[0] - less,
            place[1] - less,
            place[0] + w + less,
            place[1] + h + less,
        ];
        // Each pass reads between the pixels, which makes a corner a little softer.
        let near = if by.abs() > 9.0 { 2.0 } else { 1.5 };
        let mut worst = 0.0f64;
        for y in 0..H {
            for x in 0..W {
                let far = from_box([f64::from(x) + 0.5, f64::from(y) + 0.5], inner);
                let far = far - f64::max(by, 0.0);
                let got = at(&px, W, x, y);
                let a = f64::from(got[3]);
                // A pixel next to the edge may be partly covered, at a corner by its own corner.
                if far > near {
                    assert!(a < 1e-3, "{by}: {a} at {x} {y}, {far} outside");
                } else if far < -near {
                    assert!(a > 0.999, "{by}: {a} at {x} {y}, {far} inside");
                }
                // The colour goes with it, and no black.
                for i in 0..3 {
                    let want = SKIN[i] * a;
                    worst = worst.max((f64::from(got[i]) - want).abs());
                }
            }
        }
        assert!(worst < 2e-3, "{by}: a colour is off by {worst}");
        // In the middle of a side it is the part of the pixel that is covered.
        let row: f64 = (0..W).map(|x| f64::from(at(&px, W, x, 40)[3])).sum();
        assert!((row - (w + 2.0 * by)).abs() < 0.03, "{by}: {row} wide");
    }
}

/// Somebody whom the lower side of the frame cuts stays whole there, unless it is asked for.
#[test]
fn the_side_of_the_frame_is_no_edge() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let piece = [(SKIN, 40, 50, [28.0, 30.0])];
    let foot = |px: &[f32]| f64::from(at(px, W, 48, H - 1)[3]);
    let top = |px: &[f32]| f64::from(at(px, W, 48, 29)[3]);
    for (sides, whole) in [(1, true), (0, false)] {
        let values = [
            ("shift", n(-4.0)),
            ("softness", n(3.0)),
            ("sides", Value::Enum(sides)),
        ];
        let px = see(&mut e, &piece, "matte_edge", &values);
        assert_eq!(foot(&px) > 0.999, whole, "{}", foot(&px));
        assert!(top(&px) < 1e-3, "{}", top(&px));
    }
}

/// Wider, he comes out of the frame neither below nor beside the place where it cuts him. What
/// ends before the side may go over it.
#[test]
fn nothing_grows_out_where_it_is_cut() {
    let Some(mut e) = common::engine() else {
        return;
    };
    for (low, comes) in [(50, 0.0), (48, 1.0)] {
        let mut b = B::new();
        b.depth(BitDepth::ThirtyTwo, false, None);
        let inner = b.comp(60, 50, [0.0; 3]);
        b.solid(inner, SKIN, 20, 20, [20.0, f64::from(low) - 20.0]);
        let c = b.comp(W, H, [0.0; 3]);
        let l = b.layer(c, LayerKind::Comp { item: inner }, [18.0, 15.0]);
        add(&mut b, l, "matte_edge", &[("shift", n(8.0))]);
        let see = RenderSettings {
            transparent: true,
            ..RenderSettings::default()
        };
        let px = render_with(&mut e, b.p(), c, 0, &see).1;
        // Below him, and below where he is wider now.
        for x in [48, 34] {
            let a = at(&px, W, x, 66)[3];
            assert!((a - comes).abs() < 0.01, "{low}, {x}: {a}");
        }
        assert!(at(&px, W, 48, 40)[3] > 0.999);
    }
}

#[test]
fn a_soft_edge_is_a_bell() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let piece = [(SKIN, 48, 60, [48.0, 10.0])];
    for soft in [3.0, 10.0, 24.0] {
        let values = [("shift", n(0.0)), ("softness", n(soft))];
        let px = see(&mut e, &piece, "matte_edge", &values);
        // The bell, added up from one end.
        let bell = |x: f64| ((-4.5 * (x / soft).powi(2)).exp() - 0.011109).max(0.0);
        let sum = |to: f64| {
            let steps = 4000;
            let wide = (to + soft).max(0.0) / f64::from(steps);
            (0..steps)
                .map(|i| bell((f64::from(i) + 0.5) * wide - soft) * wide)
                .sum::<f64>()
        };
        for x in 20..76 {
            let far = f64::from(x) + 0.5 - 48.0;
            let want = sum(far.clamp(-soft, soft)) / sum(soft);
            let got = at(&px, W, x, 40);
            let a = f64::from(got[3]);
            assert!((a - want).abs() < 0.02, "{soft} at {x}: {a}, not {want}");
            assert!(
                (f64::from(got[0]) - SKIN[0] * a).abs() < 2e-3,
                "{x}: {got:?}"
            );
        }
    }
}

#[test]
fn small_things_go_and_hair_stays() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let white = [1.0, 1.0, 1.0, 1.0];
    let body = (SKIN, 40, 40, [40.0, 38.0]);
    let hair = (SKIN, 1, 30, [60.0, 8.0]);
    let lying = (SKIN, 20, 1, [20.0, 45.0]);
    let specks = [
        (white, 3, 3, [8.0, 8.0]),
        (white, 1, 1, [20.0, 20.0]),
        (white, 2, 4, [84.0, 12.0]),
        ([1.0, 1.0, 1.0, 0.4], 3, 2, [30.0, 25.0]),
    ];
    let clean = [body, hair, lying];
    let all: Vec<Piece> = clean.into_iter().chain(specks).collect();
    let want = see(&mut e, &clean, "", &[]);
    let values = [("specks", n(6.0)), ("holes", n(0.0))];
    let got = see(&mut e, &all, "matte_clean", &values);
    for (i, (g, w)) in got.iter().zip(&want).enumerate() {
        assert!(
            (g - w).abs() < 2e-3,
            "{} {}: {g}, not {w}",
            i / 4 % 96,
            i / 384
        );
    }
    // On something half transparent they leave no hole.
    let mist = ([1.0, 1.0, 1.0, 0.2], W, H, [0.0, 0.0]);
    let px = see(&mut e, &[mist, specks[0]], "matte_clean", &values);
    for (x, y) in [(9, 9), (8, 8), (12, 9)] {
        let a = at(&px, W, x, y)[3];
        // Both ends of the matte are cut off.
        assert!((a - 0.15 / 0.9).abs() < 2e-3, "{x} {y}: {a}");
    }
    // One that is larger stays as it is.
    let values = [("specks", n(2.0)), ("holes", n(0.0))];
    let got = see(&mut e, &all, "matte_clean", &values);
    assert!(at(&got, W, 9, 9)[3] > 0.999 && at(&got, W, 20, 20)[3] < 1e-3);
}

/// A hole gets the colour around it. A large one stays, and so does a thin gap.
#[test]
fn holes_are_filled_with_what_is_around_them() {
    let Some(mut e) = common::engine() else {
        return;
    };
    // The body around holes, one of them half open.
    let grid = [
        (SKIN, 60, 20, [18.0, 10.0]),
        (SKIN, 12, 4, [18.0, 30.0]),
        (SKIN, 44, 4, [34.0, 30.0]),
        ([SKIN[0], SKIN[1], SKIN[2], 0.5], 4, 4, [30.0, 30.0]),
        (SKIN, 20, 3, [18.0, 34.0]),
        (SKIN, 37, 3, [41.0, 34.0]),
        (SKIN, 60, 6, [18.0, 37.0]),
        (SKIN, 20, 20, [18.0, 43.0]),
        (SKIN, 20, 20, [58.0, 43.0]),
        (SKIN, 60, 10, [18.0, 63.0]),
    ];
    let values = [("specks", n(0.0)), ("holes", n(8.0))];
    let px = see(&mut e, &grid, "matte_clean", &values);
    for (x, y) in [(31, 31), (39, 35), (38, 34)] {
        let got = at(&px, W, x, y);
        for i in 0..4 {
            let want = SKIN[i] as f32;
            assert!((got[i] - want).abs() < 0.01, "{x} {y}: {got:?}");
        }
    }
    assert_eq!(at(&px, W, 48, 53)[3], 0.0, "the large one");
    // What is nearly there is there, and what is nearly gone is gone.
    let faint = [
        ([1.0, 0.5, 0.2, 0.04], 40, 40, [0.0, 0.0]),
        ([1.0, 0.5, 0.2, 0.97], 40, 40, [50.0, 30.0]),
    ];
    let px = see(&mut e, &faint, "matte_clean", &[]);
    assert_eq!(at(&px, W, 20, 20)[3], 0.0);
    let full = at(&px, W, 70, 50);
    assert!(
        (full[3] - 1.0).abs() < 1e-3 && (full[1] - 0.5).abs() < 2e-3,
        "{full:?}"
    );
}

/// A round matte keeps its edge while specks go.
#[test]
fn a_round_edge_stays() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let mut draw = |size: f64| {
        let mut b = B::new();
        b.depth(BitDepth::ThirtyTwo, false, None);
        let c = b.comp(W, H, [0.0; 3]);
        let l = b.solid(c, SKIN, W, H, [0.0, 0.0]);
        if size > 0.0 {
            let values = [
                ("specks", n(size)),
                ("holes", n(size)),
                ("clip_black", n(0.0)),
                ("clip_white", n(100.0)),
            ];
            add(&mut b, l, "matte_clean", &values);
        }
        let shape = [
            ("center", Value::Vec2([48.0, 40.0])),
            ("width", n(50.0)),
            ("height", n(50.0)),
            ("blend", Value::Enum(2)),
        ];
        add(&mut b, l, "ellipse", &shape);
        let see = RenderSettings {
            transparent: true,
            ..RenderSettings::default()
        };
        render_with(&mut e, b.p(), c, 0, &see).1
    };
    let want = draw(0.0);
    assert!(at(&want, W, 48, 40)[3] > 0.99 && at(&want, W, 2, 2)[3] < 0.01);
    for size in [3.0, 8.0, 14.0] {
        let got = draw(size);
        let off = got.iter().zip(&want).map(|(g, w)| (g - w).abs());
        let off = off.fold(0.0, f32::max);
        assert!(off < 0.02, "{size}: {off}");
    }
}

/// Moved again when it is soft, an edge is where both ways together lead, and as soft as before.
#[test]
fn a_soft_edge_moves_once_more() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let piece = [(SKIN, 40, 60, [28.0, 10.0])];
    for (first, soft, second) in [
        (-4.0, 6.0, 4.0),
        (-6.0, 5.0, 2.5),
        (3.0, 4.0, -5.0),
        (0.0, 0.0, 3.0),
    ] {
        let one = [("shift", n(first)), ("softness", n(soft))];
        let two = [one[0].clone(), one[1].clone(), ("second_shift", n(second))];
        let before = see(&mut e, &piece, "matte_edge", &one);
        let after = see(&mut e, &piece, "matte_edge", &two);
        let row = |px: &[f32]| (0..W).map(|x| f64::from(at(px, W, x, 40)[3])).sum::<f64>();
        let (was, is) = (row(&before), row(&after));
        assert!(
            (is - was - 2.0 * second).abs() < 0.06,
            "{first} {soft} {second}: {is} wide, was {was}"
        );
        for x in 0..W {
            let got = at(&after, W, x, 40);
            for i in 0..3 {
                let want = SKIN[i] as f32 * got[3];
                assert!((got[i] - want).abs() < 2e-3, "{x}: {got:?}");
            }
        }
    }
}

/// What a key does to its edge is what the effect for edges does after it.
#[test]
fn a_key_moves_its_own_edge() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let green = Value::Color([0.15, 0.65, 0.25, 1.0]);
    // Somebody in front of a cloth, whom the lower side cuts.
    let mut draw = |kind: &str, inside: bool, view: u32, edge: [f64; 2]| {
        let mut b = B::new();
        b.depth(BitDepth::ThirtyTwo, false, None);
        let inner = b.comp(W, H, [0.0; 3]);
        b.solid(inner, [0.15, 0.65, 0.25, 1.0], W, H, [0.0, 0.0]);
        b.solid(inner, [0.8, 0.3, 0.35, 1.0], 40, 50, [28.0, 30.0]);
        let c = b.comp(W, H, [0.0; 3]);
        let l = b.layer(c, LayerKind::Comp { item: inner }, [0.0, 0.0]);
        let mut own = match kind {
            "luma_key" => vec![
                ("channel", Value::Enum(1)),
                ("low", n(50.0)),
                ("low_softness", n(0.0)),
            ],
            "range_key" | "difference_key" => Vec::new(),
            _ => vec![("color", green.clone())],
        };
        let view = ("view", Value::Enum(view));
        let [shift, soft] = edge.map(n);
        if inside {
            own.extend([("shift", shift), ("edge_softness", soft), view]);
        } else {
            add(
                &mut b,
                l,
                "matte_edge",
                &[("shift", shift), ("softness", soft), view],
            );
        }
        add(&mut b, l, kind, &own);
        let see = RenderSettings {
            transparent: true,
            ..RenderSettings::default()
        };
        render_with(&mut e, b.p(), c, 0, &see).1
    };
    for kind in [
        "screen_key",
        "color_key",
        "luma_key",
        "range_key",
        "difference_key",
    ] {
        let plain = draw(kind, true, 0, [0.0, 0.0]);
        for (view, edge) in [
            (0, [-3.0, 0.0]),
            (0, [-2.0, 4.0]),
            (0, [5.0, 2.0]),
            (1, [-2.0, 4.0]),
        ] {
            let got = draw(kind, true, view, edge);
            let want = draw(kind, false, view, edge);
            assert!(got != plain || kind == "difference_key", "{kind}: {edge:?}");
            let off = got.iter().zip(&want).map(|(g, w)| (g - w).abs());
            let off = off.fold(0.0, f32::max);
            assert!(off < 1e-3, "{kind}, view {view}, {edge:?}: {off}");
        }
    }
}
