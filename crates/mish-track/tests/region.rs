// SPDX-License-Identifier: GPL-3.0-only
//! Regions followed through pictures made by formula, so that the answer is known.

use mish_track::{Lost, Motion, Picture, RegionTracker};

const W: usize = 480;
const H: usize = 270;
/// What is followed, in the first picture: not a rectangle.
const OUTLINE: [[f64; 2]; 5] = [
    [170.0, 80.0],
    [300.0, 90.0],
    [310.0, 190.0],
    [230.0, 205.0],
    [165.0, 180.0],
];
type Place = [f64; 2];

/// Uneven waves, which look the same nowhere.
fn waves(p: Place, seed: f64) -> [f64; 3] {
    [0.0, 1.0, 2.0].map(|c| {
        let one = |k: f64| {
            let a = seed * 3.1 + k * 2.399 + c * 0.7;
            let f = 0.035 + 0.021 * k;
            (f * (p[0] * a.cos() + p[1] * a.sin()) + a * 5.0).sin()
        };
        0.5 + 0.13 * (one(1.0) + one(2.0) + one(3.0))
    })
}

/// A flat thing: where it is from is worked out backwards, `from` a place of the picture.
fn film(
    from: impl Fn(Place) -> Place,
    behind: Place,
    after: impl Fn(Place, [f64; 3]) -> [f64; 3],
) -> Picture {
    let pixel = |i: usize| {
        let p = [(i % W) as f64 + 0.5, (i / W) as f64 + 0.5];
        let q = from(p);
        let on = q[0] > 150.0 && q[0] < 325.0 && q[1] > 65.0 && q[1] < 220.0;
        let v = if on {
            waves(q, 1.0)
        } else {
            waves([p[0] + behind[0], p[1] + behind[1]], 2.0)
        };
        after(p, v).map(|v| v as f32)
    };
    Picture::new(W, H, (0..W * H).map(pixel).collect()).expect("a picture")
}

type Matrix = [[f64; 3]; 3];

fn through(m: &Matrix, p: Place) -> Place {
    let r = |i: usize| m[i][0] * p[0] + m[i][1] * p[1] + m[i][2];
    [r(0) / r(2), r(1) / r(2)]
}

fn inverse(m: &Matrix) -> Matrix {
    let c = |a: usize, b: usize, i: usize, j: usize| m[a][i] * m[b][j] - m[a][j] * m[b][i];
    [
        [c(1, 2, 1, 2), -c(0, 2, 1, 2), c(0, 1, 1, 2)],
        [-c(1, 2, 0, 2), c(0, 2, 0, 2), -c(0, 1, 0, 2)],
        [c(1, 2, 0, 1), -c(0, 2, 0, 1), c(0, 1, 0, 1)],
    ]
}

/// Around the middle of the outline: turned, grown, leaned, receding, and moved.
fn matrix(k: f64, turn: f64, grow: f64, lean: f64, away: f64) -> Matrix {
    let (s, c) = (turn * k).to_radians().sin_cos();
    let g = 1.0 + grow * k;
    let (a, b) = (away * k, -away * 0.6 * k);
    let m = [240.0, 140.0];
    let to = [m[0] + 2.7 * k, m[1] - 1.1 * k];
    let own = [
        [g * c, g * (lean * k * c - s)],
        [g * s, g * (lean * k * s + c)],
    ];
    // to + own (p - m), over 1 + a (x - mx) + b (y - my)
    let w = [a, b, 1.0 - a * m[0] - b * m[1]];
    let row = |i: usize| {
        let base = [own[i][0], own[i][1], -own[i][0] * m[0] - own[i][1] * m[1]];
        [0, 1, 2].map(|j| base[j] + to[i] * w[j])
    };
    [row(0), row(1), w]
}

fn worst(
    frames: usize,
    motion: Motion,
    of: impl Fn(f64) -> Matrix,
    after: impl Fn(usize, Place, [f64; 3]) -> [f64; 3],
) -> f64 {
    let picture = |f: usize| {
        let back = inverse(&of(f as f64));
        let behind = [f as f64 * -1.5, f as f64 * 0.7];
        film(|p| through(&back, p), behind, |p, v| after(f, p, v))
    };
    let mut t = RegionTracker::new(&picture(0), &OUTLINE, motion, 20.0).expect("detail");
    let mut worst: f64 = 0.0;
    for f in 1..=frames {
        let (warp, sure) = t
            .next(&picture(f))
            .unwrap_or_else(|e| panic!("{e:?} at {f}"));
        assert!(sure > 0.65 && sure <= 1.0, "{sure}");
        for p in OUTLINE {
            let (a, b) = (warp.map(p), through(&of(f as f64), p));
            worst = worst.max((a[0] - b[0]).hypot(a[1] - b[1]));
        }
    }
    worst
}

fn plain(_: usize, _: Place, v: [f64; 3]) -> [f64; 3] {
    v
}

#[test]
fn what_moves_turns_leans_and_recedes_is_followed() {
    let all = [
        (Motion::Place, 0.0, 0.0, 0.0, 0.0),
        (Motion::Turn, 1.5, 0.008, 0.0, 0.0),
        (Motion::Lean, -1.0, 0.004, 0.006, 0.0),
        (Motion::Perspective, 0.8, 0.002, 0.004, 0.00006),
    ];
    std::thread::scope(|s| {
        for (motion, turn, grow, lean, away) in all {
            s.spawn(move || {
                let of = |k| matrix(k, turn, grow, lean, away);
                let e = worst(30, motion, of, plain);
                println!("{motion:?}: {e:.4} px");
                assert!(e < 0.2, "{motion:?}: {e}");
            });
        }
    });
}

