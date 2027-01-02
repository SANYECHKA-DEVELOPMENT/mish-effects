// SPDX-License-Identifier: GPL-3.0-only
//! Sound that is seen, against tones whose pitch and time are known.

mod common;

use common::{B, S, engine};
use mish_core::drawing::{Mask, MaskMode};
use mish_core::effect::Effect;
use mish_core::layer::{Layer, LayerKind, props};
use mish_core::project::{Footage, FootageMeta};
use mish_core::property::{PropGroup, Property, path};
use mish_core::value::{BezierPath, Value};
use mish_core::{Command, FrameRate, Id, LayerRef, Time};
use mish_render::{CancelToken, Engine, Image, Media, RenderSettings};
use std::sync::Arc;

const W: u32 = 400;
const H: u32 = 200;

/// A tone of 1000 Hz in the first second and of 3000 Hz from then on.
struct Tones;

impl Media for Tones {
    fn frame(&self, _: Id, _: f64) -> Option<Arc<Image>> {
        None
    }

    fn sound(&self, _: Id, start: i64, out: &mut [f32]) -> bool {
        for (i, o) in out.chunks_exact_mut(2).enumerate() {
            let t = (start + i as i64) as f64 / 48_000.0;
            let hertz = if t < 1.0 { 1000.0 } else { 3000.0 };
            let v = (t * hertz * std::f64::consts::TAU).sin() as f32;
            o.fill(if t < 0.0 { 0.0 } else { v });
        }
        true
    }
}

fn levels() -> Vec<String> {
    path(&[props::AUDIO, props::AUDIO_LEVELS])
}

fn point(x: f64, y: f64) -> Value {
    Value::Vec2([x, y])
}

/// A black solid with the effect, and below it the music.
fn scene(kind: &str, own: &[(&str, Value)]) -> (B, Id, LayerRef) {
    let mut b = B::new();
    let item = b.p().peek_id();
    let mut footage = Footage::file("/music.wav");
    footage.meta = Some(FootageMeta {
        width: 0,
        height: 0,
        frames: 0,
        frame_rate: FrameRate::FPS_30,
        duration: Time(10 * S),
        has_video: false,
        has_audio: true,
        still: false,
        sounds: Vec::new(),
        layers: Vec::new(),
    });
    b.ap(Command::AddFootage {
        id: item,
        name: "music".into(),
        parent: None,
        footage,
    });
    let c = b.comp(W, H, [0.0; 3]);
    let film = LayerKind::Footage { item };
    let mut layer = Layer::new("music", film, Time::ZERO, Time(2 * S));
    let level = Property::new(Value::Vec2([0.0; 2]));
    layer.props.insert(&levels(), level);
    let music = LayerRef {
        comp: c,
        layer: b.p().peek_id(),
    };
    b.ap(Command::AddLayer {
        comp: c,
        id: music.layer,
        index: 0,
        layer: Box::new(layer),
    });
    let solid = b.solid(c, [0.0, 0.0, 0.0, 1.0], W, H, [0.0; 2]);
    let mut props = PropGroup::default();
    let usual = [
        ("sound", Value::Layer(Some(music.layer))),
        ("start", point(0.0, 150.0)),
        ("end", point(400.0, 150.0)),
        ("height", Value::Scalar(100.0)),
    ];
    for (id, v) in usual.iter().chain(own) {
        props.insert(&[(*id).to_owned()], Property::new(v.clone()));
    }
    let id = b.p().peek_id();
    b.ap(Command::AddEffect {
        at: solid,
        index: 0,
        effect: Effect::new(id, kind),
        props,
    });
    (b, c, music)
}

fn see(e: &mut Engine, b: &B, c: Id, t: Time) -> Vec<f32> {
    let s = RenderSettings::default();
    let made = e
        .render(b.p(), c, t, &s, &Tones, &CancelToken::new())
        .expect("render");
    assert!(made.complete);
    e.read_f32(&made).expect("read")
}

fn lit(px: &[f32], x: u32, y: u32) -> bool {
    common::at(px, W, x, y)[0] > 0.5
}

