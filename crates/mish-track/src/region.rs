// SPDX-License-Identifier: GPL-3.0-only
//! Following all that is inside an outline: a face, a sign, a wall. Unlike a point it can be
//! large, has no need of corners in one place, and tells how it turns, leans and recedes.
//!
//! It is compared with what it looked like at first. What does not fit, a hand before a face or
//! background inside the outline, counts for less, so that it does not pull the rest along.

use crate::picture::Picture;
use crate::point::Lost;
use crate::solve::solve;

/// How what is inside may change from picture to picture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Motion {
    /// It moves, and keeps its shape.
    Place,
    /// It also turns and gets nearer or farther.
    #[default]
    Turn,
    /// It also leans and is stretched.
    Lean,
    /// A flat thing seen from any side.
    Perspective,
}

/// Where things of the first picture are in another one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Warp {
    middle: [f64; 2],
    half: f64,
    /// Of the place to the right and down: at the middle, and for a step each way.
    m: [[f64; 3]; 2],
    /// How much nearer it is with a step each way.
    g: [f64; 2],
}

impl Warp {
    fn still(middle: [f64; 2], half: f64) -> Warp {
        let m = [[middle[0], half, 0.0], [middle[1], 0.0, half]];
        Warp {
            middle,
            half,
            m,
            g: [0.0; 2],
        }
    }

    /// Of a place in the outline's own measure, where its longer side goes from -1 to 1; with
    /// the number that both are divided by.
    fn of(&self, u: [f64; 2]) -> ([f64; 2], f64) {
        let w = 1.0 + self.g[0] * u[0] + self.g[1] * u[1];
        let q = self.m.map(|r| (r[0] + r[1] * u[0] + r[2] * u[1]) / w);
        (q, w)
    }

    fn own(&self, p: [f64; 2]) -> [f64; 2] {
        [0, 1].map(|i| (p[i] - self.middle[i]) / self.half)
    }

    /// Where a place of the first picture is.
    pub fn map(&self, p: [f64; 2]) -> [f64; 2] {
        self.of(self.own(p)).0
    }

    /// Where a short step from there goes.
    pub fn step(&self, p: [f64; 2], d: [f64; 2]) -> [f64; 2] {
        let u = self.own(p);
        let (q, w) = self.of(u);
        let d = d.map(|v| v / self.half);
        let turned = self.g[0] * d[0] + self.g[1] * d[1];
        [0, 1].map(|i| (self.m[i][1] * d[0] + self.m[i][2] * d[1] - q[i] * turned) / w)
    }

    /// How many times larger an area is there.
    fn area(&self, u: [f64; 2]) -> f64 {
        let p = [0, 1].map(|i| self.middle[i] + u[i] * self.half);
        let (a, b) = (self.step(p, [1.0, 0.0]), self.step(p, [0.0, 1.0]));
        a[0] * b[1] - a[1] * b[0]
    }

    /// Nothing real is squeezed flat, turned over or blown up from one picture to the next.
    fn is_like(&self, before: &Warp) -> bool {
        CORNERS.iter().all(|u| {
            let w = self.of(*u).1;
            let k = self.area(*u) / before.area(*u);
            w > 0.2 && w < 5.0 && k.is_finite() && k > 0.5 && k < 2.0
        })
    }
}

const CORNERS: [[f64; 2]; 4] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
/// The most samples along the longer side.
const SAMPLES: f64 = 64.0;
/// So many samples are the least to tell anything from.
const FEWEST: usize = 40;
pub(crate) const LEVELS: usize = 7;
/// Of the places that look right at first, this many are looked at closely.
const PLACES: usize = 4;
pub(crate) const KEEP: f64 = 0.85;
pub(crate) const LEAST: f64 = 0.65;
/// The part of the samples that has to fit, and to be in the picture.
pub(crate) const FITS: f64 = 0.4;
/// Values that differ by more than this are not the same thing, whatever the noise.
pub(crate) const NOISE: [f64; 2] = [0.008, 0.05];
/// The slope of values, a pixel, that is told from noise.
const SLOPE: f64 = 0.004;

#[derive(Debug)]
struct Sample {
    u: [f64; 2],
    value: [f32; 3],
}

