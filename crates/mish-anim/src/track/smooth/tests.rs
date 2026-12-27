// SPDX-License-Identifier: GPL-3.0-only

use super::*;
use mish_core::layer::LayerKind;
use mish_core::project::{CompSettings, MotionBlur};
use mish_core::time::FrameRate;

const FILM: Id = Id(2);
const SIZE: [f64; 2] = [640.0, 360.0];
const HOW: Smooth = Smooth {
    still: false,
    seconds: 1.0,
    rotation: true,
    scale: true,
    fill: false,
    most: 1.3,
};

fn at(f: i64) -> Time {
    FrameRate::FPS_25.frame_to_time(f)
}

fn comp() -> Comp {
    let settings = CompSettings {
        width: 640,
        height: 360,
        pixel_aspect: [1, 1],
        frame_rate: FrameRate::FPS_25,
        duration: at(200),
        start_time: Time::ZERO,
        background: [0.0; 3],
        motion_blur: MotionBlur::default(),
    };
    let mut c = Comp::new(settings);
    let kind = LayerKind::Footage { item: Id(9) };
    c.layers
        .insert(FILM, Layer::new("Film", kind, Time::ZERO, at(200)));
    c.order.push_back(FILM);
    c
}

/// Turned by `d` degrees and grown around the middle of the picture, and moved.
fn stand(f: i64, d: f64, grown: f64, by: [f64; 2]) -> Seen {
    let (s, c) = d.to_radians().sin_cos();
    let turn = [grown * c, grown * s];
    let m = [320.0, 180.0];
    Seen {
        time: at(f),
        turn,
        shift: [
            m[0] + by[0] - turn[0] * m[0] + turn[1] * m[1],
            m[1] + by[1] - turn[1] * m[0] - turn[0] * m[1],
        ],
        cut: f == 0,
    }
}

