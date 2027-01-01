// SPDX-License-Identifier: GPL-3.0-only
//! The short effects on colours against their formulas, worked out here a second time, in projects
//! that keep what a screen gets and in those that count light.

mod common;

use common::{B, at, close, render_with};
use mish_color::srgb_to_linear;
use mish_core::effect::Effect;
use mish_core::project::BitDepth;
use mish_core::property::{PropGroup, Property};
use mish_core::{Command, Value};
use mish_render::{Engine, RenderSettings};

type Rgb = [f64; 3];

const COLORS: [[f64; 4]; 10] = [
    [0.2, 0.6, 0.9, 1.0],
    [0.9, 0.3, 0.1, 0.5],
    [0.05, 0.04, 0.02, 1.0],
    [1.0, 1.0, 1.0, 0.25],
    [0.0, 0.0, 0.0, 1.0],
    [0.5, 0.5, 0.5, 0.8],
    [0.3, 0.8, 0.35, 1.0],
    [0.7, 0.1, 0.8, 1.0],
    [0.95, 0.85, 0.7, 1.0],
    [0.3, 0.9, 0.85, 1.0],
];

/// The effect on every colour, in both kinds of projects. `want` gets and gives colours as a
/// screen has them, and alpha.
fn check(e: &mut Engine, kind: &str, values: &[(&str, Value)], want: impl Fn(Rgb, f64) -> Rgb) {
    for linear in [false, true] {
        let mut b = B::new();
        b.depth(BitDepth::ThirtyTwo, linear, None);
        let c = b.comp(8 * COLORS.len() as u32, 8, [0.0; 3]);
        for (i, color) in COLORS.into_iter().enumerate() {
            let l = b.solid(c, color, 8, 8, [8.0 * i as f64, 0.0]);
            let id = b.p().peek_id();
            let mut props = PropGroup::default();
            for (name, v) in values {
                props.insert(&[(*name).to_owned()], Property::new(v.clone()));
            }
            b.ap(Command::AddEffect {
                at: l,
                index: 0,
                effect: Effect::new(id, kind),
                props,
            });
        }
        let see = RenderSettings {
            transparent: true,
            ..RenderSettings::default()
        };
        let (w, px) = render_with(e, b.p(), c, 0, &see);
        for (i, [r, g, b, a]) in COLORS.into_iter().enumerate() {
            let mut rgb = want([r, g, b], a);
            if linear {
                rgb = rgb.map(|v| srgb_to_linear(v.abs()).copysign(v));
            }
            let [x, y, z] = rgb.map(|v| (v * a) as f32);
            let want = [x, y, z, a as f32];
            let got = at(&px, w, 8 * i as u32 + 4, 4);
            assert!(
                close(got, want, 2e-3),
                "{kind}, linear {linear}, {:?}: {got:?}, not {want:?}",
                COLORS[i]
            );
        }
    }
}

fn n(v: f64) -> Value {
    Value::Scalar(v)
}

fn color([r, g, b]: Rgb) -> Value {
    Value::Color([r, g, b, 1.0])
}

fn light(c: Rgb) -> f64 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}

/// The largest, the middle and the smallest.
fn sorted(c: Rgb) -> Rgb {
    let mut c = c;
    c.sort_by(|a, b| b.total_cmp(a));
    c
}

/// The hue as most programs count it: even steps between the six colours.
fn even_hue(c: Rgb) -> f64 {
    let [high, _, low] = sorted(c);
    let span = high - low;
    if span == 0.0 {
        0.0
    } else if high == c[0] {
        (60.0 * (c[1] - c[2]) / span).rem_euclid(360.0)
    } else if high == c[1] {
        120.0 + 60.0 * (c[2] - c[0]) / span
    } else {
        240.0 + 60.0 * (c[0] - c[1]) / span
    }
}

/// A colour of this hue, strength and lightness.
fn hsl(h: f64, s: f64, l: f64) -> Rgb {
    let a = s * l.min(1.0 - l);
    [0.0, 8.0, 4.0].map(|n| {
        let k = (n + h / 30.0).rem_euclid(12.0);
        l - a * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
    })
}

fn strength(c: Rgb) -> f64 {
    let [high, _, low] = sorted(c);
    let room = 1.0 - (high + low - 1.0).abs();
    if room <= 0.0 {
        0.0
    } else {
        (high - low) / room
    }
}