/// What is inside looks like this, for every size of the picture.
type Look = Vec<Vec<Sample>>;

/// The pictures around it: softened, halved again and again, and where their corner is.
pub(crate) struct Around {
    levels: Vec<Picture>,
    corner: [f64; 2],
}

impl Around {
    /// The part of a picture between two corners, in so many sizes.
    pub(crate) fn new(picture: &Picture, [a, b]: [[f64; 2]; 2], count: usize) -> Around {
        let at = [0, 1].map(|i| (a[i] + b[i]) / 2.0);
        let far = [0, 1].map(|i| (b[i] - a[i]) / 2.0);
        let (part, corner) = picture.part(at, far, 1 << LEVELS);
        let mut levels = vec![part.soft()];
        while levels.len() < count {
            let next = levels[levels.len() - 1].half();
            levels.push(next);
        }
        Around { levels, corner }
    }

    pub(crate) fn at(&self, level: usize, q: [f64; 2]) -> Option<[[f32; 3]; 3]> {
        let k = size_of(level);
        let p = [0, 1].map(|i| (q[i] - self.corner[i]) / k);
        self.levels[level].at(p[0], p[1])
    }
}

pub(crate) fn size_of(level: usize) -> f64 {
    (1u32 << level) as f64
}

pub(crate) fn is_within(outline: &[[f64; 2]], p: [f64; 2]) -> bool {
    let mut inside = false;
    let mut a = outline[outline.len() - 1];
    for b in outline {
        if (a[1] > p[1]) != (b[1] > p[1])
            && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0])
        {
            inside = !inside;
        }
        a = *b;
    }
    inside
}

pub(crate) fn bounds(all: impl Iterator<Item = [f64; 2]>) -> [[f64; 2]; 2] {
    let none = [[f64::INFINITY; 2], [f64::NEG_INFINITY; 2]];
    all.fold(none, |[a, b], p| {
        [
            [a[0].min(p[0]), a[1].min(p[1])],
            [b[0].max(p[0]), b[1].max(p[1])],
        ]
    })
}

/// Follows what is inside an outline from picture to picture.
#[derive(Debug)]
pub struct RegionTracker {
    motion: Motion,
    reach: f64,
    outline: Vec<[f64; 2]>,
    first: Look,
    last: Look,
    now: Warp,
}

impl RegionTracker {
    /// The part of a picture that is looked at for what is inside `outline`, as the corner and
    /// the one opposite.
    pub fn window(outline: &[[f64; 2]], reach: f64) -> [[f64; 2]; 2] {
        let [a, b] = bounds(outline.iter().copied());
        let long = (b[0] - a[0]).max(b[1] - a[1]);
        // It may have grown, and coarse pixels need some room.
        let far = reach * 1.3 + long * 0.25 + 16.0;
        [a.map(|v| v - far), b.map(|v| v + far)]
    }

    /// The same for the picture after the last one.
    pub fn next_window(&self) -> [[f64; 2]; 2] {
        let now: Vec<[f64; 2]> = self.outline.iter().map(|p| self.now.map(*p)).collect();
        RegionTracker::window(&now, self.reach)
    }

