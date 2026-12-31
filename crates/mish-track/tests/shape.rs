// SPDX-License-Identifier: GPL-3.0-only
//! Outlines that change their shape, in pictures made by formula, so that the answer is known.

use mish_track::{Lost, Picture, ShapeTracker};

const W: usize = 480;
const H: usize = 270;
type Place = [f64; 2];
type Colour = [f64; 3];

/// Uneven waves, which look the same nowhere.
fn waves(p: Place, seed: f64) -> Colour {
    [0.0, 1.0, 2.0].map(|c| {
        let one = |k: f64| {
            let a = seed * 3.1 + k * 2.399 + c * 0.7;
            let f = 0.035 + 0.021 * k;
            (f * (p[0] * a.cos() + p[1] * a.sin()) + a * 5.0).sin()
        };
        0.5 + 0.13 * (one(1.0) + one(2.0) + one(3.0))
    })
}

/// A pixel is as much of a thing as it covers: where its corners differ, from 4 x 4 places in it.
fn picture(colour: impl Fn(Place) -> Colour) -> Picture {
    seen(colour, |_, v| v)
}

/// The same with something done to every pixel, by its place.
fn seen(colour: impl Fn(Place) -> Colour, after: impl Fn(Place, Colour) -> Colour) -> Picture {
    let corner = |i: usize| colour([(i % (W + 1)) as f64, (i / (W + 1)) as f64]);
    let corners: Vec<Colour> = (0..(W + 1) * (H + 1)).map(corner).collect();
    let covered = |i: usize| {
        let (x, y) = (i % W, i / W);
        let at = y * (W + 1) + x;
        let four = [at, at + 1, at + W + 1, at + W + 2].map(|i| corners[i]);
        let mean = [0, 1, 2].map(|c| four.iter().map(|v| v[c]).sum::<f64>() / 4.0);
        let near = |v: &Colour| (0..3).all(|c| (v[c] - mean[c]).abs() < 0.03);
        if four.iter().all(near) {
            return mean;
        }
        let mut sum = [0.0; 3];
        for n in 0..16 {
            let of = |n: usize| (n as f64 + 0.5) / 4.0;
            let v = colour([x as f64 + of(n % 4), y as f64 + of(n / 4)]);
            (0..3).for_each(|c| sum[c] += v[c] / 16.0);
        }
        sum
    };
    let pixel = |i: usize| {
        let p = [(i % W) as f64, (i / W) as f64];
        after(p, covered(i)).map(|v| v as f32)
    };
    Picture::new(W, H, (0..W * H).map(pixel).collect()).expect("a picture")
}

/// Something soft, by how far its edge is from its middle in every direction.
#[derive(Clone, Copy)]
struct Blob {
    step: Place,
    turn: f64,
    /// How much the edge goes in and out, two, three and five times around.
    bend: [f64; 3],
}

impl Blob {
    const SIZE: f64 = 62.0;

    fn middle(&self, f: f64) -> Place {
        [200.0 + self.step[0] * f, 135.0 + self.step[1] * f]
    }

    fn far(&self, f: f64, a: f64) -> f64 {
        let a = a - self.turn * f;
        let t = f / 30.0;
        let two = self.bend[0] * ((2.0 * a + 2.0 * t).cos() - (2.0 * a).cos() + 0.3 * t);
        let three = self.bend[1] * t * (3.0 * a + 1.0).sin();
        let five = self.bend[2] * (t * 4.0).sin() * (5.0 * a).cos();
        Blob::SIZE * (1.0 + 0.12 * (2.0 * a).cos() + two + three + five)
    }

    /// Where a place of the picture is in the thing as it was at first, if it is in it.
    fn own(&self, f: f64, p: Place) -> Option<Place> {
        let m = self.middle(f);
        let d = [p[0] - m[0], p[1] - m[1]];
        let a = d[1].atan2(d[0]);
        let part = d[0].hypot(d[1]) / self.far(f, a);
        let first = part * self.far(0.0, a - self.turn * f);
        let a = a - self.turn * f;
        (part <= 1.0).then(|| [first * a.cos(), first * a.sin()])
    }

    fn outline(&self, f: f64, n: usize) -> Vec<Place> {
        let m = self.middle(f);
        let at = |i: usize| {
            let a = i as f64 / n as f64 * std::f64::consts::TAU;
            let r = self.far(f, a);
            [m[0] + r * a.cos(), m[1] + r * a.sin()]
        };
        (0..n).map(at).collect()
    }