/// Forty bars from 51 to 4051 Hz: each is ten pixels and a hundred hertz wide.
fn bars() -> Vec<(&'static str, Value)> {
    vec![
        ("scale", Value::Enum(1)),
        ("low", Value::Scalar(51.0)),
        ("high", Value::Scalar(4051.0)),
        ("bars", Value::Scalar(40.0)),
        ("thickness", Value::Scalar(6.0)),
        ("side", Value::Enum(1)),
    ]
}

/// The one that is lit at nine tenths of the height, if it is alone.
fn highest(px: &[f32]) -> Vec<u32> {
    (0..40).filter(|i| lit(px, i * 10 + 5, 61)).collect()
}

#[test]
fn the_bars_agree_with_a_tone() {
    let Some(mut e) = engine() else {
        return;
    };
    let (mut b, c, music) = scene("sound_spectrum", &bars());
    assert_eq!(highest(&see(&mut e, &b, c, Time(S / 2))), [9]);
    let later = see(&mut e, &b, c, Time(3 * S / 2));
    assert_eq!(highest(&later), [29]);
    // Above the line and not below it, and nothing between the bars.
    assert!(lit(&later, 295, 140) && !lit(&later, 295, 160) && !lit(&later, 300, 140));

    // Twenty decibels less are a third of the sixty that are shown.
    b.ap(Command::SetValue {
        at: music,
        path: levels(),
        value: Value::Vec2([-20.0; 2]),
    });
    let px = see(&mut e, &b, c, Time(S / 2));
    assert!(lit(&px, 95, 150 - 64) && !lit(&px, 95, 150 - 70));
}

/// In a composition of its own, that starts later, the music is heard as in the mix.
#[test]
fn a_nested_composition_is_heard() {
    let Some(mut e) = engine() else {
        return;
    };
    let mut own = bars();
    let (mut b, inner, _) = scene("sound_spectrum", &own);
    let c = b.comp(W, H, [0.0; 3]);
    let nested = b.layer(c, LayerKind::Comp { item: inner }, [0.0; 2]);
    let solid = b.solid(c, [0.0, 0.0, 0.0, 1.0], W, H, [0.0; 2]);
    own.extend([
        ("sound", Value::Layer(Some(nested.layer))),
        ("start", point(0.0, 150.0)),
        ("end", point(400.0, 150.0)),
        ("height", Value::Scalar(100.0)),
    ]);
    let mut props = PropGroup::default();
    for (id, v) in own {
        props.insert(&[id.to_owned()], Property::new(v));
    }
    let id = b.p().peek_id();
    b.ap(Command::AddEffect {
        at: solid,
        index: 0,
        effect: Effect::new(id, "sound_spectrum"),
        props,
    });
    assert_eq!(highest(&see(&mut e, &b, c, Time(S / 2))), [9]);
    assert_eq!(highest(&see(&mut e, &b, c, Time(3 * S / 2))), [29]);
}

/// Four milliseconds of 1000 Hz are four waves.
#[test]
fn a_wave_goes_up_and_down_as_the_sound_does() {
    let Some(mut e) = engine() else {
        return;
    };
    let own = [
        ("window", Value::Scalar(4.0)),
        ("points", Value::Scalar(200.0)),
        ("start", point(0.0, 100.0)),
        ("end", point(400.0, 100.0)),
        ("height", Value::Scalar(80.0)),
    ];
    let (b, c, _) = scene("sound_wave", &own);
    let px = see(&mut e, &b, c, Time(S / 2));
    // The moment is in the middle, and there the wave begins to go up.
    for i in 0..4 {
        let x = i * 100 + 25;
        assert!(lit(&px, x, 20) && !lit(&px, x, 180), "up at {x}");
        assert!(lit(&px, x + 50, 179) && !lit(&px, x + 50, 20), "down {x}");
    }
}

