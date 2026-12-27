// SPDX-License-Identifier: GPL-3.0-only
//! Following a point: the piece of the picture around it is looked for in the next picture.
//!
//! First coarsely, everywhere within reach, by how alike the two pieces are whatever their
//! brightness and contrast. Then the best few places are made exact between the pixels: the
//! piece may move, turn, change its size and lean until it fits best. It is compared with what
//! the point looked like at first and not with the picture before, so that small errors do not
//! add up; only when it has changed too much is it taken anew.

use crate::picture::Picture;
use crate::solve::solve;

/// How large a piece is looked at and how far it may go from one picture to the next, both from
/// the point to the edge, in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub feature: [f64; 2],
    pub reach: [f64; 2],
}

impl Area {
    /// Within what can be worked with.
    fn sane(self) -> Area {
        let side = |v: f64, least: f64| if v.is_finite() { v.max(least) } else { least };
        Area {
            feature: self.feature.map(|v| side(v, SMALLEST)),
            reach: self.reach.map(|v| side(v, 1.0)),
        }
    }

    /// How many sizes of the picture are looked at.
    fn levels(&self) -> usize {
        let small = self.feature[0].min(self.feature[1]) * 2.0;
        let large = |l: &usize| small / size_of(*l) >= COARSE || *l == 0;
        (0..LEVELS).take_while(large).count()
    }

    /// How much of the picture around the point is looked at, from the point to the edge.
    pub fn window(self) -> [f64; 2] {
        let a = self.sane();
        // A piece can go a little further than its reach, and be turned and larger.
        let piece = a.feature[0].hypot(a.feature[1]) * 1.4;
        a.reach.map(|r| r * 1.3 + piece + 4.0 * size_of(a.levels()))
    }
}

/// Where a point is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Found {
    pub at: [f64; 2],
    /// How alike it is to what is looked for, up to 1.
    pub confidence: f64,
}

/// Why a point cannot be followed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lost {
    /// There is nothing to hold on to: one colour, or an edge along which it could slide.
    Plain,
    /// It has left the picture.
    Outside,
    /// Nothing within reach looks like it.
    Gone,
}

/// The smallest piece, from the point to the edge.
const SMALLEST: f64 = 3.0;
/// The most samples of a piece along a side.
const SAMPLES: f64 = 96.0;
/// Pictures are halved for the first look until the piece has about this many pixels a side.
const COARSE: f64 = 12.0;
const LEVELS: usize = 6;
/// Of the places that look right at first, this many are looked at closely.
const PLACES: usize = 6;
/// Alike enough to go on with what the point looked like at first.
const KEEP: f64 = 0.85;
/// Less than this is something else.
const LEAST: f64 = 0.7;
/// The part of a piece that has to be in the picture.
const VISIBLE: f64 = 0.6;
/// A slope of the values, a pixel, that is told from noise and compression.
const SLOPE: f64 = 0.004;

/// How a piece lies in a picture: its middle, and what a step to the right and one down of the
/// piece are there.
#[derive(Clone, Copy, Debug)]
struct Pose {
    at: [f64; 2],
    x: [f64; 2],
    y: [f64; 2],
}

impl Pose {
    fn upright(at: [f64; 2]) -> Pose {
        Pose {
            at,
            x: [1.0, 0.0],
            y: [0.0, 1.0],
        }
    }

    fn map(&self, u: [f64; 2]) -> [f64; 2] {
        [0, 1].map(|i| self.at[i] + self.x[i] * u[0] + self.y[i] * u[1])
    }

    /// The same in a picture whose pixels are `k` times as large.
    fn scaled(self, k: f64) -> Pose {
        Pose {
            at: self.at.map(|v| v / k),
            ..self
        }
    }

    /// It has not been squeezed flat, turned over or blown up, which no real thing does from one
    /// picture to the next.
    fn is_like(&self, before: &Pose) -> bool {
        let area = |p: &Pose| p.x[0] * p.y[1] - p.x[1] * p.y[0];
        let long = |v: [f64; 2]| v[0].hypot(v[1]);
        let near = |a: f64, b: f64| a.is_finite() && a > b * 0.7 && a < b * 1.4;
        near(area(self), area(before))
            && near(long(self.x), long(before.x))
            && near(long(self.y), long(before.y))
    }
}

