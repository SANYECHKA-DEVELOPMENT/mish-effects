// SPDX-License-Identifier: GPL-3.0-only
//! Keys and effects on channels against their formulas, worked out here a second time, in projects that keep what a
//! screen gets and in those that count light.

mod common;

use common::{B, at, close, render_with};
use mish_color::{linear_to_srgb, srgb_to_linear};
use mish_core::effect::Effect;
use mish_core::layer::{LayerKind, Switch};
use mish_core::project::BitDepth;
use mish_core::property::{PropGroup, Property};
use mish_core::{Command, LayerRef, Value};
use mish_render::{Engine, RenderSettings};

type Rgb = [f64; 3];
type Own<'a> = &'a [(&'a str, Value)];

/// Paper, skin, hair, a yellow and a red cloth, greys, and what is much like a screen.
const COLORS: [[f64; 4]; 12] = [
    [0.95, 0.95, 0.9, 1.0],
    [0.85, 0.65, 0.55, 1.0],
    [0.25, 0.17, 0.1, 0.5],
    [0.9, 0.8, 0.1, 1.0],
    [0.8, 0.1, 0.1, 1.0],
    [0.5, 0.5, 0.5, 0.8],
    [0.0, 0.0, 0.0, 1.0],
    [0.15, 0.65, 0.25, 1.0],
    [0.2, 0.6, 0.3, 0.4],
    [0.3, 0.8, 0.35, 1.0],
    [0.4, 0.55, 0.45, 1.0],
    [0.1, 0.2, 0.75, 1.0],
];
const GREEN: Rgb = [0.15, 0.65, 0.25];
const BLUE: Rgb = [0.1, 0.25, 0.8];
const RED: Rgb = [0.7, 0.1, 0.2];

fn add(b: &mut B, at: LayerRef, kind: &str, values: Own<'_>) {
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

fn n(v: f64) -> Value {
    Value::Scalar(v)
}

/// A colour that a screen shows as this one, as a project of either kind has it.
fn own(c: Rgb, linear: bool) -> Rgb {
    if linear { c.map(srgb_to_linear) } else { c }
}

fn paint([r, g, b]: Rgb) -> Value {
    Value::Color([r, g, b, 1.0])
}

fn see(e: &mut Engine, b: &B, c: mish_core::Id) -> [f32; 4] {
    let see = RenderSettings {
        transparent: true,
        ..RenderSettings::default()
    };
    let (w, px) = render_with(e, b.p(), c, 0, &see);
    at(&px, w, 4, 4)
}

/// The effect on every colour. `want` gets and
/// gives colours as a screen has them, not multiplied by alpha.
fn check<'a>(
    kind: &str,
    values: impl Fn() -> Vec<(&'a str, Value)>,
    want: impl Fn([f64; 4]) -> [f64; 4],
) {
    let Some(mut e) = common::engine() else {
        return;
    };
    for linear in [false, true] {
        for color in COLORS {
            let mut b = B::new();
            b.depth(BitDepth::ThirtyTwo, linear, None);
            let c = b.comp(8, 8, [0.0; 3]);
            let l = b.solid(c, color, 8, 8, [0.0, 0.0]);
            add(&mut b, l, kind, &values());
            let got = see(&mut e, &b, c);
            let [r, g, b, a] = want(color);
            let [r, g, b] = own([r, g, b], linear).map(|v| (v * a) as f32);
            let want = [r, g, b, a as f32];
            assert!(
                close(got, want, 2e-3),
                "{kind}, linear {linear}, {color:?}: {got:?}, not {want:?}"
            );
        }
    }
}

/// What a key makes of the part that it keeps: the pixel with less alpha, or a grey.
fn kept([r, g, b, a]: [f64; 4], part: f64, matte: bool) -> [f64; 4] {
    if matte {
        [part, part, part, a]
    } else {
        [r, g, b, a * part]
    }
}

fn rgb([r, g, b, _]: [f64; 4]) -> Rgb {
    [r, g, b]
}

fn light(c: Rgb) -> f64 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

/// The strongest channel of a screen, and how much more there is of it in `c` than of the others.
fn excess(c: Rgb, screen: Rgb, protect: f64) -> (usize, f64) {
    let mut k = 0;
    for i in 1..3 {
        if screen[i] > screen[k] {
            k = i;
        }
    }
    let (a, b) = (c[(k + 1) % 3], c[(k + 2) % 3]);
    (k, c[k] - (a.min(b) * (1.0 - protect) + a.max(b) * protect))
}

#[test]
fn a_screen_key_takes_the_light_of_the_screen_away() {
    for (screen, protect, gain, black, white, matte) in [
        (GREEN, 100.0, 100.0, 0.0, 100.0, false),
        (GREEN, 40.0, 130.0, 10.0, 80.0, false),
        (BLUE, 100.0, 60.0, 0.0, 90.0, false),
        (RED, 0.0, 100.0, 30.0, 30.0, false),
        (GREEN, 100.0, 110.0, 5.0, 95.0, true),
    ] {
        let values = || {
            vec![
                ("color", paint(screen)),
                ("protect", n(protect)),
                ("gain", n(gain)),
                ("clip_black", n(black)),
                ("clip_white", n(white)),
                ("view", Value::Enum(matte.into())),
            ]
        };
        check("screen_key", values, |c| {
            let (v, s) = (rgb(c).map(srgb_to_linear), screen.map(srgb_to_linear));
            let of = |c| excess(c, s, protect / 100.0).1;
            let part = (of(v) / of(s)).clamp(0.0, 1.0);
            let all = 1.0 - (part * gain / 100.0).min(1.0);
            let wide = f64::max((white - black) / 100.0, 1e-3);
            let alpha = ((all - black / 100.0) / wide).clamp(0.0, 1.0);
            if matte {
                return kept(c, alpha, true);
            }
            let own =
                [0, 1, 2].map(|i| (v[i] - s[i] * part).max(0.0) / (1.0 - part).max(1.0 / 64.0));
            let [r, g, b] = own.map(linear_to_srgb);
            [r, g, b, c[3] * alpha]
        });
    }
}

/// Hair, glass and smoke in front of a screen, mixed as a camera does it: as light. What comes
/// out is what was there without the screen.
#[test]
fn what_is_half_transparent_has_no_edge_of_the_screen() {
    let Some(mut e) = common::engine() else {
        return;
    };
    // The colour, and how far it may be off in light. A grey stands out nowhere and is exact; a
    // brown or a red has less green than the others, and that hides a little of the screen.
    let subjects = [
        ([0.9, 0.9, 0.9], 2e-3),
        ([0.3, 0.3, 0.3], 2e-3),
        ([0.05, 0.05, 0.05], 2e-3),
        ([0.3, 0.2, 0.12], 0.08),
        ([0.75, 0.6, 0.35], 0.35),
    ];
    for screen in [GREEN, BLUE] {
        for (color, off) in subjects {
            for part in [0.0, 0.1, 0.35, 0.5, 0.8, 1.0] {
                let (f, s) = (color.map(srgb_to_linear), screen.map(srgb_to_linear));
                let mixed = [0, 1, 2].map(|i| f[i] * part + s[i] * (1.0 - part));
                let mut b = B::new();
                b.depth(BitDepth::ThirtyTwo, true, None);
                let c = b.comp(8, 8, [0.0; 3]);
                // The solid's own colour is as a screen has it.
                let [r, g, bl] = mixed.map(linear_to_srgb);
                let l = b.solid(c, [r, g, bl, 1.0], 8, 8, [0.0, 0.0]);
                add(&mut b, l, "screen_key", &[("color", paint(screen))]);
                let got = see(&mut e, &b, c).map(f64::from);
                let want = [f[0] * part, f[1] * part, f[2] * part, part];
                for (g, w) in got.iter().zip(want) {
                    assert!(
                        (g - w).abs() < off,
                        "{color:?} {part}: {got:?}, not {want:?}"
                    );
                }
                // And never a trace of the screen's own colour.
                let more = excess([got[0], got[1], got[2]], s, 1.0).1;
                assert!(more < 2e-3, "{color:?} {part}: {got:?}");
            }
        }
    }
}

/// Soft edges of colours that hide the green mixed into them: against the subject as it was
/// before there was a screen behind it.
#[test]
fn colours_without_green_have_clean_edges() {
    let Some(mut e) = common::engine() else {
        return;
    };
    const SIZE: u32 = 60;
    for color in [
        [0.8, 0.12, 0.1, 1.0],
        [0.85, 0.65, 0.55, 1.0],
        [0.9, 0.8, 0.1, 1.0],
        [0.3, 0.2, 0.12, 1.0],
        [0.2, 0.25, 0.8, 1.0],
    ] {
        // The subject alone, and before a screen with a key.
        let mut see = |edge: Option<f64>| {
            let mut b = B::new();
            b.depth(BitDepth::ThirtyTwo, true, None);
            let inner = b.comp(SIZE, SIZE, [0.0; 3]);
            if edge.is_some() {
                b.solid(
                    inner,
                    [GREEN[0], GREEN[1], GREEN[2], 1.0],
                    SIZE,
                    SIZE,
                    [0.0; 2],
                );
            }
            let l = b.solid(inner, color, 24, 30, [18.0, 15.0]);
            add(&mut b, l, "gaussian_blur", &[("radius", n(1.5))]);
            let c = b.comp(SIZE, SIZE, [0.0; 3]);
            let l = b.layer(c, LayerKind::Comp { item: inner }, [0.0, 0.0]);
            if let Some(edge) = edge {
                let values = [("color", paint(GREEN)), ("edge", n(edge))];
                add(&mut b, l, "screen_key", &values);
            }
            let see = RenderSettings {
                transparent: true,
                ..RenderSettings::default()
            };
            render_with(&mut e, b.p(), c, 0, &see).1
        };
        let want = see(None);
        let mut off = |edge| {
            let got = see(Some(edge));
            let all = got.iter().zip(&want).map(|(g, w)| (g - w).abs());
            all.fold(0.0, f32::max)
        };
        let (alone, edges) = (off(0.0), off(4.0));
        println!("{color:?}: {alone:.3} each pixel for itself, {edges:.3} with its neighbours");
        assert!(edges < 0.06, "{color:?}: {edges}");
        assert!(edges <= alone + 1e-3, "{color:?}: {edges}, {alone}");
    }
}

#[test]
fn a_colour_key_takes_away_what_is_like_it() {
    for (color, tolerance, softness, invert, matte) in [
        (GREEN, 10.0, 10.0, false, false),
        ([0.8, 0.5, 0.5], 20.0, 30.0, true, false),
        (GREEN, 15.0, 0.0, false, true),
    ] {
        let values = || {
            vec![
                ("color", paint(color)),
                ("tolerance", n(tolerance)),
                ("softness", n(softness)),
                ("invert", Value::Enum(invert.into())),
                ("view", Value::Enum(matte.into())),
            ]
        };
        check("color_key", values, |c| {
            let sum: f64 = rgb(c).iter().zip(color).map(|(a, b)| (a - b).powi(2)).sum();
            let far = (sum / 3.0).sqrt();
            let part = ((far * 100.0 - tolerance) / f64::max(softness, 0.01)).clamp(0.0, 1.0);
            kept(c, if invert { 1.0 - part } else { part }, matte)
        });
    }
}

#[test]
fn a_brightness_key_keeps_what_lies_between() {
    for (channel, low, below, high, above, invert, matte) in [
        (0, 30.0, 20.0, 70.0, 25.0, false, false),
        (1, 20.0, 10.0, 100.0, 10.0, true, false),
        (2, 60.0, 0.0, 70.0, 50.0, false, true),
        (3, 0.0, 10.0, 20.0, 10.0, false, false),
        (4, 40.0, 30.0, 90.0, 20.0, false, false),
    ] {
        let values = || {
            vec![
                ("channel", Value::Enum(channel)),
                ("low", n(low)),
                ("low_softness", n(below)),
                ("high", n(high)),
                ("high_softness", n(above)),
                ("invert", Value::Enum(invert.into())),
                ("view", Value::Enum(matte.into())),
            ]
        };
        check("luma_key", values, |c| {
            let x = 100.0
                * match channel {
                    0 => light(rgb(c)),
                    i => c[i as usize - 1],
                };
            let part = if x < low {
                1.0 - (low - x) / f64::max(below, 0.01)
            } else if x > high {
                1.0 - (x - high) / f64::max(above, 0.01)
            } else {
                1.0
            };
            let part = part.max(0.0);
            kept(c, if invert { 1.0 - part } else { part }, matte)
        });
    }
}

#[test]
fn a_range_key_takes_away_hues() {
    for (hue, wide, grey, dark, softness, invert) in [
        (120.0, 80.0, [25.0, 100.0], [10.0, 100.0], 10.0, false),
        // Reds lie on both sides of nought.
        (-355.0, 50.0, [0.0, 80.0], [30.0, 88.0], 20.0, true),
        (720.0 + 230.0, 360.0, [30.0, 60.0], [0.0, 100.0], 0.0, false),
    ] {
        let values = || {
            vec![
                ("hue", n(hue)),
                ("hue_width", n(wide)),
                ("saturation_low", n(grey[0])),
                ("saturation_high", n(grey[1])),
                ("brightness_low", n(dark[0])),
                ("brightness_high", n(dark[1])),
                ("softness", n(softness)),
                ("invert", Value::Enum(invert.into())),
            ]
        };
        check("range_key", values, |c| {
            let v = rgb(c);
            let high = v.into_iter().fold(0.0, f64::max);
            let span = high - v.into_iter().fold(1.0, f64::min);
            // The hue by its angle around the axis of the greys, in sixths.
            let own = if span == 0.0 {
                0.0
            } else if high == v[0] {
                60.0 * (v[1] - v[2]) / span
            } else if high == v[1] {
                120.0 + 60.0 * (v[2] - v[0]) / span
            } else {
                240.0 + 60.0 * (v[0] - v[1]) / span
            };
            let turn = (own - hue).rem_euclid(360.0);
            let soft = f64::max(softness, 0.01);
            let beyond = |past: f64, soft: f64| 1.0 - (past / soft).clamp(0.0, 1.0);
            let out = |x: f64, [low, high]: [f64; 2]| beyond((low - x).max(x - high), soft);
            let strong = if high == 0.0 { 0.0 } else { span / high };
            let part = beyond(turn.min(360.0 - turn) - wide / 2.0, soft * 1.8)
                .min(out(strong * 100.0, grey))
                .min(out(high * 100.0, dark));
            kept(c, if invert { part } else { 1.0 - part }, false)
        });
    }
}

#[test]
fn a_difference_key_keeps_what_was_not_there() {
    let Some(mut e) = common::engine() else {
        return;
    };
    // The empty place, what it is there now, and how much of that is kept.
    let wall = [0.4, 0.5, 0.6];
    for (now, under, part) in [
        ([0.4, 0.5, 0.6], 1.0, 0.0),
        ([0.41, 0.5, 0.59], 1.0, 0.0),
        ([0.6, 0.7, 0.8], 1.0, 0.5),
        ([0.9, 0.9, 0.1], 1.0, 1.0),
        // Half of the place was never seen.
        ([0.4, 0.5, 0.6], 0.8, 0.5),
        ([0.4, 0.5, 0.6], 0.0, 1.0),
    ] {
        for linear in [false, true] {
            let mut b = B::new();
            b.depth(BitDepth::ThirtyTwo, linear, None);
            let c = b.comp(8, 8, [0.0; 3]);
            let empty = b.solid(c, [wall[0], wall[1], wall[2], under], 8, 8, [0.0, 0.0]);
            b.ap(Command::SetSwitch {
                at: empty,
                switch: Switch::Visible,
                on: false,
            });
            let l = b.solid(c, [now[0], now[1], now[2], 1.0], 8, 8, [0.0, 0.0]);
            let values = [
                ("map", Value::Layer(Some(empty.layer))),
                ("tolerance", n(10.0)),
                ("softness", n(20.0)),
            ];
            add(&mut b, l, "difference_key", &values);
            let got = see(&mut e, &b, c);
            let [r, g, bl] = own(now, linear).map(|v| (v * part) as f32);
            let want = [r, g, bl, part as f32];
            assert!(close(got, want, 3e-3), "{now:?}: {got:?}, not {want:?}");
        }
    }
    // Without another layer all is kept.
    check("difference_key", Vec::new, |c| c);
}

#[test]
fn spill_is_taken_off_and_the_brightness_stays() {
    let white = [1.0; 3];
    for (screen, amount, protect, keep, tint) in [
        (GREEN, 100.0, 50.0, true, white),
        (GREEN, 70.0, 100.0, false, white),
        (BLUE, 100.0, 0.0, false, white),
        (BLUE, 50.0, 50.0, true, white),
        (RED, 100.0, 100.0, true, white),
        // More than stands out, and light of another colour in its place.
        (GREEN, 160.0, 80.0, true, white),
        (GREEN, 200.0, 100.0, true, [0.9, 0.5, 0.3]),
    ] {
        let values = || {
            vec![
                ("color", paint(screen)),
                ("amount", n(amount)),
                ("protect", n(protect)),
                ("keep_light", Value::Enum(keep.into())),
                ("tint", paint(tint)),
            ]
        };
        check("spill", values, |c| {
            let v = rgb(c).map(srgb_to_linear);
            let (k, more) = excess(v, screen.map(srgb_to_linear), protect / 100.0);
            let mut out = v;
            out[k] -= more.max(0.0) * amount / 100.0;
            if keep {
                let lost = light(v) - light(out);
                let tint = tint.map(srgb_to_linear);
                out = [0, 1, 2].map(|i| out[i] + lost * tint[i]);
                if tint == white {
                    assert!((light(out) - light(v)).abs() < 1e-9);
                }
            }
            let [r, g, b] = out.map(linear_to_srgb);
            [r, g, b, c[3]]
        });
    }
}

/// The five that a pixel can say: its channels, how opaque it is and how light it looks.
fn said(c: [f64; 4], kind: u32) -> f64 {
    match kind {
        4 => light(rgb(c)),
        i => c[i as usize],
    }
}

#[test]
fn channels_come_from_where_they_should() {
    for from in [[1, 2, 0, 3], [3, 4, 10, 0], [11, 0, 0, 10], [4, 4, 4, 4]] {
        let values = || {
            let all = ["red", "green", "blue", "alpha"].into_iter().zip(from);
            all.map(|(n, v)| (n, Value::Enum(v))).collect()
        };
        check("channels", values, |c| {
            from.map(|k| match k {
                10 => 1.0,
                11 => 0.0,
                k => said(c, k),
            })
        });
    }
    // From another layer that is smaller: beside it there is nothing.
    let Some(mut e) = common::engine() else {
        return;
    };
    let other = [0.2, 0.4, 0.8, 0.5];
    for linear in [false, true] {
        for (place, far) in [(0, false), (1, false), (1, true)] {
            let mut b = B::new();
            b.depth(BitDepth::ThirtyTwo, linear, None);
            let c = b.comp(8, 8, [0.0; 3]);
            let at = if far { [6.0, 0.0] } else { [0.0, 0.0] };
            let small = b.solid(c, other, 6, 8, at);
            b.ap(Command::SetSwitch {
                at: small,
                switch: Switch::Visible,
                on: false,
            });
            let l = b.solid(c, [0.9, 0.6, 0.3, 1.0], 8, 8, [0.0, 0.0]);
            let values = [
                ("red", Value::Enum(7)),
                ("green", Value::Enum(0)),
                ("blue", Value::Enum(9)),
                ("alpha", Value::Enum(8)),
                ("map", Value::Layer(Some(small.layer))),
                ("place", Value::Enum(place)),
            ];
            add(&mut b, l, "channels", &values);
            let got = see(&mut e, &b, c);
            let want = if far {
                [0.0; 4]
            } else {
                let [r, g, b] = own([other[2], 0.9, light(rgb(other))], linear);
                [r, g, b, 1.0].map(|v| (v * other[3]) as f32)
            };
            assert!(close(got, want, 2e-3), "{place} {far}: {got:?}, {want:?}");
        }
    }
}

/// Hue in turns, how strong and how light a colour is, by the books.
fn told(c: Rgb, space: u32) -> Rgb {
    let [r, g, b] = c;
    let (high, low) = (r.max(g).max(b), r.min(g).min(b));
    let span = high - low;
    let hue = if span < 1e-4 {
        0.0
    } else if high == r {
        ((g - b) / span).rem_euclid(6.0) / 6.0
    } else if high == g {
        ((b - r) / span + 2.0) / 6.0
    } else {
        ((r - g) / span + 4.0) / 6.0
    };
    let part = |v: f64, of: f64| if of > 0.0 { v / of } else { 0.0 };
    match space {
        0 => {
            let middle = (high + low) / 2.0;
            let room = 1.0 - (2.0 * middle - 1.0).abs();
            [hue, part(span, room), middle]
        }
        1 => [hue, part(span, high), high],
        _ => {
            let y = light(c);
            [y, (b - y) / 1.8556 + 0.5, (r - y) / 1.5748 + 0.5]
        }
    }
}

#[test]
fn channels_become_hue_and_brightness_and_come_back() {
    for space in 0..3 {
        let value = Value::Enum(space);
        check(
            "channel_space",
            || vec![("space", value.clone())],
            |c| {
                let [x, y, z] = told(rgb(c), space);
                [x, y, z, c[3]]
            },
        );
    }
    // Twice, the second time back: the same colour.
    let Some(mut e) = common::engine() else {
        return;
    };
    for linear in [false, true] {
        for (space, color) in (0..3).flat_map(|s| COLORS.map(|c| (s, c))) {
            let mut b = B::new();
            b.depth(BitDepth::ThirtyTwo, linear, None);
            let c = b.comp(8, 8, [0.0; 3]);
            let l = b.solid(c, color, 8, 8, [0.0, 0.0]);
            for back in [1, 0] {
                let values = [("space", Value::Enum(space)), ("back", Value::Enum(back))];
                add(&mut b, l, "channel_space", &values);
            }
            let got = see(&mut e, &b, c);
            let a = color[3];
            let [r, g, b] = own(rgb(color), linear).map(|v| (v * a) as f32);
            let want = [r, g, b, a as f32];
            assert!(
                close(got, want, 1e-3),
                "{space}, {color:?}: {got:?}, not {want:?}"
            );
        }
    }
}

#[test]
fn an_inversion_turns_channels_around() {
    for (channel, amount) in [
        (0, 100.0),
        (1, 100.0),
        (3, 40.0),
        (4, 100.0),
        (4, 25.0),
        (5, 100.0),
    ] {
        let values = || vec![("channel", Value::Enum(channel)), ("amount", n(amount))];
        check("invert", values, |c| {
            let high = c[0].max(c[1]).max(c[2]);
            let low = c[0].min(c[1]).min(c[2]);
            [0, 1, 2, 3].map(|i| {
                let turned = match channel {
                    0 => i < 3,
                    5 => false,
                    k => i + 1 == k as usize,
                };
                let to = if turned {
                    1.0 - c[i]
                } else if channel == 5 && i < 3 {
                    c[i] + 1.0 - high - low
                } else {
                    c[i]
                };
                c[i] + (to - c[i]) * amount / 100.0
            })
        });
    }
}

#[test]
fn a_matte_comes_from_a_layer_or_the_colours() {
    for (channel, invert, keep) in [
        (0, true, false),
        (1, false, true),
        (1, true, false),
        (3, false, false),
        (4, false, true),
    ] {
        let values = || {
            vec![
                ("channel", Value::Enum(channel)),
                ("invert", Value::Enum(invert.into())),
                ("keep_own", Value::Enum(keep.into())),
            ]
        };
        check("layer_matte", values, |c| {
            let v = match channel {
                0 => c[3],
                1 => light(rgb(c)) * c[3],
                k => c[k as usize - 2] * c[3],
            };
            let v = if invert { 1.0 - v } else { v };
            [c[0], c[1], c[2], if keep { c[3] * v } else { v }]
        });
    }
    let Some(mut e) = common::engine() else {
        return;
    };
    for (other, at, invert, part) in [
        ([1.0, 1.0, 1.0, 0.3], 0.0, false, 0.3),
        ([1.0, 1.0, 1.0, 0.3], 6.0, false, 0.0),
        ([1.0, 1.0, 1.0, 0.3], 6.0, true, 1.0),
    ] {
        let mut b = B::new();
        b.depth(BitDepth::ThirtyTwo, false, None);
        let c = b.comp(8, 8, [0.0; 3]);
        let matte = b.solid(c, other, 6, 8, [at, 0.0]);
        b.ap(Command::SetSwitch {
            at: matte,
            switch: Switch::Visible,
            on: false,
        });
        let l = b.solid(c, [0.9, 0.6, 0.3, 1.0], 8, 8, [0.0, 0.0]);
        let values = [
            ("map", Value::Layer(Some(matte.layer))),
            ("place", Value::Enum(1)),
            ("invert", Value::Enum(invert.into())),
        ];
        add(&mut b, l, "layer_matte", &values);
        let got = see(&mut e, &b, c);
        let want = [0.9, 0.6, 0.3, 1.0].map(|v: f64| (v * part) as f32);
        assert!(close(got, want, 2e-3), "{at} {invert}: {got:?}, {want:?}");
    }
}

/// Over black it is the picture that it was, and what was black is gone.
#[test]
fn black_goes_and_the_light_stays() {
    let Some(mut e) = common::engine() else {
        return;
    };
    for linear in [false, true] {
        for color in COLORS.into_iter().chain([[2.5, 0.4, 0.1, 1.0]]) {
            for black in [0.0, 15.0] {
                let mut b = B::new();
                b.depth(BitDepth::ThirtyTwo, linear, None);
                let c = b.comp(8, 8, [0.0; 3]);
                let l = b.solid(c, color, 8, 8, [0.0, 0.0]);
                add(&mut b, l, "unmult", &[("black", n(black))]);
                let got = see(&mut e, &b, c);
                let there = own(rgb(color), linear).map(|v| v * color[3]);
                let most = there.into_iter().fold(0.0, f64::max);
                let shown = if linear { linear_to_srgb(most) } else { most };
                let left = if most > 0.0 {
                    ((shown * 100.0 - black) / (shown * (100.0 - black))).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let want = [there[0], there[1], there[2], most.min(1.0)].map(|v| (v * left) as f32);
                assert!(
                    close(got, want, 3e-3),
                    "{color:?} {black}: {got:?}, {want:?}"
                );
            }
        }
    }
}
