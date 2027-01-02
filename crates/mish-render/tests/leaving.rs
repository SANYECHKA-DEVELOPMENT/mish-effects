// SPDX-License-Identifier: GPL-3.0-only
//! Frames that are read while the next one is drawn, against those that are waited for.

mod common;

use common::B;
use mish_core::Id;
use mish_core::project::BitDepth;
use mish_media::planar::Planar;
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

        let (_, _, light) = e
            .render_light_f32(b.p(), c, 0, &s, &NoMedia)
            .expect("drawn");
        for (got, want) in light.chunks_exact(4).zip(want.chunks_exact(4)) {
            assert_eq!(got[3], want[3]);
            for i in 0..3 {
                let far = (got[i] - want[i] * want[3]).abs();
                assert!(far < 1e-6, "{depth:?}: {got:?}, straight {want:?}");
            }
        }
        let l = send(&mut e, &b, c, Kept::Light);
        assert_eq!((l.width, l.height), (w, h));
        let all = bytes(l);
        let got = all
            .chunks_exact(4)
            .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]));
        assert!(got.eq(light.iter().copied()), "{depth:?}: the floats");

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

/// The share of eight pixels in a colour that lies in their middle: a bicubic curve (B = 0,
/// C = 0.6) that is twice as wide.
fn share(i: usize) -> f64 {
    let d = ((i as f64 + 0.5) / 2.0 - 2.0).abs();
    let v = if d < 1.0 {
        (8.4 * d.powi(3) - 14.4 * d * d + 6.0) / 6.0
    } else {
        (-3.6 * d.powi(3) + 18.0 * d * d - 28.8 * d + 14.4) / 6.0
    };
    v / 2.0
}