#[derive(Debug)]
struct Sample {
    /// From the point, in pixels of the whole picture.
    from: [f64; 2],
    value: [f32; 3],
    /// The middle counts more than the edge, where the background begins.
    weight: f64,
}

#[derive(Debug)]
/// What is looked for, at one size of the picture.
struct Piece(Vec<Sample>);

impl Piece {
    fn cut(p: &Picture, at: [f64; 2], half: [f64; 2], k: f64) -> Piece {
        let n = half.map(|h| (2.0 * h / k).clamp(4.0, SAMPLES).round() as usize);
        let mut all = Vec::with_capacity(n[0] * n[1]);
        for j in 0..n[1] {
            for i in 0..n[0] {
                let u = [
                    (i as f64 + 0.5) / n[0] as f64 * 2.0 - 1.0,
                    (j as f64 + 0.5) / n[1] as f64 * 2.0 - 1.0,
                ];
                let from = [u[0] * half[0], u[1] * half[1]];
                if let Some(v) = p.at((at[0] + from[0]) / k, (at[1] + from[1]) / k) {
                    all.push(Sample {
                        from,
                        value: v[0],
                        weight: (1.0 - 0.8 * u[0] * u[0]) * (1.0 - 0.8 * u[1] * u[1]),
                    });
                }
            }
        }
        Piece(all)
    }

    /// How alike it is to what lies there, from -1 to 1, whatever the brightness and contrast.
    fn alike(&self, p: &Picture, pose: &Pose, k: f64) -> Option<f64> {
        let mut n = 0;
        let (mut w, mut a, mut b) = (0.0, [0.0; 3], [0.0; 3]);
        let (mut aa, mut bb, mut ab) = (0.0, 0.0, 0.0);
        for s in &self.0 {
            let q = pose.map(s.from.map(|v| v / k));
            let Some([v, ..]) = p.at(q[0], q[1]) else {
                continue;
            };
            n += 1;
            w += s.weight;
            for c in 0..3 {
                let (x, y) = (f64::from(s.value[c]), f64::from(v[c]));
                a[c] += s.weight * x;
                b[c] += s.weight * y;
                aa += s.weight * x * x;
                bb += s.weight * y * y;
                ab += s.weight * x * y;
            }
        }
        if (n as f64) < VISIBLE * self.0.len() as f64 || n == 0 {
            return None;
        }
        for c in 0..3 {
            aa -= a[c] * a[c] / w;
            bb -= b[c] * b[c] / w;
            ab -= a[c] * b[c] / w;
        }
        // One colour is like nothing.
        let least = w * SLOPE * SLOPE;
        Some(if aa < least || bb < least {
            0.0
        } else {
            (ab / (aa * bb).sqrt()).clamp(-1.0, 1.0)
        })
    }

    /// Makes a pose exact. `N` is 6 to move it only and 10 to turn, size and lean it too: the
    /// unknowns are the contrast, the three brightnesses, the place and the four of the shape.
    fn settle<const N: usize>(&self, p: &Picture, start: Pose, k: f64, half: [f64; 2]) -> Pose {
        let mut pose = start;
        for _ in 0..20 {
            let mut m = [[0.0; N]; N];
            let mut v = [0.0; N];
            for s in &self.0 {
                let from = s.from.map(|v| v / k);
                let q = pose.map(from);
                let Some([now, dx, dy]) = p.at(q[0], q[1]) else {
                    continue;
                };
                // Of the size of the piece, so that all unknowns are of about one size.
                let u = [s.from[0] / half[0], s.from[1] / half[1]];
                for c in 0..3 {
                    let (dx, dy) = (f64::from(dx[c]), f64::from(dy[c]));
                    let mut row = [0.0; N];
                    row[0] = -f64::from(s.value[c]);
                    row[1 + c] = -1.0;
                    row[4] = dx;
                    row[5] = dy;
                    if N == 10 {
                        for (i, r) in [dx * u[0], dy * u[0], dx * u[1], dy * u[1]]
                            .into_iter()
                            .enumerate()
                        {
                            row[6 + i] = r;
                        }
                    }
                    let y = -f64::from(now[c]);
                    for i in 0..N {
                        let wr = s.weight * row[i];
                        v[i] += wr * y;
                        for j in 0..=i {
                            m[i][j] += wr * row[j];
                        }
                    }
                }
            }
            // A colour that is the same everywhere cannot tell its brightness from the contrast.
            for (i, line) in m.iter_mut().enumerate() {
                line[i] += line[i] * 1e-9 + 1e-9;
            }
            let Some(x) = solve(m, v) else { break };
            // Not further than what the slopes tell about.
            let long = x[4].hypot(x[5]);
            let short = (2.0 / long).min(1.0);
            pose.at[0] += x[4] * short;
            pose.at[1] += x[5] * short;
            if N == 10 {
                for i in 0..2 {
                    pose.x[i] += x[6 + i] * short * k / half[0];
                    pose.y[i] += x[8 + i] * short * k / half[1];
                }
            }
            if long < 1e-3 {
                break;
            }
        }
        pose
    }
}