    /// It is inside `outline` in this picture, which is the one to follow it from.
    pub fn new(
        picture: &Picture,
        outline: &[[f64; 2]],
        motion: Motion,
        reach: f64,
    ) -> Result<RegionTracker, Lost> {
        if outline.len() < 3 || outline.iter().flatten().any(|v| !v.is_finite()) {
            return Err(Lost::Plain);
        }
        let [a, b] = bounds(outline.iter().copied());
        let middle = [0, 1].map(|i| (a[i] + b[i]) / 2.0);
        let half = ((b[0] - a[0]).max(b[1] - a[1]) / 2.0).max(1.0);
        let reach = if reach.is_finite() {
            reach.max(1.0)
        } else {
            1.0
        };
        let mut new = RegionTracker {
            motion,
            reach,
            outline: outline.to_vec(),
            first: Vec::new(),
            last: Vec::new(),
            now: Warp::still(middle, half),
        };
        let around = new.around(picture);
        let grid = |level: usize| {
            let n = (2.0 * half / size_of(level)).clamp(4.0, SAMPLES).round() as usize;
            let of = move |i: usize| (i as f64 + 0.5) / n as f64 * 2.0 - 1.0;
            let all = (0..n * n).map(move |i| [of(i % n), of(i / n)]);
            let warp = new.now;
            all.filter(|u| is_within(outline, warp.of(*u).0)).collect()
        };
        let mut grids: Vec<Vec<[f64; 2]>> = vec![grid(0)];
        while grids.len() < around.levels.len() {
            let next = grid(grids.len());
            if next.len() < FEWEST {
                break;
            }
            grids.push(next);
        }
        let seen = |u: &&[f64; 2]| around.at(0, new.now.of(**u).0).is_some();
        let there = grids[0].iter().filter(seen).count();
        if (there as f64) < FITS * grids[0].len() as f64 {
            return Err(Lost::Outside);
        }
        let look = look_at(&around, &new.now, grids.iter().map(Vec::as_slice));
        if there < FEWEST || !has_detail(&around, &new.now, &grids[0]) {
            return Err(Lost::Plain);
        }
        new.last = look_at(&around, &new.now, grids.iter().map(Vec::as_slice));
        new.first = look;
        Ok(new)
    }

    fn around(&self, picture: &Picture) -> Around {
        let count = match self.first.len() {
            0 => LEVELS,
            n => n,
        };
        Around::new(picture, self.next_window(), count)
    }

    /// Where it is in the next picture, and how alike it is, up to 1. After an error it can be
    /// looked for in another picture.
    pub fn next(&mut self, picture: &Picture) -> Result<(Warp, f64), Lost> {
        let around = self.around(picture);
        let mut found = self.find(&around, &self.first);
        let mut anew = false;
        if found.is_none_or(|(_, s)| s < KEEP) {
            let now = self.find(&around, &self.last);
            if let Some((_, s)) = now
                && s >= LEAST
                && found.is_none_or(|(_, before)| s > before + 0.02)
            {
                (found, anew) = (now, true);
            }
        }
        let Some((warp, confidence)) = found.filter(|(_, s)| *s >= LEAST) else {
            let size = picture.size().map(|v| v as f64);
            let out = |u: &&Sample| {
                let q = self.now.of(u.u).0;
                (0..2).any(|i| q[i] < 0.0 || q[i] > size[i])
            };
            let outside = self.first[0].iter().filter(out).count();
            let half = outside * 3 > self.first[0].len();
            return Err(if half { Lost::Outside } else { Lost::Gone });
        };
        if anew {
            std::mem::swap(&mut self.first, &mut self.last);
        }
        self.now = warp;
        let grids: Vec<Vec<[f64; 2]>> = self.first.iter().map(|l| places(l)).collect();
        self.last = look_at(&around, &warp, grids.iter().map(Vec::as_slice));
        Ok((warp, confidence))
    }

