// SPDX-License-Identifier: GPL-3.0-only
//! The shaking of a camera taken out of a film, or all of its movement.
//!
//! For each frame it is worked out where the middle of its picture was in the frames around it,
//! and how those were turned and sized against it. A line through these, the near ones counting
//! for most, says where it is to be. So a steady pan stays as it is, up to its ends.

use super::*;
use mish_core::time::FLICKS_PER_SECOND;

/// Where the things of the first frame after a cut are in one frame of a film: turned and sized
/// by a complex number, then moved; in pixels of the film.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seen {
    /// Of the layer.
    pub time: Time,
    pub turn: [f64; 2],
    pub shift: [f64; 2],
    /// Nothing goes on from the frame before.
    pub cut: bool,
}

/// What is to be left of the movement.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Smooth {
    /// Nothing at all: as if the camera stood.
    pub still: bool,
    /// Of what is quicker than about this, nothing.
    pub seconds: f64,
    pub rotation: bool,
    pub scale: bool,
    pub fill: bool,
    /// The film is made larger by no more than this to hide its edges. Where that is not enough,
    /// more of the movement is left.
    pub most: f64,
}

/// What is done to one frame, around the middle of its picture, in pixels of the film.
#[derive(Clone, Copy, Debug, Default)]
struct Change {
    by: [f64; 2],
    angle: f64,
    /// The logarithm.
    size: f64,
}

impl Change {
    /// On the way to another one.
    fn toward(self, to: Change, k: f64) -> Change {
        let of = |a: f64, b: f64| a + (b - a) * k;
        Change {
            by: [0, 1].map(|i| of(self.by[i], to.by[i])),
            angle: of(self.angle, to.angle),
            size: of(self.size, to.size),
        }
    }
}

/// A frame against its whole shot.
struct Frame {
    seconds: f64,
    seen: Seen,
    /// Radians, going on past a whole turn, and the logarithm of the size.
    angle: f64,
    size: f64,
}

/// Where the middle of the picture in `a` is in `b`, and how it is turned and sized there.
fn between(a: &Frame, b: &Frame, middle: [f64; 2]) -> Change {
    let mul = |[a, b]: [f64; 2], [c, d]: [f64; 2]| [a * c - b * d, a * d + b * c];
    let [x, y] = a.seen.turn;
    let long = x * x + y * y;
    let from = [0, 1].map(|i| middle[i] - a.seen.shift[i]);
    let there = mul(b.seen.turn, mul(from, [x / long, -y / long]));
    Change {
        by: [0, 1].map(|i| there[i] + b.seen.shift[i] - middle[i]),
        angle: b.angle - a.angle,
        size: b.size - a.size,
    }
}

/// How much something so far away counts.
fn near(x: f64, wide: f64) -> f64 {
    (-0.5 * (x / wide).powi(2)).exp()
}

/// The frames of a shot that count for one of them.
fn around(shot: &[Frame], i: usize, wide: f64) -> std::ops::Range<usize> {
    let far = |f: &Frame, to: f64| f.seconds - shot[i].seconds < to;
    let a = shot.partition_point(|f| far(f, -3.0 * wide));
    a..shot.partition_point(|f| far(f, 3.0 * wide)).max(i + 1)
}

/// The value here of the line that goes best through everything around.
fn smoothed(shot: &[Frame], i: usize, wide: f64, middle: [f64; 2]) -> Change {
    let mut s = [0.0; 3];
    let mut v = [[0.0; 2]; 4];
    for f in &shot[around(shot, i, wide)] {
        let x = f.seconds - shot[i].seconds;
        let w = near(x, wide);
        let c = between(&shot[i], f, middle);
        (0..3).for_each(|n| s[n] += w * x.powi(n as i32));
        for (v, y) in v.iter_mut().zip([c.by[0], c.by[1], c.angle, c.size]) {
            v[0] += w * y;
            v[1] += w * x * y;
        }
    }
    let det = s[0] * s[2] - s[1] * s[1];
    let line = v.map(|[a, b]| {
        if det > 1e-9 * s[0] * s[0] {
            (s[2] * a - s[1] * b) / det
        } else {
            a / s[0]
        }
    });
    Change {
        by: [line[0], line[1]],
        angle: line[2],
        size: line[3],
    }
}

fn shots(layer: &Layer, seen: &[Seen]) -> Vec<Vec<Frame>> {
    let mut out: Vec<Vec<Frame>> = Vec::new();
    for s in seen {
        let ([a, b], turn) = (s.turn, std::f64::consts::TAU);
        let mut angle = b.atan2(a);
        let shot = match out.last_mut() {
            Some(shot) if !s.cut => shot,
            _ => {
                out.push(Vec::new());
                let last = out.len() - 1;
                &mut out[last]
            }
        };
        if let Some(before) = shot.last() {
            angle += ((before.angle - angle) / turn).round() * turn;
        }
        shot.push(Frame {
            seconds: comp_time(layer, s.time).0 as f64 / FLICKS_PER_SECOND as f64,
            seen: *s,
            angle,
            size: a.hypot(b).ln(),
        });
    }
    // Reversed layers show the last one first.
    for shot in &mut out {
        shot.sort_by(|a, b| a.seconds.total_cmp(&b.seconds));
    }
    out
}