/// The planes of an encoder against BT.709 worked out here, from the whole numbers that the other
/// tests have checked.
#[test]
fn planes_are_what_the_standard_says() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let luma = |c: [f64; 3]| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
    // The last ones are odd, and their rows are no multiple of four bytes.
    for (planar, [w, h]) in [
        (Planar::Yuv420, [130, 78]),
        (Planar::Nv12, [134, 78]),
        (Planar::Yuv422Ten, [131, 77]),
        (Planar::Yuva444Ten, [131, 77]),
        (Planar::Yuv420, [131, 77]),
        (Planar::Yuva420, [131, 77]),
        (Planar::Yuv420Ten, [131, 77]),
        (Planar::P010, [131, 77]),
        (Planar::Yuv422, [131, 77]),
        (Planar::Yuv444Ten, [131, 77]),
    ] {
        let (b, c) = scene(BitDepth::Sixteen, false, [w, h]);
        let alpha = planar.alpha();
        let kept = Kept::Whole { most: 65535, alpha };
        let px = shorts(send(&mut e, &b, c, kept));
        let all = bytes(send(&mut e, &b, c, Kept::Planes(planar)));
        assert_eq!(all.len(), planar.len(w, h));
        let at = |x: i64, y: i64| -> [f64; 4] {
            let (x, y) = (x.clamp(0, i64::from(w) - 1), y.clamp(0, i64::from(h) - 1));
            let i = (y * i64::from(w) + x) as usize * 4;
            std::array::from_fn(|k| f64::from(px[i + k]) / 65535.0)
        };
        let (half_w, half_h, ten) = match planar {
            Planar::Yuv420 | Planar::Nv12 | Planar::Yuva420 => (true, true, false),
            Planar::Yuv420Ten | Planar::P010 => (true, true, true),
            Planar::Yuv422 => (true, false, false),
            Planar::Yuv422Ten => (true, false, true),
            Planar::Yuv444Ten | Planar::Yuva444Ten => (false, false, true),
        };
        let color = |x: i64, y: i64| -> [f64; 3] {
            let mut sum = [0.0; 3];
            let taps = |half: bool| if half { 0..8 } else { 0..1 };
            for j in taps(half_h) {
                for i in taps(half_w) {
                    let one = |half: bool, v: i64, i: usize| match half {
                        true => (2 * v + i as i64 - 3, share(i)),
                        false => (v, 1.0),
                    };
                    let ((px, a), (py, b)) = (one(half_w, x, i), one(half_h, y, j));
                    let c = at(px, py);
                    (0..3).for_each(|k| sum[k] += c[k] * a * b);
                }
            }
            sum
        };
        let planes = planar.planes(w, h);
        let mut off = Vec::new();
        for (n, p) in planes.iter().enumerate() {
            let size = if ten { 2 } else { 1 };
            for y in 0..p.rows {
                for x in 0..p.row / size {
                    let i = p.at + y * p.stride + x * size;
                    let got = match ten {
                        true => {
                            let v = u16::from_le_bytes([all[i], all[i + 1]]);
                            // The upper ten bits, and nothing below them.
                            let up = if planar == Planar::P010 { 6 } else { 0 };
                            assert_eq!(v >> up << up, v);
                            f64::from(v >> up)
                        }
                        false => f64::from(all[i]),
                    };
                    let (cx, which) = match (planar, n) {
                        (Planar::Nv12 | Planar::P010, 1) => (x / 2, 1 + x % 2),
                        _ => (x, n),
                    };
                    let steps = if ten { 4.0 } else { 1.0 };
                    let want = match which {
                        0 => {
                            let [r, g, b, _] = at(x as i64, y as i64);
                            (16.0 + 219.0 * luma([r, g, b])) * steps
                        }
                        3 => at(x as i64, y as i64)[3] * if ten { 1023.0 } else { 255.0 },
                        _ => {
                            let c = color(cx as i64, y as i64);
                            let (from, by) = [(c[2], 1.8556), (c[0], 1.5748)][which - 1];
                            (128.0 + 224.0 * (from - luma(c)) / by) * steps
                        }
                    };
                    let want = want.clamp(0.0, if ten { 1023.0 } else { 255.0 });
                    // To the nearest, or spread over the pixels around.
                    let most = if ten { 0.53 } else { 1.02 };
                    let far = got - want;
                    assert!(
                        far.abs() < most,
                        "{planar:?} {n}, {x} {y}: {got}, not {want}"
                    );
                    off.push(far);
                }
            }
        }
        let mean = off.iter().sum::<f64>() / off.len() as f64;
        assert!(mean.abs() < 0.03, "{planar:?}: {mean} on average");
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
    let l = e.send_output(b.p(), c, 0, &s, &NoMedia, Kept::Light);
    assert!(l.expect("no error").is_none());
}

/// Not a check of speed, which depends on the machine: `--ignored --nocapture` prints how long a 4K
/// frame takes to the file's side of the graphics card, with others on their way.
#[test]
#[ignore = "prints times"]
fn time_of_a_4k_frame_on_its_way() {
    let Some(mut e) = common::engine() else {
        return;
    };
    let mut b = B::new();
    let c = b.comp(3840, 2160, [0.1, 0.3, 0.2]);
    let whole = Kept::Whole {
        most: 65535,
        alpha: false,
    };
    let planes = Planar::ALL.map(|p| (format!("{p:?}"), Kept::Planes(p)));
    let others = [
        ("whole".to_owned(), whole),
        ("float".to_owned(), Kept::Light),
    ];
    for (name, kept) in planes.into_iter().chain(others) {
        let (to, from) = std::sync::mpsc::sync_channel::<Leaving>(2);
        let taker = std::thread::spawn(move || {
            let mut out = Vec::new();
            for l in from {
                out.resize(l.len(), 0);
                l.finish(&mut out).expect("read");
            }
        });
        let s = RenderSettings::default();
        let mut start = std::time::Instant::now();
        for i in 0..70 {
            if i == 10 {
                start = std::time::Instant::now();
            }
            let l = e.send_output(b.p(), c, i, &s, &NoMedia, kept);
            to.send(l.expect("drawn").expect("small enough"))
                .expect("taken");
        }
        drop(to);
        taker.join().expect("ends");
        println!(
            "{name}: {:.1} ms",
            start.elapsed().as_secs_f64() * 1e3 / 60.0
        );
    }
}