    fn find(&self, around: &Around, look: &Look) -> Option<(Warp, f64)> {
        let top = look.len() - 1;
        let k = size_of(top);
        let steps = (self.reach / k).ceil() as i64;
        let wide = 2 * steps + 1;
        let moved = |i: i64, j: i64| {
            let mut w = self.now;
            // The same for everything, however it recedes.
            for (row, d) in w.m.iter_mut().zip([i, j]) {
                let d = d as f64 * k;
                row[0] += d;
                row[1] += d * w.g[0];
                row[2] += d * w.g[1];
            }
            w
        };
        let mut tops = Vec::new();
        let all = (0..wide * wide).map(|n| (n % wide - steps, n / wide - steps));
        let seen: Vec<f64> = all
            .clone()
            .map(|(i, j)| alike(&look[top], around, top, &moved(i, j)))
            .collect();
        for (n, (i, j)) in all.enumerate() {
            let near = (-1..=1).flat_map(|b| (-1..=1).map(move |a| (i + a, j + b)));
            let mut near = near.filter(|(a, b)| a.abs() <= steps && b.abs() <= steps);
            let at = |(a, b): (i64, i64)| seen[((b + steps) * wide + a + steps) as usize];
            if seen[n] > 0.1 && near.all(|q| at(q) <= seen[n]) {
                let far = (i as f64).hypot(j as f64) / steps as f64;
                tops.push((seen[n] - 0.05 * far, moved(i, j)));
            }
        }
        tops.sort_by(|a, b| b.0.total_cmp(&a.0));
        tops.truncate(PLACES);
        let close = |warp: Warp, level: usize| {
            // Few pixels tell where it is, but not how it leans.
            let motion = match look[level].len() {
                0..150 => Motion::Place,
                150..600 if self.motion != Motion::Place => Motion::Turn,
                _ if level > 1 && self.motion == Motion::Perspective => Motion::Lean,
                _ => self.motion,
            };
            let to = settle(&look[level], around, level, warp, motion);
            if to.is_like(&self.now) { to } else { warp }
        };
        // All of them but for the finest picture, and then the best one there.
        let better = |a: &(f64, Warp), b: &(f64, Warp)| a.0.total_cmp(&b.0);
        let end = top.min(1);
        let (_, warp) = tops
            .into_iter()
            .map(|(_, w)| {
                let w = (end..=top).rev().fold(w, close);
                (fit(&look[end], around, end, &w), w)
            })
            .max_by(better)?;
        let warp = close(warp, 0);
        Some((warp, fit(&look[0], around, 0, &warp)))
    }
}

fn places(l: &[Sample]) -> Vec<[f64; 2]> {
    l.iter().map(|s| s.u).collect()
}

fn look_at<'a>(around: &Around, warp: &Warp, grids: impl Iterator<Item = &'a [[f64; 2]]>) -> Look {
    let of = |(level, grid): (usize, &[[f64; 2]])| {
        // A place out of the picture is remembered by its place only.
        let value = |u: &[f64; 2]| {
            around
                .at(level, warp.of(*u).0)
                .map_or([f32::NAN; 3], |v| v[0])
        };
        grid.iter()
            .map(|u| Sample {
                u: *u,
                value: value(u),
            })
            .collect()
    };
    grids.enumerate().map(of).collect()
}

/// It has slopes that go more ways than one: along a single edge it could slide.
fn has_detail(around: &Around, warp: &Warp, grid: &[[f64; 2]]) -> bool {
    let (mut xx, mut xy, mut yy, mut n) = (0.0, 0.0, 0.0, 0.0);
    for u in grid {
        if let Some([_, dx, dy]) = around.at(0, warp.of(*u).0) {
            for c in 0..3 {
                let (x, y) = (f64::from(dx[c]), f64::from(dy[c]));
                xx += x * x;
                xy += x * y;
                yy += y * y;
            }
            n += 1.0;
        }
    }
    let (mean, diff) = ((xx + yy) / 2.0, (xx - yy) / 2.0);
    let least = mean - diff.hypot(xy);
    // Most of a large region may be plain.
    least > n * SLOPE * SLOPE * 0.1
}

/// Sums of pairs of values, for how alike they are whatever the brightness and contrast.
#[derive(Default)]
pub(crate) struct Pairs {
    w: f64,
    a: [f64; 3],
    b: [f64; 3],
    aa: f64,
    bb: f64,
    ab: f64,
}

impl Pairs {
    pub(crate) fn add(&mut self, w: f64, value: &[f32; 3], now: &[f32; 3]) {
        self.w += w;
        for c in 0..3 {
            let (x, y) = (f64::from(value[c]), f64::from(now[c]));
            self.a[c] += w * x;
            self.b[c] += w * y;
            self.aa += w * x * x;
            self.bb += w * y * y;
            self.ab += w * x * y;
        }
    }

    pub(crate) fn alike(&self) -> f64 {
        let (mut aa, mut bb, mut ab) = (self.aa, self.bb, self.ab);
        for c in 0..3 {
            aa -= self.a[c] * self.a[c] / self.w;
            bb -= self.b[c] * self.b[c] / self.w;
            ab -= self.a[c] * self.b[c] / self.w;
        }
        let least = self.w * SLOPE * SLOPE;
        if aa < least || bb < least {
            return 0.0;
        }
        (ab / (aa * bb).sqrt()).clamp(-1.0, 1.0)
    }