/// The properties of the layer `source` with which its film is smooth, or stands as it is at
/// `now`; `film` is the size of its picture. What its keyframes do goes on.
pub fn smooth(
    comp: &Comp,
    source: Id,
    seen: &[Seen],
    film: [f64; 2],
    how: Smooth,
    now: Time,
) -> Result<Held, Refused> {
    let layer = movable(comp, source)?;
    let good = |s: &Seen| {
        let all = [s.turn, s.shift];
        all.iter().flatten().all(|v| v.is_finite()) && s.turn[0].hypot(s.turn[1]) > 1e-6
    };
    if seen.len() < 2 || !seen.iter().all(good) {
        return Err(Refused::Nothing);
    }
    let middle = film.map(|v| v / 2.0);
    let size = [comp.settings.width, comp.settings.height].map(f64::from);
    let now = now.0 as f64 / FLICKS_PER_SECOND as f64;
    let wide = how.seconds.clamp(0.02, 30.0);
    let wanted = |mut c: Change| {
        c.angle = if how.rotation { c.angle } else { 0.0 };
        c.size = if how.scale { c.size } else { 0.0 };
        c
    };
    let shots = shots(layer, seen);
    let moved = |f: &Frame, c: Change| {
        let t = comp_time(layer, f.seen.time);
        let m = flat(&world_matrix(comp, source, t));
        let at = to_comp(&m, middle);
        let to = [0, 1].map(|i| at[i] + m[0][i] * c.by[0] + m[1][i] * c.by[1]);
        let side = (m[0][0] * m[1][1] - m[1][0] * m[0][1]).signum();
        Moved {
            t,
            at,
            middle: at,
            to,
            angle: c.angle * side,
            grown: c.size.exp(),
        }
    };
    let needed = |f: &Frame, c: Change| moved(f, c).needs(comp, source, film, size);
    let mut most = f64::INFINITY;
    if how.fill {
        // What it takes without any of this is not counted: that is how it was put there.
        let mut before: f64 = 1.0;
        for f in shots.iter().flatten() {
            before = before.max(needed(f, Change::default())?);
        }
        most = (before * how.most.max(1.0)).min(LARGEST);
    }
    let mut moves = Vec::with_capacity(seen.len());
    for shot in &shots {
        let by = |wide: f64| -> Vec<Change> {
            let all = 0..shot.len();
            all.map(|i| wanted(smoothed(shot, i, wide, middle)))
                .collect()
        };
        let mut goal = if how.still {
            let stands = shot.iter().position(|f| (f.seconds - now).abs() < 1e-6);
            let to = &shot[stands.unwrap_or(0)];
            shot.iter()
                .map(|f| wanted(between(f, to, middle)))
                .collect()
        } else {
            by(wide)
        };
        let too_much = |c: &[Change]| -> Result<bool, Refused> {
            for (f, c) in shot.iter().zip(c) {
                if needed(f, *c)? > most {
                    return Ok(true);
                }
            }
            Ok(false)
        };
        if how.fill && too_much(&goal)? {
            // The quick shaking goes in any case, and then as much of the rest as there is room.
            let short = if how.still { SHORT } else { wide.min(SHORT) };
            let nothing = vec![Change::default(); shot.len()];
            let first = limited(shot, &nothing, &by(short), short / 2.0, most, needed)?;
            let wide = if how.still { 0.5 } else { wide / 2.0 };
            goal = limited(shot, &first, &goal, wide, most, needed)?;
        }
        moves.extend(shot.iter().zip(goal).map(|(f, c)| moved(f, c)));
    }
    hold(
        comp,
        source,
        film,
        &moves,
        [how.rotation, how.scale],
        how.fill,
    )
}

/// Seconds: what is quicker is a hand that shakes, and no turn of a camera.
const SHORT: f64 = 0.15;

/// As much of the way from one change to another as leaves the film no larger than `most`, with
/// more and less of it going over into each other slowly.
fn limited(
    shot: &[Frame],
    from: &[Change],
    to: &[Change],
    wide: f64,
    most: f64,
    needed: impl Fn(&Frame, Change) -> Result<f64, Refused>,
) -> Result<Vec<Change>, Refused> {
    let mut parts = Vec::with_capacity(shot.len());
    for (f, (a, b)) in shot.iter().zip(from.iter().zip(to)) {
        parts.push(largest_part(|k| needed(f, a.toward(*b, k)), most)?);
    }
    let least = |i: usize| {
        let r = around(shot, i, wide);
        parts[r].iter().copied().fold(1.0, f64::min)
    };
    let low: Vec<f64> = (0..shot.len()).map(least).collect();
    let of = |i: usize| {
        // All that count here have this frame's own part among those they are the least of.
        let (mut sum, mut all) = (0.0, 0.0);
        for j in around(shot, i, wide) {
            if around(shot, j, wide).contains(&i) {
                let w = near(shot[j].seconds - shot[i].seconds, wide);
                sum += w * low[j];
                all += w;
            }
        }
        from[i].toward(to[i], sum / all)
    };
    Ok((0..shot.len()).map(of).collect())
}

/// The largest part of a change for which the film need not be larger than `most`.
fn largest_part(needed: impl Fn(f64) -> Result<f64, Refused>, most: f64) -> Result<f64, Refused> {
    if needed(1.0)? <= most {
        return Ok(1.0);
    }
    let (mut a, mut b) = (0.0, 1.0);
    for _ in 0..20 {
        let k = (a + b) / 2.0;
        if needed(k)? <= most {
            a = k;
        } else {
            b = k;
        }
    }
    Ok(a)
}

#[cfg(test)]
mod tests;