#[derive(Debug)]
/// What a point looks like, for every size of the picture.
struct Look {
    pieces: Vec<Piece>,
    /// How it lay when it was last seen.
    pose: Pose,
}

impl Look {
    fn cut(levels: &[Picture], at: [f64; 2], half: [f64; 2]) -> Look {
        let of = |(i, p)| Piece::cut(p, at, half, size_of(i));
        Look {
            pieces: levels.iter().enumerate().map(of).collect(),
            pose: Pose::upright(at),
        }
    }

    fn find(&self, levels: &[Picture], area: &Area, near: [f64; 2]) -> Option<(Pose, f64)> {
        let top = levels.len() - 1;
        let k = size_of(top);
        let (p, piece) = (&levels[top], &self.pieces[top]);
        let steps = area.reach.map(|r| (r / k).ceil() as i64);
        let wide = (2 * steps[0] + 1) as usize;
        let start = Pose {
            at: near,
            ..self.pose
        };
        let place = |i: i64, j: i64| {
            let mut q = start.scaled(k);
            q.at[0] += i as f64;
            q.at[1] += j as f64;
            q
        };
        let mut seen = Vec::with_capacity(wide * (2 * steps[1] + 1) as usize);
        for j in -steps[1]..=steps[1] {
            for i in -steps[0]..=steps[0] {
                seen.push(piece.alike(p, &place(i, j), k).unwrap_or(-1.0));
            }
        }
        // The tops of the hills: no neighbour is higher.
        let value = |i: i64, j: i64| {
            let inside = i.abs() <= steps[0] && j.abs() <= steps[1];
            inside.then(|| seen[(j + steps[1]) as usize * wide + (i + steps[0]) as usize])
        };
        let mut tops = Vec::new();
        for j in -steps[1]..=steps[1] {
            for i in -steps[0]..=steps[0] {
                let v = value(i, j).unwrap_or(-1.0);
                let around = (-1..=1).flat_map(|b| (-1..=1).map(move |a| (a, b)));
                let mut others = around.filter_map(|(a, b)| value(i + a, j + b));
                if v > 0.2 && others.all(|o| o <= v) {
                    tops.push((v, i, j));
                }
            }
        }
        tops.sort_by(|a, b| b.0.total_cmp(&a.0));
        tops.truncate(PLACES);
        let mut best: Option<(Pose, f64, f64)> = None;
        for (_, i, j) in tops {
            let mut pose = place(i, j);
            for l in (0..=top).rev() {
                let (p, k) = (&levels[l], size_of(l));
                pose = self.pieces[l].settle::<6>(p, pose, k, area.feature);
                if l > 0 {
                    pose.at = pose.at.map(|v| v * 2.0);
                }
            }
            let (p, piece) = (&levels[0], &self.pieces[0]);
            let Some(mut score) = piece.alike(p, &pose, 1.0) else {
                continue;
            };
            let bent = piece.settle::<10>(p, pose, 1.0, area.feature);
            if bent.is_like(&self.pose)
                && let Some(s) = piece.alike(p, &bent, 1.0)
                && s > score
            {
                (pose, score) = (bent, s);
            }
            let far = [0, 1].map(|i| (pose.at[i] - near[i]).abs() / area.reach[i].max(1.0));
            if far[0].max(far[1]) > 1.25 {
                continue;
            }
            // Of two that look the same, the nearer one.
            let rank = score - 0.03 * far[0].hypot(far[1]);
            if best.is_none_or(|b| rank > b.2) {
                best = Some((pose, score, rank));
            }
        }
        best.map(|(pose, score, _)| (pose, score))
    }
}

fn size_of(level: usize) -> f64 {
    (1u32 << level) as f64
}