    /// The light that makes the second ones of the first ones.
    pub(crate) fn light(&self) -> Light {
        if self.w < 1e-6 {
            return Light::SAME;
        }
        let (mut aa, mut ab) = (self.aa, self.ab);
        for c in 0..3 {
            aa -= self.a[c] * self.a[c] / self.w;
            ab -= self.a[c] * self.b[c] / self.w;
        }
        // Things of one colour do not tell of the contrast.
        let least = self.w * NOISE[0] * NOISE[0];
        let contrast = ((ab + least) / (aa + least)).clamp(0.5, 2.0);
        let more = [0, 1, 2].map(|c| (self.b[c] - contrast * self.a[c]) / self.w);
        Light { contrast, more }
    }
}

fn alike(look: &[Sample], around: &Around, level: usize, warp: &Warp) -> f64 {
    let mut pairs = Pairs::default();
    for s in look.iter().filter(|s| s.value[0].is_finite()) {
        if let Some([v, ..]) = around.at(level, warp.of(s.u).0) {
            pairs.add(1.0, &s.value, &v);
        }
    }
    if pairs.w < FITS * look.len() as f64 {
        return -1.0;
    }
    pairs.alike()
}

/// The light: how the values of the first picture became those of this one.
#[derive(Clone, Copy)]
pub(crate) struct Light {
    contrast: f64,
    more: [f64; 3],
}

impl Light {
    pub(crate) const SAME: Light = Light {
        contrast: 1.0,
        more: [0.0; 3],
    };

    /// What a colour of the first picture is in this one.
    pub(crate) fn of(&self, v: &[f32; 3]) -> [f64; 3] {
        [0, 1, 2].map(|c| self.contrast * f64::from(v[c]) + self.more[c])
    }
}

/// How far each sample is from what it should be, and the size that is still noise.
fn rest(
    look: &[Sample],
    around: &Around,
    level: usize,
    warp: &Warp,
    light: Light,
) -> (Vec<f64>, f64) {
    let far = |s: &Sample| {
        let Some([v, ..]) = around.at(level, warp.of(s.u).0) else {
            return f64::NAN;
        };
        let d = |c: usize| f64::from(v[c]) - light.contrast * f64::from(s.value[c]) - light.more[c];
        (0..3).map(|c| d(c) * d(c)).sum::<f64>().sqrt()
    };
    let all: Vec<f64> = look.iter().map(far).collect();
    let mut known: Vec<f64> = all.iter().copied().filter(|v| v.is_finite()).collect();
    if known.is_empty() {
        return (all, NOISE[0]);
    }
    let middle = known.len() / 2;
    let (_, m, _) = known.select_nth_unstable_by(middle, f64::total_cmp);
    (all, (*m * 1.5).clamp(NOISE[0], NOISE[1]))
}

/// From 1 for what fits to nothing for what is something else.
pub(crate) fn weight(far: f64, noise: f64) -> f64 {
    if !far.is_finite() {
        return 0.0;
    }
    let r = far / (2.0 * noise);
    1.0 / (1.0 + r * r).powi(2)
}

/// How alike what fits is, less where only a part of it does.
fn fit(look: &[Sample], around: &Around, level: usize, warp: &Warp) -> f64 {
    let Some((_, light)) = solved(look, around, level, warp, Motion::Place, None) else {
        return -1.0;
    };
    // The light once more, without what does not belong.
    let first = rest(look, around, level, warp, light);
    let again = solved(look, around, level, warp, Motion::Place, Some(&first));
    let light = again.map_or(light, |(_, l)| l);
    let (far, noise) = rest(look, around, level, warp, light);
    let mut pairs = Pairs::default();
    let mut fits = 0.0;
    let mut there = 0.0;
    for (s, far) in look.iter().zip(far) {
        let w = weight(far, noise);
        if let Some([v, ..]) = around.at(level, warp.of(s.u).0)
            && w > 0.0
        {
            pairs.add(w, &s.value, &v);
            fits += f64::from(w > 0.25);
            there += 1.0;
        }
    }
    let all = look.len() as f64;
    if there < FITS * all || pairs.w <= 0.0 {
        return -1.0;
    }
    pairs.alike() * (fits / there / (1.5 * FITS)).min(1.0)
}