fn middle(c: Rgb) -> f64 {
    let [high, _, low] = sorted(c);
    (high + low) / 2.0
}

#[test]
fn brightness_and_contrast() {
    let Some(mut e) = common::engine() else {
        return;
    };
    for (b, c) in [(40.0, 0.0), (-30.0, 50.0), (0.0, -60.0), (100.0, 100.0)] {
        let values = [("brightness", n(b)), ("contrast", n(c))];
        check(&mut e, "brightness_contrast", &values, |v, _| {
            v.map(|v| {
                let v = v.powf(0.25f64.powf(b / 100.0));
                if c <= 0.0 {
                    return v + (0.5 - v) * -c / 100.0;
                }
                let e = 4f64.powf(c / 100.0);
                let half = |v: f64| (2.0 * v).powf(e) / 2.0;
                if v < 0.5 {
                    half(v)
                } else {
                    1.0 - half(1.0 - v)
                }
            })
        });
    }
    for (c, steep) in [(50.0, 2.0), (-50.0, 0.5)] {
        let values = [
            ("brightness", n(10.0)),
            ("contrast", n(c)),
            ("plain", Value::Enum(1)),
        ];
        let want = |v: Rgb, _| v.map(|v| (v - 0.4) * steep + 0.5);
        check(&mut e, "brightness_contrast", &values, want);
    }
}

#[test]
fn channels_are_mixed() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let rows = [
        [50.0, 30.0, -20.0, 10.0],
        [0.0, 80.0, 40.0, -5.0],
        [-60.0, 0.0, 150.0, 0.0],
    ];
    let names = [
        ["red_red", "red_green", "red_blue", "red_more"],
        ["green_red", "green_green", "green_blue", "green_more"],
        ["blue_red", "blue_green", "blue_blue", "blue_more"],
    ];
    let mut values = Vec::new();
    for (names, row) in names.iter().zip(rows) {
        values.extend(names.iter().zip(row).map(|(name, v)| (*name, n(v))));
    }
    let row = |[a, b, c, d]: [f64; 4], v: Rgb| (a * v[0] + b * v[1] + c * v[2] + d) / 100.0;
    check(&mut e, "channel_mixer", &values, |v, _| {
        rows.map(|r| row(r, v))
    });
    values.push(("one", Value::Enum(1)));
    check(&mut e, "channel_mixer", &values, |v, _| {
        [row(rows[0], v); 3]
    });
}

#[test]
fn gamma_pedestal_and_gain() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let values = [
        ("gamma", n(2.0)),
        ("pedestal", n(10.0)),
        ("gain", n(0.9)),
        ("red_gamma", n(0.5)),
        ("green_pedestal", n(-20.0)),
        ("blue_gain", n(1.5)),
    ];
    check(&mut e, "gamma_gain", &values, |v, _| {
        let [r, g, b] = v.map(|v| (0.1 + v.sqrt() * 0.9) * 0.9);
        [r * r, g * 1.2 - 0.2, b * 1.5]
    });
}

#[test]
fn vibrance_is_for_dull_colours() {
    let Some(mut e) = common::engine() else {
        return;
    };
    for (vibrance, saturation) in [(100.0, 0.0), (-70.0, 20.0), (30.0, -100.0)] {
        let values = [("vibrance", n(vibrance)), ("saturation", n(saturation))];
        check(&mut e, "vibrance", &values, |v, _| {
            let [high, _, low] = sorted(v);
            let dull = if high == 0.0 { 1.0 } else { low / high };
            let mut by = vibrance / 100.0 * dull;
            // Half as much from 9 to 39 degrees, and as much as elsewhere 30 degrees beyond.
            let from = ((even_hue(v) - 24.0 + 180.0).rem_euclid(360.0) - 180.0).abs();
            if vibrance > 0.0 {
                by *= 1.0 - 0.5 * ((45.0 - from) / 30.0).clamp(0.0, 1.0);
            }
            mix([light(v); 3], v, (1.0 + by) * (1.0 + saturation / 100.0))
        });
    }
}