/// What is around a place, softened, and halved again and again; with where its corner is.
fn levels_of(p: &Picture, at: [f64; 2], area: &Area) -> (Vec<Picture>, [f64; 2]) {
    let count = area.levels();
    let (part, corner) = p.part(at, area.window(), 1 << LEVELS);
    let mut all = vec![part.soft()];
    while all.len() < count {
        let next = all[all.len() - 1].half();
        all.push(next);
    }
    (all, corner)
}

fn less(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] - b[0], a[1] - b[1]]
}

/// Follows one point from picture to picture.
#[derive(Debug)]
pub struct PointTracker {
    area: Area,
    first: Look,
    /// As it was in the picture before.
    last: Look,
    at: [f64; 2],
}

impl PointTracker {
    /// The point is there in this picture, which is the one to follow it from.
    pub fn new(picture: &Picture, at: [f64; 2], area: Area) -> Result<PointTracker, Lost> {
        let area = area.sane();
        if !is_inside(picture, at) {
            return Err(Lost::Outside);
        }
        let (levels, corner) = levels_of(picture, at, &area);
        let here = less(at, corner);
        if !has_corners(&levels[0], here, area.feature) {
            return Err(Lost::Plain);
        }
        Ok(PointTracker {
            first: Look::cut(&levels, here, area.feature),
            last: Look::cut(&levels, here, area.feature),
            area,
            at,
        })
    }

    /// Where the point is in the next picture. After an error the tracker is as before, so that
    /// a picture can be left out.
    pub fn next(&mut self, picture: &Picture) -> Result<Found, Lost> {
        let (levels, corner) = levels_of(picture, self.at, &self.area);
        let near = less(self.at, corner);
        let mut found = self.first.find(&levels, &self.area, near);
        let mut anew = false;
        if found.is_none_or(|(_, s)| s < KEEP) {
            // It has changed: as it was just now it may still be known.
            let now = self.last.find(&levels, &self.area, near);
            if let Some((_, s)) = now
                && s >= LEAST
                && found.is_none_or(|(_, before)| s > before + 0.02)
            {
                (found, anew) = (now, true);
            }
        }
        let Some((pose, confidence)) = found.filter(|(_, s)| *s >= LEAST) else {
            // At the edge there may be no place left to look at.
            let edge = |i: usize| {
                let side = picture.size()[i] as f64;
                self.at[i].min(side - self.at[i]) < self.area.feature[i]
            };
            return Err(if edge(0) || edge(1) {
                Lost::Outside
            } else {
                Lost::Gone
            });
        };
        let at = [pose.at[0] + corner[0], pose.at[1] + corner[1]];
        if !is_inside(picture, at) {
            return Err(Lost::Outside);
        }
        if anew {
            std::mem::swap(&mut self.first, &mut self.last);
        }
        self.first.pose = pose;
        self.last = Look::cut(&levels, pose.at, self.area.feature);
        self.at = at;
        Ok(Found { at, confidence })
    }
}

fn is_inside(p: &Picture, at: [f64; 2]) -> bool {
    let size = p.size();
    (0..2).all(|i| at[i] >= 0.0 && at[i] <= size[i] as f64)
}

/// The piece has slopes in two directions, so it cannot slide.
fn has_corners(p: &Picture, at: [f64; 2], half: [f64; 2]) -> bool {
    let (mut xx, mut yy, mut xy, mut n) = (0.0, 0.0, 0.0, 0.0);
    let steps = half.map(|h| (2.0 * h).min(2.0 * SAMPLES).round() as usize);
    for j in 0..steps[1] {
        for i in 0..steps[0] {
            let u = [i, j].map(|v| v as f64 + 0.5);
            let q = [0, 1].map(|d| at[d] + (u[d] / steps[d] as f64 * 2.0 - 1.0) * half[d]);
            let Some([_, dx, dy]) = p.at(q[0], q[1]) else {
                continue;
            };
            for c in 0..3 {
                let (dx, dy) = (f64::from(dx[c]), f64::from(dy[c]));
                xx += dx * dx;
                yy += dy * dy;
                xy += dx * dy;
            }
            n += 1.0;
        }
    }
    // The lesser of the two eigenvalues: the slope in the direction that has least of it.
    let (mean, half) = ((xx + yy) / 2.0, (xx - yy) / 2.0);
    let least = mean - half.hypot(xy);
    n > 0.0 && least / n > SLOPE * SLOPE && least > mean * 0.002
}