#[test]
fn light_grain_and_something_in_front_do_not_pull_it_away() {
    let of = |k| matrix(k, 1.0, 0.004, 0.0, 0.0);
    let grain = |f: usize, p: Place, c: usize| {
        let n = (f as u64 * 7919 + p[0] as u64 * 104_729 + p[1] as u64 * 1_299_709 + c as u64)
            .wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let n = (n ^ (n >> 29)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        ((n >> 40) as f64 / (1u64 << 24) as f64 - 0.5) * 0.06
    };
    let noisy = |f: usize, p: Place, v: [f64; 3]| {
        let k = 1.0 - 0.01 * f as f64;
        [0, 1, 2].map(|c| v[c] * k + 0.002 * f as f64 + grain(f, p, c))
    };
    // A bar as wide as a third of it goes across.
    let hidden = |f: usize, p: Place, v: [f64; 3]| {
        let x = 100.0 + 9.0 * f as f64;
        if p[0] > x && p[0] < x + 45.0 {
            [0.1, 0.12, 0.1]
        } else {
            v
        }
    };
    std::thread::scope(|s| {
        s.spawn(|| {
            let e = worst(30, Motion::Turn, of, noisy);
            println!("light and grain: {e:.4} px");
            assert!(e < 0.3, "{e}");
        });
        s.spawn(|| {
            let e = worst(30, Motion::Turn, of, hidden);
            println!("behind a bar: {e:.4} px");
            assert!(e < 0.5, "{e}");
        });
    });
}

#[test]
fn a_part_of_the_picture_is_enough() {
    let of = |f: f64| matrix(f, 1.0, 0.01, 0.0, 0.0);
    let picture = |f: f64| {
        let back = inverse(&of(f));
        film(|p| through(&back, p), [0.0; 2], |_, v| v)
    };
    let cut = |p: &Picture, [a, b]: [[f64; 2]; 2]| {
        let from = a.map(|v| v.max(0.0) as usize);
        let to = [(b[0].ceil() as usize).min(W), (b[1].ceil() as usize).min(H)];
        let pixel = |x, y| p.pixel(x, y).expect("inside");
        let data = (from[1]..to[1]).flat_map(|y| (from[0]..to[0]).map(move |x| pixel(x, y)));
        Picture::new(to[0] - from[0], to[1] - from[1], data.collect())
            .and_then(|q| q.part_of(from, [W, H]))
            .expect("a part")
    };
    let first = cut(&picture(0.0), RegionTracker::window(&OUTLINE, 12.0));
    let mut t = RegionTracker::new(&first, &OUTLINE, Motion::Turn, 12.0).expect("detail");
    let next = cut(&picture(1.0), t.next_window());
    let (warp, _) = t.next(&next).expect("there");
    for p in OUTLINE {
        let (a, b) = (warp.map(p), through(&of(1.0), p));
        assert!((a[0] - b[0]).hypot(a[1] - b[1]) < 0.1, "{a:?} {b:?}");
        // A short step goes where the place beside it goes.
        let d = warp.step(p, [0.01, 0.02]);
        let q = warp.map([p[0] + 0.01, p[1] + 0.02]);
        assert!((a[0] + d[0] - q[0]).hypot(a[1] + d[1] - q[1]) < 1e-5);
    }
}

#[test]
fn what_cannot_be_followed_is_said() {
    let grey = Picture::new(W, H, vec![[0.5; 3]; W * H]).expect("a picture");
    let new = |p: &Picture, o: &[[f64; 2]]| RegionTracker::new(p, o, Motion::Turn, 20.0).err();
    assert_eq!(new(&grey, &OUTLINE), Some(Lost::Plain));
    let still = film(|p| p, [0.0; 2], |_, v| v);
    let away = OUTLINE.map(|p| [p[0] + 900.0, p[1]]);
    assert_eq!(new(&still, &away), Some(Lost::Outside));
    assert_eq!(new(&still, &OUTLINE[..2]), Some(Lost::Plain));
    assert_eq!(new(&still, &[[f64::NAN; 2]; 4]), Some(Lost::Plain));

    let mut t = RegionTracker::new(&still, &OUTLINE, Motion::Turn, 20.0).expect("detail");
    let other = film(|_| [0.0; 2], [300.0, 100.0], |_, v| v);
    assert_eq!(t.next(&other).err(), Some(Lost::Gone));
    assert_eq!(t.next(&grey).err(), Some(Lost::Gone));
    // It is still known where it was.
    assert!(t.next(&still).is_ok());
}

#[test]
#[ignore = "a measurement"]
fn how_long_a_step_takes() {
    let still = film(|p| p, [0.0; 2], |_, v| v);
    for motion in [
        Motion::Place,
        Motion::Turn,
        Motion::Lean,
        Motion::Perspective,
    ] {
        for reach in [20.0, 72.0] {
            let mut t = RegionTracker::new(&still, &OUTLINE, motion, reach).expect("detail");
            let start = std::time::Instant::now();
            (0..20).for_each(|_| assert!(t.next(&still).is_ok()));
            println!("{motion:?} {reach}: {:?}", start.elapsed() / 20);
        }
    }
}