#[test]
fn greys_go_by_the_hue() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let weights = [10.0, 90.0, 50.0, -20.0, 130.0, 70.0];
    let names = ["reds", "yellows", "greens", "cyans", "blues", "magentas"];
    let values: Vec<_> = names.into_iter().zip(weights.map(n)).collect();
    // Straight between the six colours that the circle has.
    let grey = |v: Rgb| {
        let [high, _, low] = sorted(v);
        let h = even_hue(v) / 60.0;
        let (i, t) = (h.floor() as usize % 6, h.fract());
        let own = weights[i] + (weights[(i + 1) % 6] - weights[i]) * t;
        low + (high - low) * own / 100.0
    };
    check(&mut e, "black_white", &values, |v, _| [grey(v); 3]);
    let tone = [0.8, 0.5, 0.2];
    let mut toned = values.clone();
    toned.extend([("toned", Value::Enum(1)), ("tone", color(tone))]);
    check(&mut e, "black_white", &toned, |v, _| {
        let (g, own) = (grey(v), light(tone));
        if g < own {
            tone.map(|c| c * g / own)
        } else {
            mix(tone, [1.0; 3], (g - own) / (1.0 - own))
        }
    });
}

/// How near a colour is, by each of the three ways.
fn near(v: Rgb, wanted: Rgb, by: u32, tolerance: f64, softness: f64) -> f64 {
    let length = |c: Rgb| (c.iter().map(|c| c * c).sum::<f64>() / 3.0).sqrt();
    let far = match by {
        0 => length([0, 1, 2].map(|i| v[i] - wanted[i])),
        1 if sorted(v)[0] == sorted(v)[2] => 1.0,
        1 => {
            let turn = (even_hue(v) - even_hue(wanted)).rem_euclid(360.0);
            turn.min(360.0 - turn) / 180.0
        }
        _ => length([0, 1, 2].map(|i| (v[i] - light(v)) - (wanted[i] - light(wanted)))),
    };
    (1.0 - (far - tolerance) / softness).clamp(0.0, 1.0)
}

const WANTED: Rgb = [0.3, 0.75, 0.4];

fn chosen(by: u32) -> Vec<(&'static str, Value)> {
    vec![
        ("color", color(WANTED)),
        ("by", Value::Enum(by)),
        ("tolerance", n(12.0)),
        ("softness", n(30.0)),
    ]
}

#[test]
fn one_colour_is_left_or_shown() {
    let Some(mut e) = common::engine() else {
        return;
    };
    for by in 0..3 {
        let part = |v| near(v, WANTED, by, 0.12, 0.3);
        let mut values = chosen(by);
        values.push(("amount", n(75.0)));
        check(&mut e, "leave_color", &values, |v, _| {
            mix(v, [light(v); 3], (1.0 - part(v)) * 0.75)
        });
        let mut values = chosen(by);
        values.push(("show", Value::Enum(1)));
        check(&mut e, "replace_color", &values, |v, _| [part(v); 3]);
        values.push(("others", Value::Enum(1)));
        check(&mut e, "change_color", &values, |v, _| [1.0 - part(v); 3]);
    }
}

#[test]
fn one_colour_is_changed() {
    let Some(mut e) = common::engine() else {
        return;
    };
    for by in 0..3 {
        let mut values = chosen(by);
        values.extend([
            ("hue", n(100.0)),
            ("saturation", n(-40.0)),
            ("lightness", n(30.0)),
        ]);
        check(&mut e, "change_color", &values, |v, _| {
            let part = near(v, WANTED, by, 0.12, 0.3);
            let strong = strength(v) * (1.0 - 0.4 * part);
            let c = hsl(even_hue(v) + 100.0 * part, strong, middle(v));
            mix(c, [1.0; 3], 0.3 * part)
        });
    }
}

#[test]
fn one_colour_becomes_another() {
    let Some(mut e) = common::engine() else {
        return;
    };
    // The colour itself becomes the other, whatever it is compared by.
    let from = [0.2, 0.6, 0.9];
    for into in [[0.9, 0.5, 0.1], [0.1, 0.15, 0.3], [0.6; 3]] {
        for by in 0..3 {
            let values = [
                ("color", color(from)),
                ("into", color(into)),
                ("by", Value::Enum(by)),
                ("tolerance", n(1.0)),
                ("softness", n(0.0)),
            ];
            check(&mut e, "replace_color", &values, |v, _| {
                if v == from { into } else { v }
            });
        }
    }
    // Its shades go along: everything here, for all is near enough.
    let (from, into) = ([0.3, 0.8, 0.35], [0.8, 0.3, 0.5]);
    let scaled = |x: f64, a: f64, b: f64| {
        if b > a {
            1.0 - (1.0 - x) * (1.0 - b) / (1.0 - a)
        } else {
            x * b / a
        }
    };
    for what in 0..4 {
        let values = [
            ("color", color(from)),
            ("into", color(into)),
            ("what", Value::Enum(what)),
            ("by", Value::Enum(0)),
            ("tolerance", n(100.0)),
        ];
        check(&mut e, "replace_color", &values, |v, _| {
            let h = even_hue(v) + even_hue(into) - even_hue(from);
            let (mut s, mut l) = (strength(v), middle(v));
            if what == 0 || what == 2 {
                s = scaled(s, strength(from), strength(into));
            }
            if what == 0 || what == 3 {
                l = scaled(l, middle(from), middle(into));
            }
            hsl(h, s, l)
        });
    }
}