/// From -1 to 1, by chance but always the same.
fn chance(f: i64, n: u64) -> f64 {
    let x = (f as u64 * 31 + n * 1009 + 7).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let x = (x ^ (x >> 31)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    (x >> 33) as f64 / (1u64 << 30) as f64 - 1.0
}

fn shaken(f: i64, pan: f64) -> Seen {
    let by = [pan * f as f64 + 8.0 * chance(f, 1), 6.0 * chance(f, 2)];
    stand(f, 1.0 * chance(f, 3), 1.0 + 0.01 * chance(f, 4), by)
}

fn applied(mut c: Comp, seen: &[Seen], how: Smooth, now: i64) -> (Comp, Held) {
    let held = smooth(&c, FILM, seen, SIZE, how, at(now)).expect("smooth");
    let l = c.layers.get_mut(&FILM).expect("film");
    for (path, p) in &held.props {
        l.props.insert(path, p.clone());
    }
    (c, held)
}

/// Where a thing of the first frame is in the composition.
fn thing(c: &Comp, s: &Seen, p: [f64; 2]) -> [f64; 2] {
    let ([a, b], [x, y]) = (s.turn, s.shift);
    let q = [a * p[0] - b * p[1] + x, b * p[0] + a * p[1] + y];
    let t = comp_time(&c.layers[&FILM], s.time);
    to_comp(&flat(&world_matrix(c, FILM, t)), q)
}

/// How much things jump from frame to frame, at the most, beside going on as they did.
fn jumps(c: &Comp, seen: &[Seen]) -> f64 {
    let mut worst: f64 = 0.0;
    for w in seen.windows(3) {
        for p in [[0.0, 0.0], [640.0, 0.0], [320.0, 180.0], [640.0, 360.0]] {
            let [a, b, d] = [0, 1, 2].map(|i| thing(c, &w[i], p));
            let off = [0, 1].map(|i| a[i] - 2.0 * b[i] + d[i]);
            worst = worst.max(off[0].hypot(off[1]));
        }
    }
    worst
}

fn covered(c: &Comp) -> f64 {
    let mut worst: f64 = 0.0;
    for f in 0..100 {
        let m = flat(&world_matrix(c, FILM, at(f)));
        for corner in [[0.0, 0.0], [640.0, 0.0], [0.0, 360.0], [640.0, 360.0]] {
            let q = back(&m, corner).expect("not flat");
            for i in 0..2 {
                worst = worst.max(-q[i]).max(q[i] - SIZE[i]);
            }
        }
    }
    worst
}

#[test]
fn shaking_goes_and_a_pan_stays() {
    let steady: Vec<Seen> = (0..100)
        .map(|f| stand(f, 0.0, 1.0, [-4.0 * f as f64, 0.0]))
        .collect();
    // A camera that does not shake is left alone, up to the ends.
    let (now, _) = applied(comp(), &steady, HOW, 0);
    for s in &steady {
        let (a, b) = (
            thing(&now, s, [320.0, 180.0]),
            thing(&comp(), s, [320.0, 180.0]),
        );
        assert!((a[0] - b[0]).hypot(a[1] - b[1]) < 1e-6);
    }
    let seen: Vec<Seen> = (0..100).map(|f| shaken(f, -4.0)).collect();
    let before = jumps(&comp(), &seen);
    let (now, _) = applied(comp(), &seen, HOW, 0);
    let after = jumps(&now, &seen);
    println!("jumps: {before:.1} px, then {after:.2} px");
    assert!(before > 25.0 && after < 0.5, "{before} {after}");
    // And it is where the pan would have it, but for what is left of slow shaking.
    for (s, p) in seen.iter().zip(&steady).skip(10).take(80) {
        let (a, b) = (
            thing(&now, s, [320.0, 180.0]),
            thing(&comp(), p, [320.0, 180.0]),
        );
        let e = (a[0] - b[0]).hypot(a[1] - b[1]);
        assert!(e < 5.0, "{e}");
    }
}

#[test]
fn a_camera_that_stands_moves_nothing_in_each_shot() {
    let mut seen: Vec<Seen> = (0..100).map(|f| shaken(f, 0.0)).collect();
    seen[60].cut = true;
    // Turned, grown, mirrored and going by its own keyframes: these stay.
    for side in [100.0, -100.0] {
        let mut c = comp();
        let l = c.layers.get_mut(&FILM).expect("film");
        let mut set = |name: &str, v: Value| {
            let p = path(&[props::TRANSFORM, name]);
            l.props.get_mut(&p).expect("there").value = v;
        };
        set(props::SCALE, Value::Vec3([1.2 * side, 120.0, 100.0]));
        set(props::ROTATION_Z, Value::Scalar(20.0));
        let how = Smooth { still: true, ..HOW };
        let (now, _) = applied(c.clone(), &seen, how, 30);
        for p in [[0.0, 0.0], [600.0, 300.0]] {
            for (shot, from) in [(0..60, 30), (60..100, 60)] {
                let to = thing(&c, &seen[from], p);
                for f in shot {
                    let a = thing(&now, &seen[f], p);
                    let e = (a[0] - to[0]).hypot(a[1] - to[1]);
                    assert!(e < 1e-6, "{e} at {f}");
                }
            }
        }
    }
}

#[test]
fn edges_are_hidden_with_no_more_than_is_allowed() {
    let how = Smooth { fill: true, ..HOW };
    let seen: Vec<Seen> = (0..100).map(|f| shaken(f, 0.0)).collect();
    let (now, held) = applied(comp(), &seen, how, 0);
    assert!(held.larger > 1.01 && held.larger < 1.15, "{}", held.larger);
    assert!(!held.open && covered(&now) <= 0.0);
    let after = jumps(&now, &seen);
    assert!(after < 0.5, "{after} at {}", held.larger);

    // The camera is torn aside in half a second: to follow slowly would take far too much.
    let torn = |f: i64| {
        let x = ((f - 45) as f64 / 13.0).clamp(0.0, 1.0);
        -900.0 * x * x * (3.0 - 2.0 * x)
    };
    let seen: Vec<Seen> = (0..100)
        .map(|f| stand(f, 0.0, 1.0, [torn(f), 5.0 * chance(f, 1)]))
        .collect();
    for (most, still) in [(1.2, false), (1.5, false), (1.2, true)] {
        let how = Smooth { most, still, ..how };
        let (now, held) = applied(comp(), &seen, how, 0);
        assert!(held.larger <= most * 1.001, "{}", held.larger);
        assert!(!held.open && covered(&now) <= 1e-6);
        // The hand is still taken out before that.
        let (a, b) = (jumps(&comp(), &seen[..35]), jumps(&now, &seen[..35]));
        println!("{most} {still}: {a:.1} px, then {b:.2} px");
        assert!(b < 1.5, "{b}");
    }
}

#[test]
fn what_cannot_be_is_refused() {
    let c = comp();
    let ask = |c: &Comp, s: &[Seen]| smooth(c, FILM, s, SIZE, HOW, at(0)).err();
    let one = stand(0, 0.0, 1.0, [0.0; 2]);
    assert_eq!(ask(&c, &[]), Some(Refused::Nothing));
    assert_eq!(ask(&c, &[one]), Some(Refused::Nothing));
    let bad = Seen {
        turn: [0.0; 2],
        ..one
    };
    assert_eq!(ask(&c, &[one, bad]), Some(Refused::Nothing));
}
