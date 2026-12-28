// SPDX-License-Identifier: GPL-3.0-only
//! Keyframes changed with their motion in mind: one more that leaves it as it is, and one that
//! runs backwards.

use crate::curve;
use crate::eval::{segment_sides, tangents, value_at};
use mish_core::property::{Ease, Interp};
use mish_core::value::ValueKind;
use mish_core::{Keyframe, Property, Time};

/// Values that go from one keyframe to the next each on their own, in units of their own. The
/// others go from none to all of the way.
fn has_numbers(prop: &Property) -> bool {
    use ValueKind::*;
    !prop.spatial && matches!(prop.kind, Scalar | Vec2 | Vec3 | Color)
}

/// The keyframe `i` as it is in the same motion played backwards.
pub fn backwards(prop: &Property, i: usize) -> Keyframe {
    let mut k = prop.keys[i].clone();
    // A side that does not hold: only the way out of a keyframe does.
    let moving = |i: Interp| match i {
        Interp::Hold => Interp::Linear,
        other => other,
    };
    let held = i > 0 && prop.keys[i - 1].out_interp == Interp::Hold;
    let (inn, out) = (k.in_interp, k.out_interp);
    k.in_interp = moving(out);
    k.out_interp = if held { Interp::Hold } else { moving(inn) };
    std::mem::swap(&mut k.in_ease, &mut k.out_ease);
    std::mem::swap(&mut k.spatial_in, &mut k.spatial_out);
    if has_numbers(prop) {
        for e in k.in_ease.iter_mut().chain(&mut k.out_ease) {
            e.speed = -e.speed;
        }
    }
    k
}

/// What is smooth by itself, in time and on its path, follows the neighbours: with another one
/// next to it, it would change. Written out it stays as it is.
pub fn settle(prop: &mut Property, i: usize) {
    if prop.spatial && prop.keys[i].spatial_auto {
        let (inn, out) = tangents(prop, i);
        if let Some(k) = prop.keys.get_mut(i) {
            k.spatial_auto = false;
            (k.spatial_in, k.spatial_out) = (inn, out);
        }
    }
    if !prop.keys[i].auto_bezier {
        return;
    }
    let dims = prop.temporal_dims();
    let eases = |segment: usize, out: bool| -> Vec<Ease> {
        let sides = (0..dims).map(|d| segment_sides(prop, segment, d));
        let one = sides.map(|(a, b)| if out { a.ease } else { b.ease });
        one.collect()
    };
    let out = (i + 1 < prop.keys.len()).then(|| eases(i, true));
    let inn = i.checked_sub(1).map(|before| eases(before, false));
    if let Some(k) = prop.keys.get_mut(i) {
        k.auto_bezier = false;
        // At an end there is one side only, and the other goes on like it.
        k.out_ease = out.clone().or(inn.clone()).unwrap_or(k.out_ease.clone());
        k.in_ease = inn.or(out).unwrap_or(k.in_ease.clone());
    }
}

/// The property with a keyframe at `t` that has the value it has there. Where the values are
/// numbers, the motion before and after it stays as it was: exactly with influences of up to
/// 75 %, and nearly beyond them, as a part can need a handle that is longer than itself.
pub fn with_key(prop: &Property, t: Time) -> Property {
    let mut next = prop.clone();
    if prop.key_at(t).is_some() {
        return next;
    }
    let dims = prop.temporal_dims();
    let mut key = Keyframe::linear(t, value_at(prop, t), dims);
    key.spatial_auto = prop.spatial;
    let i = prop.keys.iter().filter(|k| k.time < t).count();
    let n = prop.keys.len();
    if i == 0 || i == n {
        // Out of the motion nothing changes, and from here to it neither.
        if n > 0 && has_numbers(prop) {
            let end = if i == 0 { 0 } else { n - 1 };
            settle(&mut next, end);
            if let Some(k) = next.keys.get_mut(end) {
                let side = if i == 0 {
                    &mut k.in_ease
                } else {
                    &mut k.out_ease
                };
                side.iter_mut().for_each(|e| e.speed = 0.0);
            }
        }
        next.set_key(key);
        return next;
    }
    if has_numbers(prop) {
        settle(&mut next, i - 1);
        settle(&mut next, i);
    }
    let (a, b) = (&prop.keys[i - 1], &prop.keys[i]);
    if a.out_interp == Interp::Hold {
        key.out_interp = Interp::Hold;
        next.set_key(key);
        return next;
    }
    let linear = a.out_interp == Interp::Linear && b.in_interp != Interp::Bezier;
    if linear {
        next.set_key(key);
        return next;
    }
    key.in_interp = Interp::Bezier;
    key.out_interp = Interp::Bezier;
    key.continuous = true;
    if !has_numbers(prop) {
        key.auto_bezier = true;
        next.set_key(key);
        return next;
    }
    let seconds = |x: Time, y: Time| Time(y.0 - x.0).as_seconds_f64();
    let (dur, x) = (seconds(a.time, b.time), seconds(a.time, t));
    let (from, to) = (a.value.components(), b.value.components());
    let (mut out, mut inn) = (Vec::with_capacity(dims), Vec::with_capacity(dims));
    for d in 0..dims {
        let (o, n) = segment_sides(prop, i - 1, d);
        let parts = curve::split(from[d], to[d], dur, x, o, n);
        out.push(parts[0]);
        key.in_ease[d] = parts[1];
        key.out_ease[d] = parts[2];
        inn.push(parts[3]);
    }
    if let Some(k) = next.keys.get_mut(i - 1) {
        k.out_interp = Interp::Bezier;
        k.out_ease = out;
    }
    if let Some(k) = next.keys.get_mut(i) {
        k.in_interp = Interp::Bezier;
        k.in_ease = inn;
    }
    next.set_key(key);
    next
}

