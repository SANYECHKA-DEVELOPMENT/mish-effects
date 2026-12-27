// SPDX-License-Identifier: GPL-3.0-only
//! Points are followed over pictures whose movement is known.

use mish_track::{Area, Lost, Picture, PointTracker};

const W: usize = 320;
const H: usize = 180;
const AREA: Area = Area {
    feature: [15.0, 15.0],
    reach: [24.0, 24.0],
};

/// A number from 0 to 1 that depends on nothing but these.
fn lot(x: i64, y: i64, seed: u64) -> f64 {
    let mut h = seed ^ (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h = (h ^ (h >> 31)).wrapping_mul(0xBF58_476D_1CE4_E5B9) ^ (y as u64);
    h = (h ^ (h >> 29)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((h ^ (h >> 32)) >> 11) as f64 / (1u64 << 53) as f64
}

/// Smooth spots about `size` across.
fn spots(x: f64, y: f64, size: f64, seed: u64) -> f64 {
    let (x, y) = (x / size, y / size);
    let (i, j) = (x.floor(), y.floor());
    let ease = |t: f64| t * t * (3.0 - 2.0 * t);
    let (u, v) = (ease(x - i), ease(y - j));
    let at = |a: i64, b: i64| lot(i as i64 + a, j as i64 + b, seed);
    let top = at(0, 0) * (1.0 - u) + at(1, 0) * u;
    let low = at(0, 1) * (1.0 - u) + at(1, 1) * u;
    top * (1.0 - v) + low * v
}

fn world(x: f64, y: f64) -> [f64; 3] {
    let fine = spots(x, y, 4.0, 1) * 0.35;
    let mid = spots(x, y, 11.0, 2) * 0.4;
    [0u64, 1, 2].map(|c| fine + mid + spots(x, y, 30.0, 3 + c) * 0.25)
}

/// How the world lies in a picture: turned by `turn`, `size` times as large, its point `from`
/// at `to`.
#[derive(Clone, Copy)]
struct View {
    from: [f64; 2],
    to: [f64; 2],
    turn: f64,
    size: f64,
}

fn moved(to: [f64; 2]) -> View {
    View {
        from: [160.0, 90.0],
        to,
        turn: 0.0,
        size: 1.0,
    }
}

/// Each pixel is what falls on all of it, as in a camera.
fn film(v: View, change: impl Fn([f64; 2], [f64; 3]) -> [f64; 3]) -> Picture {
    let (s, c) = v.turn.sin_cos();
    let mut data = Vec::new();
    for y in 0..H {
        for x in 0..W {
            let mut sum = [0.0; 3];
            for k in 0..4 {
                let q = [
                    x as f64 + (f64::from(k % 2) + 0.5) / 2.0,
                    y as f64 + (f64::from(k / 2) + 0.5) / 2.0,
                ];
                let d = [(q[0] - v.to[0]) / v.size, (q[1] - v.to[1]) / v.size];
                let w = world(
                    v.from[0] + d[0] * c + d[1] * s,
                    v.from[1] - d[0] * s + d[1] * c,
                );
                (0..3).for_each(|i| sum[i] += w[i] / 4.0);
            }
            data.push(change([x as f64, y as f64], sum).map(|v| {
                // Kept in bytes.
                ((v.clamp(0.0, 1.0) * 255.0).round() / 255.0) as f32
            }));
        }
    }
    Picture::new(W, H, data).expect("a picture")
}

fn plain(_: [f64; 2], v: [f64; 3]) -> [f64; 3] {
    v
}

/// The largest error over a film, in pixels.
fn follow(views: &[View], change: impl Fn(usize, [f64; 2], [f64; 3]) -> [f64; 3]) -> f64 {
    let first = film(views[0], |q, v| change(0, q, v));
    let mut t = PointTracker::new(&first, views[0].to, AREA).expect("something to follow");
    let mut worst = 0.0f64;
    for (i, v) in views.iter().enumerate().skip(1) {
        let f = t
            .next(&film(*v, |q, c| change(i, q, c)))
            .unwrap_or_else(|e| panic!("lost in picture {i}: {e:?}"));
        worst = worst.max((f.at[0] - v.to[0]).hypot(f.at[1] - v.to[1]));
    }
    worst
}

#[test]
fn a_moving_point_is_followed_between_the_pixels() {
    let views: Vec<View> = (0..60)
        .map(|i| f64::from(i) * 0.13)
        .map(|a| moved([160.0 + 70.0 * a.sin(), 90.0 + 30.0 * (1.7 * a).sin()]))
        .collect();
    let e = follow(&views, |_, _, v| v);
    println!("moving: {e:.4} px");
    assert!(e < 0.05, "{e}");
}

#[test]
fn it_may_turn_and_grow() {
    let views: Vec<View> = (0..60)
        .map(f64::from)
        .map(|i| View {
            turn: i * 0.03,
            size: 1.0 + i * 0.012,
            ..moved([120.0 + i * 1.37, 80.0 + i * 0.31])
        })
        .collect();
    let e = follow(&views, |_, _, v| v);
    println!("turning and growing: {e:.4} px");
    assert!(e < 0.2, "{e}");
}

#[test]
fn light_and_grain_do_not_matter() {
    let views: Vec<View> = (0..40)
        .map(f64::from)
        .map(|i| moved([130.0 + i * 1.61, 100.0 - i * 0.47]))
        .collect();
    let e = follow(&views, |i, q, v| {
        let light = 0.75 - 0.01 * i as f64;
        let grain = |c: u64| {
            let seed = 100 + 3 * i as u64 + c;
            let (x, y) = (q[0] as i64, q[1] as i64);
            (lot(x, y, seed) + lot(x, y, seed + 1000) - 1.0) * 0.05
        };
        [0, 1, 2].map(|c| v[c] * light + 0.05 + grain(c as u64))
    });
    println!("light and grain: {e:.4} px");
    assert!(e < 0.2, "{e}");
}

#[test]
fn a_leap_within_reach_is_found() {
    let first = film(moved([160.0, 90.0]), plain);
    let mut t = PointTracker::new(&first, [160.0, 90.0], AREA).expect("detail");
    let f = t.next(&film(moved([182.3, 70.6]), plain)).expect("found");
    assert!(
        (f.at[0] - 182.3).abs() < 0.05 && (f.at[1] - 70.6).abs() < 0.05,
        "{f:?}"
    );
    assert!(f.confidence > 0.95);
    // One further than that is not, and the next picture is looked at from the same place.
    let far = t.next(&film(moved([250.0, 70.6]), plain));
    assert_eq!(far, Err(Lost::Gone));
    assert!(t.next(&film(moved([180.0, 72.0]), plain)).is_ok());
}

#[test]
fn a_covered_point_is_lost_and_not_made_up() {
    let covered = |q: [f64; 2], v: [f64; 3]| {
        if (q[0] - 165.0).abs() < 30.0 {
            [0.2, 0.25, 0.3]
        } else {
            v
        }
    };
    let mut t =
        PointTracker::new(&film(moved([160.0, 90.0]), plain), [160.0, 90.0], AREA).expect("detail");
    let v = moved([161.0, 90.0]);
    assert_eq!(t.next(&film(v, covered)), Err(Lost::Gone));
    assert!(t.next(&film(v, plain)).is_ok());
}

#[test]
fn at_the_edge_of_the_picture_it_ends() {
    let mut t =
        PointTracker::new(&film(moved([22.0, 90.0]), plain), [22.0, 90.0], AREA).expect("detail");
    let mut end = None;
    for i in 1..12 {
        let x = 22.0 - 3.0 * f64::from(i);
        match t.next(&film(moved([x, 90.0]), plain)) {
            Ok(f) => assert!((f.at[0] - x).abs() < 0.2, "{x}: {f:?}"),
            Err(e) => {
                end = Some((x, e));
                break;
            }
        }
    }
    let (x, e) = end.expect("it cannot be followed outside");
    assert_eq!(e, Lost::Outside, "at {x}");
    assert!(x < 6.0, "given up at {x}");
}

#[test]
fn what_has_no_detail_is_refused() {
    let new = |f: &dyn Fn(usize, usize) -> f32, at| {
        let data = (0..W * H).map(|i| [f(i % W, i / W); 3]).collect();
        let p = Picture::new(W, H, data).expect("a picture");
        PointTracker::new(&p, at, AREA).err()
    };
    let middle = [160.0, 90.0];
    assert_eq!(new(&|_, _| 0.5, middle), Some(Lost::Plain));
    // An edge says nothing about how far along it something is.
    let edge = |x: usize, _: usize| if x < 160 { 0.2 } else { 0.8 };
    assert_eq!(new(&edge, middle), Some(Lost::Plain));
    let corner = |x: usize, y: usize| if x < 160 && y < 90 { 0.2 } else { 0.8 };
    assert_eq!(new(&corner, middle), None);
    assert_eq!(new(&corner, [-5.0, 90.0]), Some(Lost::Outside));
    assert_eq!(new(&corner, [f64::NAN, 90.0]), Some(Lost::Outside));
}

#[test]
fn sizes_out_of_the_ordinary_do_no_harm() {
    let p = film(moved([160.0, 90.0]), plain);
    for (feature, reach) in [(0.0, 0.0), (f64::NAN, f64::INFINITY), (150.0, 60.0)] {
        let area = Area {
            feature: [feature; 2],
            reach: [reach; 2],
        };
        let mut t = PointTracker::new(&p, [160.0, 90.0], area).expect("detail");
        let f = t.next(&p).expect("the same picture");
        assert!((f.at[0] - 160.0).abs() < 0.01, "{feature} {reach}: {f:?}");
    }
    assert_eq!(Picture::new(2, 2, vec![[0.0; 3]; 3]), None);
    assert_eq!(Picture::from_rgba8(1, 1, &[1, 2, 3]), None);
}

#[test]
fn the_part_around_the_point_is_enough() {
    let of = |to: [f64; 2]| film(moved(to), plain);
    let cut = |p: &Picture, near: [f64; 2]| {
        let far = AREA.window();
        let from = [0, 1].map(|i| (near[i] - far[i]).max(0.0) as usize);
        let to = [W, H];
        let to = [0, 1].map(|i| ((near[i] + far[i]).ceil() as usize).min(to[i]));
        let pixel = |x, y| p.pixel(x, y).expect("inside");
        let data = (from[1]..to[1]).flat_map(|y| (from[0]..to[0]).map(move |x| pixel(x, y)));
        Picture::new(to[0] - from[0], to[1] - from[1], data.collect())
            .and_then(|q| q.part_of(from, [W, H]))
            .expect("a part")
    };
    let (a, b) = (of([200.0, 90.0]), of([187.3, 99.8]));
    let at = [200.0, 90.0];
    let mut whole = PointTracker::new(&a, at, AREA).expect("detail");
    let mut part = PointTracker::new(&cut(&a, at), at, AREA).expect("detail");
    let (x, y) = (
        whole.next(&b).expect("there"),
        part.next(&cut(&b, at)).expect("there"),
    );
    assert!(
        (x.at[0] - y.at[0]).hypot(x.at[1] - y.at[1]) < 0.01,
        "{x:?} {y:?}"
    );
    assert!((y.at[0] - 187.3).abs() < 0.05);
    assert_eq!(cut(&a, at).part_of([300, 0], [W, H]), None);
}

#[test]
#[ignore = "a measurement"]
fn how_long_a_step_takes() {
    let p = film(moved([160.0, 90.0]), plain);
    for (f, r) in [
        (8.0, 16.0),
        (8.0, 32.0),
        (18.0, 36.0),
        (18.0, 72.0),
        (36.0, 72.0),
        (36.0, 144.0),
    ] {
        let area = Area {
            feature: [f; 2],
            reach: [r; 2],
        };
        let mut t = PointTracker::new(&p, [160.0, 90.0], area).expect("detail");
        let start = std::time::Instant::now();
        (0..20).for_each(|_| assert!(t.next(&p).is_ok()));
        println!("{f} {r}: {:?}", start.elapsed() / 20);
    }
}