/// Around a circle the line has no gap where the last number meets the first.
#[test]
fn a_circle_is_closed() {
    let Some(mut e) = engine() else {
        return;
    };
    let own = [
        ("form", Value::Enum(1)),
        ("start", point(200.0, 100.0)),
        ("end", point(260.0, 100.0)),
        ("thickness", Value::Scalar(4.0)),
    ];
    let (mut b, c, music) = scene("sound_wave", &own);
    // Without sound it is the circle itself.
    b.ap(Command::RemoveLayer { at: music });
    let px = see(&mut e, &b, c, Time(S / 2));
    for i in 0..360 {
        let (s, c) = f64::from(i).to_radians().sin_cos();
        let [x, y] = [200.0 + 60.0 * c, 100.0 + 60.0 * s].map(|v| v as u32);
        assert!(lit(&px, x, y), "{i} degrees");
    }
}

/// What it looks like, for the eyes: MISH_SOUND_TO.
#[test]
#[ignore = "needs a place for the pictures"]
fn pictures_to_look_at() {
    struct Music;
    impl Media for Music {
        fn frame(&self, _: Id, _: f64) -> Option<Arc<Image>> {
            None
        }
        fn sound(&self, _: Id, start: i64, out: &mut [f32]) -> bool {
            for (i, o) in out.chunks_exact_mut(2).enumerate() {
                let t = (start + i as i64) as f64 / 48_000.0;
                let of = |k: u32| {
                    let hertz = 82.4 * 1.31f64.powi(k as i32);
                    (t * hertz * std::f64::consts::TAU).sin() * 0.3 * 0.85f64.powi(k as i32)
                };
                let v: f64 = (0..16).map(of).sum();
                let noise = common::scrambled([start + i as i64, 0, 0], 1) as f64;
                o.fill((v + 0.02 * (noise / f64::from(u32::MAX) - 0.5)) as f32);
            }
            true
        }
    }
    let to = std::env::var("MISH_SOUND_TO").expect("a folder");
    let mut e = engine().expect("engine");
    let circle = [
        ("form", Value::Enum(1)),
        ("start", point(200.0, 100.0)),
        ("end", point(240.0, 100.0)),
        ("height", Value::Scalar(50.0)),
        ("thickness", Value::Scalar(3.0)),
        ("color_end", Value::Color([1.0, 0.3, 0.1, 1.0])),
    ];
    for (kind, form) in [
        ("sound_spectrum", 0),
        ("sound_spectrum", 1),
        ("sound_wave", 0),
        ("sound_wave", 1),
    ] {
        for style in 0..3 {
            let mut own = vec![("style", Value::Enum(style))];
            if form == 1 {
                own.extend(circle.clone());
            } else {
                own.push(("height", Value::Scalar(60.0)));
                own.push(("start", point(20.0, 100.0)));
                own.push(("end", point(380.0, 100.0)));
                own.push(("thickness", Value::Scalar(3.0)));
            }
            if kind == "sound_wave" {
                own.retain(|(id, _)| *id != "color_end");
            }
            let (b, c, _) = scene(kind, &own);
            let made = e
                .render(
                    b.p(),
                    c,
                    Time(S / 2),
                    &RenderSettings::default(),
                    &Music,
                    &CancelToken::new(),
                )
                .expect("render");
            let px = e.read_f32(&made).expect("read");
            let px: Vec<u8> = px
                .iter()
                .map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8)
                .collect();
            let name = format!("{to}/{kind}-{form}-{style}.png");
            image::save_buffer(name, &px, W, H, image::ColorType::Rgba8).expect("png");
        }
    }
}

/// The solid of [`scene`] gets a mask that does not cut it.
fn masked(b: &mut B, c: Id, path: BezierPath) {
    let comp = b.p().comp(c).expect("comp");
    let solid = |l: &&Id| matches!(comp.layers[*l].kind, LayerKind::Solid { .. });
    let layer = *comp.order.iter().find(solid).expect("solid");
    let id = b.p().peek_id();
    b.ap(Command::AddMask {
        at: LayerRef { comp: c, layer },
        index: 0,
        mask: Mask {
            mode: MaskMode::None,
            ..Mask::new(id, "way")
        },
        props: Mask::props(path),
    });
}

fn way(all: &[[f64; 2]], closed: bool) -> BezierPath {
    BezierPath {
        vertices: all.to_vec(),
        in_tangents: vec![[0.0; 2]; all.len()],
        out_tangents: vec![[0.0; 2]; all.len()],
        closed,
        ..BezierPath::default()
    }
}

