// SPDX-License-Identifier: GPL-3.0-only
//! Frames that are read while the next one is drawn, against those that are waited for.

mod common;

use common::B;
use mish_core::Id;
use mish_core::project::BitDepth;
use mish_render::{Engine, Kept, Leaving, NoMedia, RenderSettings};

/// Colours of all kinds, half transparent ones among them, and some brighter than white.
fn scene(depth: BitDepth, linear: bool, [w, h]: [u32; 2]) -> (B, Id) {
    let mut b = B::new();
    b.depth(depth, linear, None);
    let c = b.comp(w, h, [0.0; 3]);
    for i in 0..12u32 {
        let v = f64::from(i) / 11.0;
        let color = [v, 1.3 - v, (v * 3.0) % 1.0, 0.15 + 0.85 * ((v * 5.0) % 1.0)];
        let at = [
            f64::from(i * w / 14),
            f64::from((i * 7) % 11) * f64::from(h) / 22.0,
        ];
        b.solid(c, color, w / 5 + 1, h / 2, at);
    }
    (b, c)
}

fn bytes(l: Leaving) -> Vec<u8> {
    let mut out = vec![0; l.len()];
    l.finish(&mut out).expect("read");
    out
}

fn shorts(l: Leaving) -> Vec<u16> {
    let all = bytes(l);
    let two = all.chunks_exact(2);
    two.map(|b| u16::from_le_bytes([b[0], b[1]])).collect()
}

fn send(e: &mut Engine, b: &B, c: Id, kept: Kept) -> Leaving {
    let s = RenderSettings {
        transparent: true,
        ..RenderSettings::default()
    };
    let l = e.send_output(b.p(), c, 0, &s, &NoMedia, kept);
    l.expect("drawn").expect("small enough")
}

#[test]
fn whole_numbers_are_what_the_floats_say() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let depths = [BitDepth::Eight, BitDepth::Sixteen, BitDepth::ThirtyTwo];
    for (depth, linear) in depths.into_iter().flat_map(|d| [(d, false), (d, true)]) {
        // Rows whose length is no multiple of what a graphics card copies.
        let (b, c) = scene(depth, linear, [131, 77]);
        let s = RenderSettings {
            transparent: true,
            ..RenderSettings::default()
        };
        let (w, h, want) = e
            .render_output_f32(b.p(), c, 0, &s, &NoMedia)
            .expect("drawn");
        assert_eq!((w, h), (131, 77));
        let there = want.chunks_exact(4).filter(|p| p[3] > 0.0 && p[3] < 1.0);
        assert!(there.count() > 1000, "something half transparent");

        let l = send(&mut e, &b, c, Kept::Float);
        assert_eq!((l.width, l.height), (w, h));
        let all = bytes(l);
        let got = all
            .chunks_exact(4)
            .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]));
        assert!(got.eq(want.iter().copied()), "{depth:?}: the floats");

        for most in [255u16, 65535] {
            let got = shorts(send(&mut e, &b, c, Kept::Whole { most, alpha: true }));
            assert_eq!(got.len(), want.len());
            for (i, (got, want)) in got.iter().zip(&want).enumerate() {
                let want = (want.clamp(0.0, 1.0) * f32::from(most)).round() as i32;
                assert!((i32::from(*got) - want).abs() <= 1, "{depth:?} {most} {i}");
            }
        }
        // Over black, for a file without alpha.
        let kept = Kept::Whole {
            most: 65535,
            alpha: false,
        };
        let got = shorts(send(&mut e, &b, c, kept));
        for (got, want) in got.chunks_exact(4).zip(want.chunks_exact(4)) {
            assert_eq!(got[3], 65535);
            for i in 0..3 {
                let v = want[i].clamp(0.0, 1.0) * want[3].clamp(0.0, 1.0);
                let v = (v * 65535.0).round() as i32;
                assert!(
                    (i32::from(got[i]) - v).abs() <= 1,
                    "{depth:?}: {got:?} {want:?}"
                );
            }
        }
    }
}

/// Several are on their way at once and taken by other threads, in any order: each is the frame
/// that it was asked for.
#[test]
fn frames_on_their_way_do_not_get_mixed_up() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let mut scenes = Vec::new();
    for i in 0..6 {
        let mut b = B::new();
        let c = b.comp(300, 200, [f64::from(i) / 8.0, 0.5, 0.25]);
        scenes.push((b, c));
    }
    for round in 0..3 {
        let all: Vec<Leaving> = scenes
            .iter()
            .map(|(b, c)| {
                let s = RenderSettings::default();
                let kept = Kept::Whole {
                    most: 255,
                    alpha: true,
                };
                let l = e.send_output(b.p(), *c, 0, &s, &NoMedia, kept);
                l.expect("drawn").expect("small enough")
            })
            .collect();
        std::thread::scope(|s| {
            for (i, l) in all.into_iter().enumerate().rev() {
                s.spawn(move || {
                    let px = shorts(l);
                    let red = (i as f32 / 8.0 * 255.0).round() as i32;
                    for p in px.chunks_exact(4) {
                        assert!((i32::from(p[0]) - red).abs() <= 1, "{round} {i}: {p:?}");
                    }
                });
            }
        });
    }
}

#[test]
fn a_frame_that_is_too_large_is_left_to_the_slow_way() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let (b, c) = scene(BitDepth::Sixteen, false, [300, 200]);
    let s = RenderSettings {
        largest: 128,
        ..RenderSettings::default()
    };
    let l = e.send_output(b.p(), c, 0, &s, &NoMedia, Kept::Float);
    assert!(l.expect("no error").is_none());
}
