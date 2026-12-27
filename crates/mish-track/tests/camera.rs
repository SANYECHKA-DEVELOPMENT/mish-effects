// SPDX-License-Identifier: GPL-3.0-only
//! A camera that moves over a large picture made by formula.

use mish_track::{CameraTracker, Picture, Stand};

const W: usize = 480;
const H: usize = 270;

fn scene(p: [f64; 2], seed: f64) -> [f64; 3] {
    [0.0, 1.0, 2.0].map(|c| {
        let one = |k: f64| {
            let a = seed + k * 2.399 + c * 0.7;
            (0.017 * k * (p[0] * a.cos() + p[1] * a.sin()) + a * 5.0).sin()
        };
        0.5 + 0.08 * (1..=6).map(|k| one(f64::from(k))).sum::<f64>()
    })
}

/// Where the camera puts the things: a pan that goes far, with a hand that shakes.
fn stand(f: usize) -> Stand {
    let t = f as f64;
    let shake = |k: f64| (t * k).sin() * 3.0 + (t * k * 2.3 + 1.0).cos() * 2.0;
    let (turn, size) = ((shake(1.3) * 0.25).to_radians(), 1.0 + 0.002 * t);
    Stand {
        turn: [size * turn.cos(), size * turn.sin()],
        shift: [-9.0 * t + shake(1.9), 2.0 * t + shake(2.6)],
    }
}

fn shot(s: Stand, seed: f64, front: Option<f64>) -> Picture {
    let [a, b] = s.turn;
    let k = a * a + b * b;
    let pixel = |i: usize| {
        let p = [(i % W) as f64 + 0.5, (i / W) as f64 + 0.5];
        // Someone walks by, the other way.
        if front.is_some_and(|x| (p[0] - x).abs() < 60.0 && p[1] > 60.0) {
            let x = front.unwrap_or(0.0);
            return scene([p[0] - x, p[1]], 9.0).map(|v| (v * 0.7) as f32);
        }
        let d = [p[0] - s.shift[0], p[1] - s.shift[1]];
        let q = [(a * d[0] + b * d[1]) / k, (a * d[1] - b * d[0]) / k];
        scene(q, seed).map(|v| v as f32)
    };
    Picture::new(W, H, (0..W * H).map(pixel).collect()).expect("a picture")
}

/// How far apart two of them are for the things in frame `f`.
fn apart(f: usize, found: Stand, first: Stand) -> f64 {
    let real = stand(f);
    let ([a, b], mut worst) = (real.turn, 0.0f64);
    let k = a * a + b * b;
    for p in [[0.0, 0.0], [480.0, 0.0], [240.0, 135.0], [480.0, 270.0]] {
        let d = [p[0] - real.shift[0], p[1] - real.shift[1]];
        let q = [(a * d[0] + b * d[1]) / k, (a * d[1] - b * d[0]) / k];
        // The place in the first picture, and where it is found now.
        let r = found.map(first.map(q));
        worst = worst.max((r[0] - p[0]).hypot(r[1] - p[1]));
    }
    worst
}

#[test]
fn a_shaking_pan_is_known_though_nothing_of_the_first_picture_is_left() {
    for walker in [false, true] {
        let mut t = CameraTracker::new();
        let front = |f: usize| walker.then_some(40.0 + 8.0 * f as f64);
        assert_eq!(t.next(shot(stand(0), 1.0, front(0))), None);
        let mut worst: f64 = 0.0;
        for f in 1..80 {
            let found = t.next(shot(stand(f), 1.0, front(f)));
            let found = found.unwrap_or_else(|| panic!("a cut at {f}"));
            worst = worst.max(apart(f, found, stand(0)));
        }
        println!("walker {walker}: {worst:.3} px");
        assert!(worst < if walker { 1.0 } else { 0.3 }, "{worst}");
    }
}

#[test]
fn a_cut_and_an_empty_picture_begin_anew() {
    let mut t = CameraTracker::new();
    assert_eq!(t.next(shot(stand(0), 1.0, None)), None);
    assert!(t.next(shot(stand(1), 1.0, None)).is_some());
    assert_eq!(t.next(shot(stand(2), 4.0, None)), None);
    let found = t.next(shot(stand(3), 4.0, None)).expect("goes on");
    assert!(apart(3, found, stand(2)) < 0.1);
    let black = || Picture::new(W, H, vec![[0.0; 3]; W * H]).expect("a picture");
    assert_eq!(t.next(black()), None);
    assert_eq!(t.next(black()), None);
    assert_eq!(t.next(shot(stand(5), 1.0, None)), None);
    assert!(t.next(shot(stand(6), 1.0, None)).is_some());
}

#[test]
#[ignore = "a measurement"]
fn how_long_a_step_takes() {
    let shots: Vec<Picture> = (0..20).map(|f| shot(stand(f), 1.0, None)).collect();
    let mut t = CameraTracker::new();
    let start = std::time::Instant::now();
    for s in shots {
        let _ = t.next(s);
    }
    println!("{:?} a step", start.elapsed() / 20);
}