/// Along a mask that is a line it is the same picture as along that line, in every style.
#[test]
fn a_mask_that_is_a_line_is_that_line() {
    let Some(mut e) = engine() else {
        return;
    };
    for (kind, sides) in [("sound_spectrum", 3), ("sound_wave", 1)] {
        for (style, side) in (0..3).flat_map(|s| (0..sides).map(move |d| (s, d))) {
            let mut own = if kind == "sound_spectrum" {
                bars()
            } else {
                vec![("points", Value::Scalar(80.0))]
            };
            own.retain(|(id, _)| *id != "side");
            own.extend([
                ("style", Value::Enum(style)),
                ("thickness", Value::Scalar(4.0)),
                ("color", Value::Color([0.2, 0.9, 0.4, 1.0])),
            ]);
            if kind == "sound_spectrum" {
                own.push(("side", Value::Enum(side)));
                own.push(("color_end", Value::Color([1.0, 0.3, 0.1, 1.0])));
            }
            let [line, mask] = [0, 2].map(|form| {
                let mut own = own.clone();
                own.push(("form", Value::Enum(form)));
                let (mut b, c, _) = scene(kind, &own);
                masked(&mut b, c, way(&[[0.0, 150.0], [400.0, 150.0]], false));
                see(&mut e, &b, c, Time(S / 2))
            });
            let far = |(a, b): (&f32, &f32)| (a - b).abs();
            let all = line.iter().zip(&mask).map(far);
            let (sum, most) = all.fold((0.0, 0.0f32), |(s, m), d| (s + d, m.max(d)));
            let what = format!("{kind} {style} {side}: {most}, {sum}");
            assert!(line.iter().any(|v| *v > 0.8), "{what}");
            // Where two edges meet they are not counted alike.
            assert!(most < 0.3 && sum / (W * H * 4) as f32 <= 0.001, "{what}");
        }
    }
}

/// "Above" is outside of a closed mask, whichever way it was drawn.
#[test]
fn bars_stand_outside_of_a_mask() {
    let Some(mut e) = engine() else {
        return;
    };
    let square = [[160.0, 60.0], [240.0, 60.0], [240.0, 140.0], [160.0, 140.0]];
    let back: Vec<_> = square.into_iter().rev().collect();
    for corners in [square.to_vec(), back] {
        for (side, inside) in [(1, false), (2, true)] {
            let mut own = bars();
            own.retain(|(id, _)| *id != "side" && *id != "thickness");
            own.extend([
                ("side", Value::Enum(side)),
                ("form", Value::Enum(2)),
                ("height", Value::Scalar(25.0)),
                ("thickness", Value::Scalar(4.0)),
            ]);
            let (mut b, c, _) = scene("sound_spectrum", &own);
            masked(&mut b, c, way(&corners, true));
            let px = see(&mut e, &b, c, Time(S / 2));
            let mut seen = [0, 0];
            for y in 0..H {
                for x in 0..W {
                    let within = (160..240).contains(&x) && (60..140).contains(&y);
                    seen[usize::from(within)] += usize::from(lit(&px, x, y));
                }
            }
            assert_eq!([seen[0] > 40, seen[1] > 40], [!inside, inside], "{seen:?}");
            assert_eq!(seen[usize::from(!inside)], 0, "{seen:?}");
        }
    }
}

/// What could not be read is not kept: the same frame is right once it can be.
#[test]
fn a_sound_that_cannot_be_read_is_asked_for_again() {
    struct Broken;
    impl Media for Broken {
        fn frame(&self, _: Id, _: f64) -> Option<Arc<Image>> {
            None
        }
        fn sound(&self, _: Id, _: i64, out: &mut [f32]) -> bool {
            out.fill(0.0);
            false
        }
    }
    let Some(mut e) = engine() else {
        return;
    };
    let (b, c, _) = scene("sound_spectrum", &bars());
    let (t, s) = (Time(S / 2), RenderSettings::default());
    let made = e
        .render(b.p(), c, t, &s, &Broken, &CancelToken::new())
        .expect("render");
    assert!(!made.complete);
    assert_eq!(highest(&see(&mut e, &b, c, t)), [9]);
}