    /// How far an outline is from the real one, by places: usually and at most.
    fn off(&self, f: f64, outline: &[Place]) -> [f64; 2] {
        let real = self.outline(f, 720);
        let far = |p: &Place| {
            let to = |q: &Place| (p[0] - q[0]).hypot(p[1] - q[1]);
            real.iter().map(to).fold(f64::INFINITY, f64::min)
        };
        let all: Vec<f64> = outline.iter().map(far).collect();
        let mean = all.iter().sum::<f64>() / all.len() as f64;
        [mean, all.iter().copied().fold(0.0, f64::max)]
    }
}

fn behind(f: f64, p: Place) -> Colour {
    waves([p[0] + 1.5 * f, p[1] - 0.7 * f], 2.0)
}

/// Follows it over so many frames; how far off it is at the worst of them.
fn worst(blob: Blob, frames: usize, colour: impl Fn(f64, Place) -> Colour) -> [f64; 2] {
    worst_seen(blob, frames, colour, |_, _, v| v)
}

fn worst_seen(
    blob: Blob,
    frames: usize,
    colour: impl Fn(f64, Place) -> Colour,
    after: impl Fn(f64, Place, Colour) -> Colour,
) -> [f64; 2] {
    let film = |f: usize| seen(|p| colour(f as f64, p), |p, v| after(f as f64, p, v));
    let first = blob.outline(0.0, 96);
    let mut t = ShapeTracker::new(film(0), &first, 20.0).expect("something to see");
    let mut worst: [f64; 2] = [0.0; 2];
    for f in 1..=frames {
        let (now, sure) = t.next(film(f)).unwrap_or_else(|e| panic!("{e:?} at {f}"));
        assert!((0.6..=1.0).contains(&sure), "{sure} at {f}");
        let off = blob.off(f as f64, &now);
        worst = [worst[0].max(off[0]), worst[1].max(off[1])];
    }
    worst
}

const SOFT: Blob = Blob {
    step: [2.2, -0.6],
    turn: 0.006,
    bend: [0.14, 0.16, 0.05],
};