/// The step that brings it nearer, as changes of the warp, and the light.
fn solved(
    look: &[Sample],
    around: &Around,
    level: usize,
    warp: &Warp,
    motion: Motion,
    known: Option<&(Vec<f64>, f64)>,
) -> Option<([f64; 8], Light)> {
    const N: usize = 12;
    let k = size_of(level);
    let used = match motion {
        Motion::Place => 6,
        Motion::Turn => 8,
        Motion::Lean => 10,
        Motion::Perspective => 12,
    };
    let mut m = [[0.0; N]; N];
    let mut v = [0.0; N];
    for (n, s) in look.iter().enumerate() {
        let w = known.map_or(1.0, |(far, noise)| weight(far[n], *noise));
        if w < 1e-3 || !s.value[0].is_finite() {
            continue;
        }
        let (q, z) = warp.of(s.u);
        let Some([now, dx, dy]) = around.at(level, q) else {
            continue;
        };
        let [x, y] = s.u;
        for c in 0..3 {
            let (dx, dy) = (f64::from(dx[c]) / k / z, f64::from(dy[c]) / k / z);
            let mut row = [0.0; N];
            row[0] = -f64::from(s.value[c]);
            row[1 + c] = -1.0;
            (row[4], row[5]) = (dx, dy);
            match motion {
                Motion::Place => {}
                Motion::Turn => {
                    row[6] = dx * x + dy * y;
                    row[7] = dy * x - dx * y;
                }
                _ => {
                    row[6..10].copy_from_slice(&[dx * x, dx * y, dy * x, dy * y]);
                    let nearer = -(dx * q[0] + dy * q[1]);
                    (row[10], row[11]) = (nearer * x, nearer * y);
                }
            }
            let y = -f64::from(now[c]);
            for i in 0..used {
                let wr = w * row[i];
                v[i] += wr * y;
                for j in 0..=i {
                    m[i][j] += wr * row[j];
                }
            }
        }
    }
    for (i, line) in m.iter_mut().enumerate() {
        line[i] = if i < used {
            line[i] * (1.0 + 1e-9) + 1e-9
        } else {
            1.0
        };
    }
    let x = solve(m, v)?;
    let light = Light {
        contrast: x[0],
        more: [x[1], x[2], x[3]],
    };
    let d = match motion {
        Motion::Place => [x[4], 0.0, 0.0, x[5], 0.0, 0.0, 0.0, 0.0],
        Motion::Turn => [x[4], x[6], -x[7], x[5], x[7], x[6], 0.0, 0.0],
        _ => [x[4], x[6], x[7], x[5], x[8], x[9], x[10], x[11]],
    };
    Some((d, light))
}

/// Makes a warp exact.
fn settle(look: &[Sample], around: &Around, level: usize, start: Warp, motion: Motion) -> Warp {
    let k = size_of(level);
    let mut warp = start;
    let mut light: Option<Light> = None;
    for _ in 0..25 {
        let known = light.map(|l| rest(look, around, level, &warp, l));
        let Some((d, now)) = solved(look, around, level, &warp, motion, known.as_ref()) else {
            break;
        };
        let with = |part: f64| {
            let mut w = warp;
            for i in 0..3 {
                w.m[0][i] += d[i] * part;
                w.m[1][i] += d[3 + i] * part;
            }
            w.g[0] += d[6] * part;
            w.g[1] += d[7] * part;
            w
        };
        let gone = |to: &Warp| {
            let far = |u: &[f64; 2]| {
                let (a, b) = (warp.of(*u).0, to.of(*u).0);
                (a[0] - b[0]).hypot(a[1] - b[1]) / k
            };
            CORNERS.iter().map(far).fold(0.0, f64::max)
        };
        // No further than what the slopes tell about.
        let long = gone(&with(1.0));
        if !long.is_finite() {
            break;
        }
        warp = with((2.0 / long).min(1.0));
        let first = light.replace(now).is_none();
        if long < 2e-3 && !first {
            break;
        }
    }
    warp
}