#[cfg(test)]
mod tests {
    use super::*;
    use mish_core::Value;
    use mish_core::time::FLICKS_PER_SECOND as S;

    /// Numbers that look like chance and are the same in every run.
    struct Rng(u64);

    impl Rng {
        fn new(seed: u64) -> Rng {
            Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
        }

        fn below(&mut self, n: u64) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 >> 11) % n
        }

        fn f64(&mut self, low: f64, high: f64) -> f64 {
            low + (high - low) * self.below(1 << 30) as f64 / (1u64 << 30) as f64
        }
    }

    fn key(t: f64, v: [f64; 2]) -> Keyframe {
        Keyframe::linear(Time((t * S as f64) as i64), Value::Vec2(v), 2)
    }

    /// Keyframes of every kind, with speeds and influences of their own.
    fn motion(rng: &mut Rng, n: usize, longest: f64) -> Property {
        let mut p = Property::new(Value::Vec2([0.0; 2]));
        for i in 0..n {
            let mut v = || rng.f64(-100.0, 100.0);
            let mut k = key(i as f64, [v(), v()]);
            for e in k.in_ease.iter_mut().chain(&mut k.out_ease) {
                *e = Ease::new(rng.f64(-200.0, 200.0), rng.f64(0.05, longest));
            }
            let mut interp = || match rng.below(5) {
                0 => Interp::Linear,
                1 => Interp::Hold,
                _ => Interp::Bezier,
            };
            k.in_interp = interp();
            k.out_interp = interp();
            k.auto_bezier = rng.below(4) == 0;
            p.set_key(k);
        }
        p
    }

    fn off(a: &Value, b: &Value) -> f64 {
        let (a, b) = (a.components(), b.components());
        let apart = a.iter().zip(&b).map(|(x, y)| (x - y).abs());
        apart.fold(0.0, f64::max)
    }

    #[test]
    fn one_more_keyframe_leaves_the_motion_as_it_is() {
        let mut rng = Rng::new(7);
        for (longest, most) in [(0.75, 1e-4), (1.0, 1.0)] {
            for round in 0..200 {
                let p = motion(&mut rng, 4, longest);
                let t = Time((rng.f64(-0.5, 3.5) * S as f64) as i64);
                let more = with_key(&p, t);
                assert_eq!(more.keys.len(), 5);
                for s in -40..=160 {
                    let at = Time(s * S / 40);
                    let d = off(&value_at(&p, at), &value_at(&more, at));
                    assert!(d < most, "round {round}, {t:?}, at {s}: {d} off");
                }
            }
        }
        // One that is there stays as it is.
        let p = motion(&mut rng, 3, 1.0);
        assert_eq!(with_key(&p, p.keys[1].time), p);
    }

    #[test]
    fn backwards_every_moment_is_the_mirrored_one() {
        let mut rng = Rng::new(11);
        for round in 0..200 {
            let p = motion(&mut rng, 4, 1.0);
            let end = p.keys[3].time.0;
            let mut back = Property::new(p.value.clone());
            for i in 0..4 {
                let mut k = backwards(&p, i);
                k.time = Time(end - k.time.0);
                back.set_key(k);
            }
            for s in 0..120 {
                // Between keyframes: a value that is held jumps on one of them.
                let at = Time(s * S / 40 + 1000);
                let i = p.keys.iter().filter(|k| k.time < at).count();
                let is = value_at(&back, Time(end - at.0));
                let was = match p.keys[i - 1].out_interp {
                    // What was held until the next one is that one held until this.
                    Interp::Hold => p.keys[i].value.clone(),
                    _ => value_at(&p, at),
                };
                assert!(
                    off(&was, &is) < 1e-4,
                    "round {round}, at {s}: {was:?}, {is:?}"
                );
            }
        }
    }
}