fn grain(f: f64, p: Place, c: usize) -> f64 {
    let n = (f as u64 * 7919 + p[0] as u64 * 104_729 + p[1] as u64 * 1_299_709 + c as u64)
        .wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let n = (n ^ (n >> 29)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    ((n >> 40) as f64 / (1u64 << 24) as f64 - 0.5) * 0.06
}

#[test]
fn a_thing_with_a_picture_on_it_changes_its_shape() {
    let e = worst(SOFT, 30, |f, p| match SOFT.own(f, p) {
        Some(q) => waves(q, 1.0),
        None => behind(f, p),
    });
    println!("with a picture: {e:.3?} px");
    assert!(e[0] < 0.5 && e[1] < 2.0, "{e:?}");
}

#[test]
fn a_thing_of_one_colour_is_followed_by_its_edge() {
    let e = worst(SOFT, 30, |f, p| match SOFT.own(f, p) {
        Some(_) => [0.85, 0.2, 0.15],
        None => behind(f, p),
    });
    println!("one colour: {e:.3?} px");
    assert!(e[0] < 0.5 && e[1] < 2.0, "{e:?}");
}

#[test]
fn light_and_grain_do_not_matter() {
    let own = |f: f64, p: Place| match SOFT.own(f, p) {
        Some(q) => waves(q, 1.0),
        None => behind(f, p),
    };
    let e = worst_seen(SOFT, 30, own, |f, p, v| {
        [0, 1, 2].map(|c| v[c] * (1.0 - 0.008 * f) + 0.002 * f + grain(f, p, c))
    });
    println!("light and grain: {e:.3?} px");
    assert!(e[0] < 0.7 && e[1] < 2.5, "{e:?}");
}

#[test]
fn a_bar_that_goes_across_does_not_take_it_along() {
    let e = worst(SOFT, 30, |f, p| {
        let x = 60.0 + 12.0 * f;
        match SOFT.own(f, p) {
            _ if p[0] > x && p[0] < x + 24.0 => [0.1, 0.12, 0.1],
            Some(q) => waves(q, 1.0),
            None => behind(f, p),
        }
    });
    println!("behind a bar: {e:.3?} px");
    assert!(e[0] < 1.0 && e[1] < 4.0, "{e:?}");
}

#[test]
fn what_cannot_be_followed_is_said() {
    let grey = || Picture::new(W, H, vec![[0.5; 3]; W * H]).expect("a picture");
    let first = SOFT.outline(0.0, 48);
    let new = |p: Picture, o: &[Place]| ShapeTracker::new(p, o, 20.0).err();
    assert_eq!(new(grey(), &first), Some(Lost::Plain));
    assert_eq!(new(grey(), &first[..2]), Some(Lost::Plain));
    assert_eq!(new(grey(), &[[f64::NAN; 2]; 4]), Some(Lost::Plain));
    let away: Vec<Place> = first.iter().map(|p| [p[0] + 900.0, p[1]]).collect();
    let film = |f: f64, seed: f64| {
        picture(|p| match SOFT.own(f, p) {
            Some(q) => waves(q, seed),
            None => behind(f, p),
        })
    };
    assert_eq!(new(film(0.0, 1.0), &away), Some(Lost::Outside));

    // Another scene, and nothing at all. It is still known where it was.
    let mut t = ShapeTracker::new(film(0.0, 1.0), &first, 20.0).expect("detail");
    let other = picture(|p| waves([p[0] * 1.3 + 90.0, p[1]], 7.0));
    assert_eq!(t.next(other).err(), Some(Lost::Gone));
    assert_eq!(t.next(grey()).err(), Some(Lost::Gone));
    assert!(t.next(film(1.0, 1.0)).is_ok());
}

/// The shapes the numbers in the code were not chosen by.
#[test]
#[ignore = "a measurement"]
fn many_shapes() {
    let blob = |n: usize| {
        let r = |k: usize| ((n * 7 + k * 13) as f64 * 1.618).fract() * 2.0 - 1.0;
        Blob {
            step: [3.5 * r(1), 1.2 * r(2)],
            turn: 0.03 * r(3),
            bend: [0.16 * r(4), 0.2 * r(5), 0.07 * r(6)],
        }
    };
    std::thread::scope(|s| {
        for n in 0..8 {
            s.spawn(move || {
                let b = blob(n);
                let seed = 3.0 + n as f64;
                let own = |f: f64, p: Place| b.own(f, p).map(|q| waves(q, seed));
                let on = worst(b, 30, |f, p| own(f, p).unwrap_or_else(|| behind(f, p)));
                let plain = |f, p| {
                    b.own(f, p)
                        .map_or_else(|| behind(f, p), |_| [0.2, 0.3, 0.8])
                };
                let plain = worst(b, 30, plain);
                let bar = worst(b, 30, |f, p| {
                    let x = 60.0 + 12.0 * f;
                    if p[0] > x && p[0] < x + 24.0 {
                        return [0.1, 0.12, 0.1];
                    }
                    own(f, p).unwrap_or_else(|| behind(f, p))
                });
                println!("{n}: with a picture {on:.2?}, one colour {plain:.2?}, a bar {bar:.2?}");
            });
        }
    });
}

/// A part of a 4K film with a thing of about a thousand pixels in it, as large as the tracker
/// looks at.
#[test]
#[ignore = "a measurement"]
fn how_long_a_step_takes() {
    for size in [1.0, 8.0] {
        let (w, h) = ((W as f64 * size) as usize, (H as f64 * size) as usize);
        let film = |f: f64| {
            let pixel = |i: usize| {
                let p = [(i % w) as f64 / size, (i / w) as f64 / size];
                let v = match SOFT.own(f, p) {
                    Some(q) => waves(q, 1.0),
                    None => behind(f, p),
                };
                v.map(|v| v as f32)
            };
            Picture::new(w, h, (0..w * h).map(pixel).collect()).expect("a picture")
        };
        let all: Vec<Picture> = (0..6).map(|f| film(f64::from(f) * 0.5)).collect();
        let first = SOFT.outline(0.0, 96);
        let first: Vec<Place> = first.iter().map(|p| p.map(|v| v * size)).collect();
        let reach = 20.0 * size.min(4.0);
        let mut t = ShapeTracker::new(all[0].clone(), &first, reach).expect("detail");
        let start = std::time::Instant::now();
        for p in &all[1..] {
            assert!(t.next(p.clone()).is_ok());
        }
        println!("{w}x{h}: {:?}", start.elapsed() / 5);
    }
}