#[test]
fn tones_go_around_the_circle() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let circle = [[0.9, 0.1, 0.2], [0.1, 0.8, 0.3], [0.2, 0.2, 0.7]];
    let colors = [
        ("count", n(3.0)),
        ("color_1", color(circle[0])),
        ("color_2", color(circle[1])),
        ("color_3", color(circle[2])),
    ];
    for tones in 0..7 {
        for smooth in [100.0, 40.0] {
            let mut values = colors.to_vec();
            values.extend([
                ("tones", Value::Enum(tones)),
                ("turn", n(-450.0)),
                ("repeats", n(1.7)),
                ("smoothness", n(smooth)),
                ("amount", n(60.0)),
            ]);
            check(&mut e, "color_cycle", &values, |v, a| {
                let [high, _, low] = sorted(v);
                let x = match tones {
                    0 => light(v),
                    1..4 => v[tones as usize - 1],
                    4 => even_hue(v) / 360.0,
                    5 if high == 0.0 => 0.0,
                    5 => 1.0 - low / high,
                    _ => a,
                };
                let at = (x * 1.7 - 1.25).rem_euclid(1.0) * 3.0;
                let i = at.floor() as usize % 3;
                let t = (at.fract() * 100.0 - 50.0) / smooth + 0.5;
                let c = mix(circle[i], circle[(i + 1) % 3], t.clamp(0.0, 1.0));
                mix(v, c, 0.6)
            });
        }
    }
}

#[test]
fn ink_goes_by_the_colour() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let ranges = [
        "reds", "yellows", "greens", "cyans", "blues", "magentas", "whites", "neutrals", "blacks",
    ];
    // Another four for each range, some of them more than there is room for.
    let ink = |i: usize, k: usize| f64::from((i * 37 + k * 61) as u32 % 200) - 100.0;
    let d = mish_effects::find("selective_color").expect("built in");
    let id = |i: usize, k: usize| {
        let name = format!(
            "{}_{}",
            ranges[i],
            ["cyan", "magenta", "yellow", "black"][k]
        );
        d.param(&name).expect("a parameter").id
    };
    for way in 0..2 {
        let mut values = vec![("way", Value::Enum(way))];
        values.extend((0..36).map(|j| (id(j / 4, j % 4), n(ink(j / 4, j % 4)))));
        check(&mut e, "selective_color", &values, |v, _| {
            let [high, mid, low] = sorted(v);
            let only = |on: bool, part: f64| if on { part } else { 0.0 };
            let (first, second) = (high - mid, mid - low);
            let parts = [
                only(high == v[0], first),
                only(low == v[2], second),
                only(high == v[1], first),
                only(low == v[0], second),
                only(high == v[2], first),
                only(low == v[1], second),
                (2.0 * low - 1.0).max(0.0),
                1.0 - (high - 0.5).abs() - (low - 0.5).abs(),
                (1.0 - 2.0 * high).max(0.0),
            ];
            [0, 1, 2].map(|c| {
                let own: f64 = (0..9)
                    .map(|i| {
                        let (one, black) = (ink(i, c) / 100.0, ink(i, 3) / 100.0);
                        // The two inks one over the other.
                        let more = (1.0 + one) * (1.0 + black) - 1.0;
                        let more = if way == 0 { more * (1.0 - v[c]) } else { more };
                        parts[i] * (v[c] - more).clamp(0.0, 1.0)
                    })
                    .sum();
                let all: f64 = parts.iter().sum();
                own + v[c] * (1.0 - all)
            })
        });
    }
}
