// SPDX-License-Identifier: GPL-3.0-only
//! Following an outline that changes its shape: somebody who walks, a mouth that speaks, cloth.
//!
//! First all of it is followed as one thing (see `region`). Then a net that lies over it is pulled
//! to where the picture inside went, and to where the edge is now. The net holds together: a part
//! where nothing can be seen goes along with those around it.

use crate::net::Net;
use crate::picture::Picture;
use crate::point::Lost;
use crate::region::{
    Around, FITS, KEEP, LEAST, LEVELS, Light, Motion, NOISE, Pairs, RegionTracker, Warp, bounds,
    is_within, size_of, weight,
};
use std::collections::HashMap;

/// The most samples along the longer side.
const SAMPLES: f64 = 80.0;
/// The most places along the outline where its edge is looked for.
const EDGES: f64 = 260.0;
/// A copy of the picture in which it has fewer pixels along the longer side tells nothing.
const LEAST_SIDE: f64 = 10.0;
/// Cells of the net along the longer side, from the coarsest copy to the finest.
const CELLS: [f64; 4] = [3.0, 5.0, 8.0, 12.0];
/// How strongly the net holds together, by what the picture tells.
const HOLD: f64 = 0.08;
/// The edge is what the outline is for, and counts for more than what is inside.
const EDGE: f64 = 2.0;
/// So many pixels on each side of the edge are what it looks like.
const DEEP: usize = 4;
/// It is looked for so many half pixels away.
const FAR: i32 = 8;
const WIDE: usize = 2 * (FAR as usize + 2 * DEEP) - 1;
/// Colours closer than this on both sides are no edge.
const CONTRAST: f64 = 0.03;
/// What is less alike than this is another edge; and the inside alone may be so unlike.
const UNLIKE: f64 = 0.4;
const INSIDE: f64 = 0.5;
/// So many pixels away from those around it a place of the edge counts for a quarter, and that
/// part of all places to each side is around it.
const ODD: f64 = 1.5;
const BESIDE: f64 = 0.08;
/// A net stretched by more than this part of itself may have begun in the wrong place.
const CALM: f64 = 0.08;
/// How far off colours are that are still the same thing behind.
const STAYS: f64 = 0.12;

type Place = [f64; 2];
type Colour = [f32; 3];
/// Across the edge, half a pixel from one to the next, outward.
type Line = [Option<Colour>; WIDE];

/// A place inside, with what was seen there.
#[derive(Clone, Copy, Debug)]
struct Sample {
    at: Place,
    first: Colour,
    last: Colour,
}

/// The colours across the edge, from it to the inside and to the outside.
#[derive(Clone, Copy, Debug)]
struct Strip {
    inside: [Colour; DEEP],
    outside: [Colour; DEEP],
    /// How far the thing goes on this line, in pixels.
    cover: f64,
}

#[derive(Clone, Copy, Debug)]
struct Edge {
    first: Option<Strip>,
    last: Option<Strip>,
    /// In the picture before, whatever it was.
    before: Option<Strip>,
}

/// Follows an outline from picture to picture, and its shape with it.
#[derive(Debug)]
pub struct ShapeTracker {
    reach: f64,
    outline: Vec<Place>,
    /// For every size of the picture.
    inside: Vec<Vec<Sample>>,
    /// Evenly along the outline.
    places: Vec<Place>,
    edges: Vec<Vec<Edge>>,
    /// The area when the samples were spread.
    area: f64,
    before: Picture,
}

/// Where everything would be if it went as one thing; without a way of its own, where it was.
#[derive(Clone, Copy, Debug)]
struct Start(Option<Warp>);

impl Start {
    fn of(&self, p: Place) -> Place {
        self.0.map_or(p, |w| w.map(p))
    }
}

/// What came out for one picture.
struct Found {
    start: Start,
    net: Net,
    /// How much the net is stretched in most places of the edge.
    stretched: f64,
    /// The parts of what is inside, and of the edge, that are there.
    sure: [f64; 2],
    light: Light,
    /// By what it looked like last, not at first.
    last: bool,
}

impl Found {
    fn moved(&self, p: Place) -> Place {
        self.net.moved(self.start.of(p))
    }

    /// Nothing real changes that much from one picture to the next. A net that is pulled out of
    /// shape makes almost anything look alike.
    fn trust(&self) -> f64 {
        1.0 - ((self.stretched - 0.15) / 0.35).clamp(0.0, 1.0)
    }

    fn worth(&self) -> f64 {
        self.sure[0].max(self.sure[1]) - self.stretched
    }
}

impl ShapeTracker {
    /// The part of a picture that is looked at for `outline`, as the corner and the one opposite.
    pub fn window(outline: &[Place], reach: f64) -> [Place; 2] {
        RegionTracker::window(outline, reach)
    }

    /// The same for the picture after the last one.
    pub fn next_window(&self) -> [Place; 2] {
        RegionTracker::window(&self.outline, self.reach)
    }

    /// The outline as it is in this picture, which is the one to follow it from: a closed line.
    pub fn new(picture: Picture, outline: &[Place], reach: f64) -> Result<ShapeTracker, Lost> {
        if outline.len() < 3 || outline.iter().flatten().any(|v| !v.is_finite()) {
            return Err(Lost::Plain);
        }
        let reach = if reach.is_finite() {
            reach.max(1.0)
        } else {
            1.0
        };
        let mut new = ShapeTracker {
            reach,
            outline: outline.to_vec(),
            inside: Vec::new(),
            places: Vec::new(),
            edges: Vec::new(),
            area: 0.0,
            before: picture,
        };
        if !new.is_seen() {
            return Err(Lost::Outside);
        }
        let around = Around::new(&new.before, new.next_window(), LEVELS);
        new.spread(&around);
        // Something has to tell where it goes: a picture inside, or an edge.
        if new.inside.is_empty() || !(new.has_detail() || new.has_edge()) {
            return Err(Lost::Plain);
        }
        Ok(new)
    }

    /// Where the places of the outline are in the next picture, and how sure that is, up to 1.
    /// After an error it can be looked for in another picture.
    pub fn next(&mut self, picture: Picture) -> Result<(Vec<Place>, f64), Lost> {
        let around = Around::new(&picture, self.next_window(), LEVELS);
        let mut found = self.look(&around, self.as_one(&picture));
        if found.stretched > CALM {
            // Something in front of it can take the movement of all of it along. From where it
            // was, the net alone gets as far as things usually go in one frame.
            let still = self.look(&around, Start(None));
            if still.worth() > found.worth() {
                found = still;
            }
        }
        let sure = found.sure[0].max(found.sure[1]) * found.trust();
        let outline: Vec<Place> = self.outline.iter().map(|p| found.moved(*p)).collect();
        let grown = area(&outline) / area(&self.outline);
        if sure < LEAST || !(grown > 0.4 && grown < 2.5) {
            let gone = !is_seen(&self.outline, &picture);
            return Err(if gone { Lost::Outside } else { Lost::Gone });
        }
        for s in self.inside.iter_mut().flatten() {
            s.at = found.moved(s.at);
        }
        for p in &mut self.places {
            *p = found.moved(*p);
        }
        self.outline = outline;
        self.before = picture;
        if !self.is_seen() {
            return Err(Lost::Outside);
        }
        if found.last {
            // It looks different now.
            for s in self.inside.iter_mut().flatten() {
                s.first = s.last;
            }
        }
        self.remember(&around, found.light);
        if !(0.9..1.1).contains(&(area(&self.outline) / self.area)) {
            self.fill(&around);
        }
        Ok((self.outline.clone(), sure.clamp(0.0, 1.0)))
    }

    fn is_seen(&self) -> bool {
        is_seen(&self.outline, &self.before)
    }

    /// The way of all of it together, without a change of its shape.
    fn as_one(&self, picture: &Picture) -> Start {
        let follow = |outline: &[Place], motion| {
            let mut t = RegionTracker::new(&self.before, outline, motion, self.reach)?;
            t.next(picture).map(|(warp, _)| warp)
        };
        let warp = follow(&self.outline, Motion::Lean).or_else(|_| {
            // One of a single colour is told from what is around it.
            let [a, b] = bounds(self.outline.iter().copied());
            let middle = [0, 1].map(|i| (a[i] + b[i]) / 2.0);
            let wider = |p: &Place| [0, 1].map(|i| middle[i] + (p[i] - middle[i]) * 1.15);
            let wider: Vec<Place> = self.outline.iter().map(wider).collect();
            follow(&wider, Motion::Place)
        });
        Start(warp.ok())
    }

    /// Pull the net from a start: by what it looked like at first, or if that is not there any
    /// more, by what it looked like last.
    fn look(&self, around: &Around, start: Start) -> Found {
        let found = self.pull(around, start, false);
        if found.sure[0] >= KEEP {
            return found;
        }
        let last = self.pull(around, start, true);
        if last.sure[0] > found.sure[0] + 0.02 {
            last
        } else {
            found
        }
    }

    /// Lay out the samples and the places of the edge, and look at them.
    fn spread(&mut self, around: &Around) {
        let [a, b] = bounds(self.outline.iter().copied());
        let long = (b[0] - a[0]).max(b[1] - a[1]).max(1.0);
        self.area = area(&self.outline);
        self.inside.clear();
        self.edges.clear();
        let round = length(&self.outline);
        self.places = evenly(&self.outline, (round / 1.5).clamp(12.0, EDGES) as usize);
        for level in 0..LEVELS {
            let size = size_of(level);
            if level > 0 && long / size < LEAST_SIDE {
                break;
            }
            let step = size.max(long / SAMPLES);
            let count = |i: usize| ((b[i] - a[i]) / step).ceil().max(1.0) as usize;
            let (nx, ny) = (count(0), count(1));
            let at = |i: usize| {
                [
                    a[0] + ((i % nx) as f64 + 0.5) * step,
                    a[1] + ((i / nx) as f64 + 0.5) * step,
                ]
            };
            let seen = |p: Place| {
                let [first, ..] = around.at(level, p)?;
                let last = first;
                Some(Sample { at: p, first, last })
            };
            let all = (0..nx * ny).map(at);
            let within = all.filter(|p| is_within(&self.outline, *p));
            self.inside.push(within.filter_map(seen).collect());
            let strips = strips(around, level, &self.places);
            let edge = |s: Option<Strip>| Edge {
                first: s,
                last: s,
                before: s,
            };
            self.edges.push(strips.into_iter().map(edge).collect());
        }
    }

    /// What it looks like now, for when it does not look as at first any more. Something in
    /// front of it is not a part of it.
    fn remember(&mut self, around: &Around, light: Light) {
        for (level, all) in self.inside.iter_mut().enumerate() {
            for s in all {
                if let Some([v, ..]) = around.at(level, s.at)
                    && (off(light, &s.first, &v) < NOISE[1]
                        || off(Light::SAME, &s.last, &v) < NOISE[1])
                {
                    s.last = v;
                }
            }
        }
        for (level, all) in self.edges.iter_mut().enumerate() {
            let now = strips(around, level, &self.places);
            for (i, (e, now)) in all.iter_mut().zip(now).enumerate() {
                let out = outward(&self.places, i, size_of(level));
                let line = line(around, level, self.places[i], out);
                let there = e
                    .look(&line, light)
                    .is_some_and(|(off, ..)| off.abs() < 1.5);
                // What only passes by behind it, or before it, is not what it lies on.
                let stays = match (&e.before, &now) {
                    (Some(a), Some(b)) => a.lies_on(b),
                    _ => false,
                };
                e.before = now;
                if there && stays || e.last.is_none() {
                    e.last = now;
                    e.first = e.first.or(now);
                }
            }
        }
    }

    /// Samples where it got larger, and none where it is not any more. The same along the edge.
    fn fill(&mut self, around: &Around) {
        let old = std::mem::take(&mut self.inside);
        let (places, edges) = (
            std::mem::take(&mut self.places),
            std::mem::take(&mut self.edges),
        );
        self.spread(around);
        for (new, old) in self.inside.iter_mut().zip(&old) {
            let step = (self.area / new.len().max(1) as f64).sqrt();
            let cell = |p: Place| p.map(|v| (v / step).floor() as i64);
            let mut known: HashMap<[i64; 2], Vec<&Sample>> = HashMap::new();
            for s in old {
                known.entry(cell(s.at)).or_default().push(s);
            }
            for s in new {
                let [x, y] = cell(s.at);
                let near = (-1..=1).flat_map(|b| (-1..=1).map(move |a| [x + a, y + b]));
                let near = near.filter_map(|c| known.get(&c)).flatten();
                let far = |o: &Sample| (o.at[0] - s.at[0]).hypot(o.at[1] - s.at[1]);
                let nearest = near.min_by(|a, b| far(a).total_cmp(&far(b)));
                if let Some(o) = nearest.filter(|o| far(o) < step) {
                    *s = **o;
                }
            }
        }
        let step = length(&self.outline) / self.places.len() as f64;
        for (i, p) in self.places.iter_mut().enumerate() {
            let far = |q: &Place| (p[0] - q[0]).hypot(p[1] - q[1]);
            let nearest =
                (0..places.len()).min_by(|a, b| far(&places[*a]).total_cmp(&far(&places[*b])));
            if let Some(n) = nearest.filter(|n| far(&places[*n]) < step) {
                *p = places[n];
                for (new, old) in self.edges.iter_mut().zip(&edges) {
                    new[i] = old[n];
                }
            }
        }
    }

    fn has_detail(&self) -> bool {
        let mut pairs = Pairs::default();
        for s in &self.inside[0] {
            pairs.add(1.0, &s.first, &s.first);
        }
        pairs.alike() > 0.5
    }

    fn has_edge(&self) -> bool {
        let all = &self.edges[0];
        let there = all.iter().filter_map(|e| e.last.as_ref());
        there.filter(|s| s.contrast() > CONTRAST).count() * 3 > all.len()
    }

    /// Pull the net, from the coarsest copy of the picture to the finest.
    fn pull(&self, around: &Around, start: Start, last: bool) -> Found {
        let from: Vec<Place> = self.places.iter().map(|p| start.of(*p)).collect();
        let [a, b] = bounds(self.outline.iter().map(|p| start.of(*p)));
        let top = self.inside.len() - 1;
        let mut net = Net::new(a, b, CELLS[0]);
        let (mut sure, mut light) = ([0.0; 2], Light::SAME);
        for level in (0..=top).rev() {
            // The finest nets are for the finest pictures, and small things have few of those.
            let cells = CELLS[(top - level).min(CELLS.len() - 1)];
            net = net.finer(a, b, cells);
            let inside = Inside {
                samples: &self.inside[level],
                from: self.inside[level].iter().map(|s| start.of(s.at)).collect(),
                last,
            };
            let edges = &self.edges[level];
            for _ in 0..if level == 0 { 5 } else { 7 } {
                if self.step(around, level, &mut net, &inside, &from, edges) < 0.03 {
                    break;
                }
            }
            if level == 0 {
                let fits;
                (light, fits) = inside.light(around, 0, &net);
                sure = [fits, edge_there(around, &net, &from, edges, light)];
            }
        }
        let mut stretched: Vec<f64> = from.iter().map(|p| net.stretched(*p)).collect();
        let middle = stretched.len() / 2;
        let (_, stretched, _) = stretched.select_nth_unstable_by(middle, f64::total_cmp);
        Found {
            start,
            stretched: *stretched,
            net,
            sure,
            light,
            last,
        }
    }

    /// One step of the net; how far its farthest knot went, in pixels of that copy.
    fn step(
        &self,
        around: &Around,
        level: usize,
        net: &mut Net,
        inside: &Inside<'_>,
        from: &[Place],
        edges: &[Edge],
    ) -> f64 {
        let k = size_of(level);
        net.begin();
        let (light, _) = inside.light(around, level, net);
        let noise = inside.noise(around, level, net, light);
        for (s, from) in inside.samples.iter().zip(&inside.from) {
            let Some([now, dx, dy]) = around.at(level, net.moved(*from)) else {
                continue;
            };
            let was = light.of(if inside.last { &s.last } else { &s.first });
            let d = [0, 1, 2].map(|c| f64::from(now[c]) - was[c]);
            let w = weight(length3(d), noise);
            if w < 1e-3 {
                continue;
            }
            let (mut m, mut v) = ([0.0; 3], [0.0; 2]);
            for c in 0..3 {
                let (x, y) = (f64::from(dx[c]) / k, f64::from(dy[c]) / k);
                m = [m[0] + x * x, m[1] + x * y, m[2] + y * y];
                v = [v[0] - x * d[c], v[1] - y * d[c]];
            }
            net.pull(*from, m.map(|v| v * w), v.map(|x| x * w));
        }
        let now: Vec<Place> = from.iter().map(|p| net.moved(*p)).collect();
        let seen: Vec<_> = (0..edges.len())
            .map(|i| {
                let out = outward(&now, i, k);
                let line = line(around, level, now[i], out);
                Some((out, edges[i].look(&line, light)?))
            })
            .collect();
        let near = usual_near(seen.iter().map(|s| s.map(|(_, (off, ..))| off)).collect());
        for (i, seen) in seen.iter().enumerate() {
            let Some((out, (off, sure, contrast))) = *seen else {
                continue;
            };
            // Where it leaps away from those beside it, something stands in front.
            let odd = 1.0 / (1.0 + ((off - near[i]) / ODD).powi(2)).powi(2);
            // As if the pixels across the edge were compared, but only across it.
            let w = EDGE * odd * sure * (contrast / k).powi(2);
            let off = off * k;
            let m = [out[0] * out[0], out[0] * out[1], out[1] * out[1]];
            net.pull(from[i], m.map(|v| v * w), out.map(|v| v * w * off));
        }
        net.settle(HOLD, 2.0 * k) / k
    }
}

/// The samples of one copy of the picture, on their way.
struct Inside<'a> {
    samples: &'a [Sample],
    from: Vec<Place>,
    last: bool,
}

impl Inside<'_> {
    /// What was seen and what is there now.
    fn pairs<'a>(
        &'a self,
        around: &'a Around,
        level: usize,
        net: &'a Net,
    ) -> impl Iterator<Item = (Colour, Colour)> + 'a {
        let both = self.samples.iter().zip(&self.from);
        both.filter_map(move |(s, from)| {
            let [now, ..] = around.at(level, net.moved(*from))?;
            Some((if self.last { s.last } else { s.first }, now))
        })
    }

    /// How the light changed, and how alike what fits is.
    fn light(&self, around: &Around, level: usize, net: &Net) -> (Light, f64) {
        let all: Vec<_> = self.pairs(around, level, net).collect();
        let mut light = Light::SAME;
        let mut noise = NOISE[1];
        for _ in 0..3 {
            let mut pairs = Pairs::default();
            for (was, now) in &all {
                pairs.add(weight(off(light, was, now), noise), was, now);
            }
            light = pairs.light();
            noise = usual(all.iter().map(|(a, b)| off(light, a, b)).collect());
        }
        let mut pairs = Pairs::default();
        let mut fits = 0.0;
        for (was, now) in &all {
            let w = weight(off(light, was, now), noise);
            pairs.add(w, was, now);
            fits += f64::from(w > 0.25);
        }
        if (all.len() as f64) < FITS * self.samples.len() as f64 || fits < 1.0 {
            return (light, 0.0);
        }
        let part = fits / all.len() as f64;
        (light, pairs.alike() * (part / (1.5 * FITS)).min(1.0))
    }

    fn noise(&self, around: &Around, level: usize, net: &Net, light: Light) -> f64 {
        let all = self.pairs(around, level, net);
        usual(all.map(|(a, b)| off(light, &a, &b)).collect())
    }
}

fn off(light: Light, was: &Colour, now: &Colour) -> f64 {
    let was = light.of(was);
    length3([0, 1, 2].map(|c| f64::from(now[c]) - was[c]))
}

fn length3(d: [f64; 3]) -> f64 {
    d.iter().map(|v| v * v).sum::<f64>().sqrt()
}

/// How far off most of them are, which is called noise.
fn usual(mut all: Vec<f64>) -> f64 {
    if all.is_empty() {
        return NOISE[0];
    }
    let middle = all.len() / 2;
    let (_, m, _) = all.select_nth_unstable_by(middle, f64::total_cmp);
    (*m * 1.5).clamp(NOISE[0], NOISE[1])
}

impl Strip {
    fn contrast(&self) -> f64 {
        let mean = |all: &[Colour]| {
            [0, 1, 2].map(|c| all.iter().map(|v| f64::from(v[c])).sum::<f64>() / DEEP as f64)
        };
        let (a, b) = (mean(&self.inside), mean(&self.outside));
        length3([0, 1, 2].map(|c| a[c] - b[c]))
    }

    /// The same is behind both.
    fn lies_on(&self, other: &Strip) -> bool {
        let both = self.outside.iter().zip(&other.outside);
        let far = both.map(|(a, b)| off(Light::SAME, a, b)).sum::<f64>();
        far < STAYS * DEEP as f64
    }

    /// How little a line looks like this with the edge so many half pixels further out, inside
    /// and outside of it: from 0 for the same to 1.
    fn unlike(&self, line: &Line, by: i32, light: Light, noise: f64) -> [f64; 2] {
        let near = |a: &Colour, b: &Colour| weight(off(light, a, b), noise);
        let there = |half: i32| line[(half + WIDE as i32 / 2) as usize].as_ref();
        let mut sum = [0.0; 2];
        for s in 0..DEEP {
            let deep = 2 * s as i32 + 1;
            sum[0] += there(by - deep).map_or(0.6, |v| 1.0 - near(&self.inside[s], v));
            // What is behind changes as it moves. It only must not be more of the same.
            sum[1] += there(by + deep).map_or(0.6, |v| {
                let other = 1.0 - near(&self.outside[s], v);
                other * (0.3 + 0.7 * near(&self.inside[0], v).max(near(&self.inside[1], v)))
            });
        }
        sum.map(|v| v / DEEP as f64)
    }
}

impl Edge {
    /// How far out the edge is on a line across it, in pixels, how sure that is, and how
    /// different both sides are.
    fn look(&self, line: &Line, light: Light) -> Option<(f64, f64, f64)> {
        let first = self.first.and_then(|s| best(&s, line, light));
        let last = self.last.and_then(|s| best(&s, line, Light::SAME));
        let (at, unlike, sure, contrast) = match (first, last) {
            // What it looked like at first does not wander off.
            (Some(a), Some(b)) if a.1 <= b.1 + 0.08 => a,
            (a, b) => b.or(a)?,
        };
        // One that is hardly like it hardly counts.
        let like = (1.0 - unlike / UNLIKE).max(0.0);
        let sure = sure * like * like;
        (sure > 0.02).then_some((at, sure, contrast))
    }
}

/// Where a strip is on a line, in pixels, how unlike it is there, how much more it is so
/// elsewhere, and its contrast.
fn best(s: &Strip, line: &Line, light: Light) -> Option<(f64, f64, f64, f64)> {
    let contrast = s.contrast();
    if contrast < CONTRAST {
        return None;
    }
    let noise = (contrast * 0.15).clamp(0.012, 0.05);
    let sides: [[f64; 2]; 2 * FAR as usize + 1] =
        std::array::from_fn(|i| s.unlike(line, i as i32 - FAR, light, noise));
    let all: [f64; 2 * FAR as usize + 1] = std::array::from_fn(|i| {
        (sides[i][0] + sides[i][1]) / 2.0 + 0.004 * (i as f64 - f64::from(FAR)).abs()
    });
    let i = (0..all.len()).min_by(|a, b| all[*a].total_cmp(&all[*b]))?;
    // However much it looks the same behind, that is not the thing itself.
    if sides[i][0] > INSIDE {
        return None;
    }
    let by = i as i32 - FAR;
    // Between the pixels it is told by how much of them is covered, whatever is behind.
    let more = cover(line, by).map_or(0.0, |c| (c - s.cover).clamp(-0.75, 0.75));
    let mean = all.iter().sum::<f64>() / all.len() as f64;
    let sure = ((mean - all[i]) * 2.0).clamp(0.0, 1.0);
    Some((f64::from(by) / 2.0 + more, all[i], sure, contrast))
}

/// How far the thing goes on a line, in pixels past the edge that is so many half pixels out:
/// from the colours well inside and well outside of it.
fn cover(line: &Line, by: i32) -> Option<f64> {
    const NEAR: i32 = 5;
    let at = |half: i32| line[(half + WIDE as i32 / 2) as usize];
    let ends = |side: i32| {
        let (a, b) = (at(by + side * (NEAR + 1))?, at(by + side * (NEAR + 2))?);
        Some([0, 1, 2].map(|c| f64::from(a[c] + b[c]) / 2.0))
    };
    let (a, b) = (ends(-1)?, ends(1)?);
    let d = [0, 1, 2].map(|c| a[c] - b[c]);
    let long = d.iter().map(|v| v * v).sum::<f64>();
    if long < CONTRAST * CONTRAST {
        return None;
    }
    let mut sum = 0.0;
    for half in -NEAR..=NEAR {
        let v = at(by + half)?;
        let part: f64 = (0..3).map(|c| (f64::from(v[c]) - b[c]) * d[c]).sum();
        sum += (part / long).clamp(-0.2, 1.2) * 0.5;
    }
    Some(sum)
}

/// For every place of the edge, how far out most of those around it are.
fn usual_near(off: Vec<Option<f64>>) -> Vec<f64> {
    let n = off.len();
    let wide = (n as f64 * BESIDE) as usize + 2;
    let of = |i: usize| {
        let around = (0..=2 * wide).filter_map(|d| off[(i + n + d - wide.min(n)) % n]);
        let mut all: Vec<f64> = around.collect();
        let middle = all.len() / 2;
        let found = !all.is_empty();
        found.then(|| *all.select_nth_unstable_by(middle, f64::total_cmp).1)
    };
    (0..n).map(|i| of(i).unwrap_or(0.0)).collect()
}

/// The part of the edge that is where it is thought to be.
fn edge_there(around: &Around, net: &Net, from: &[Place], edges: &[Edge], light: Light) -> f64 {
    let now: Vec<Place> = from.iter().map(|p| net.moved(*p)).collect();
    let (mut all, mut there) = (0.0, 0.0);
    for (i, e) in edges.iter().enumerate() {
        if e.last.is_none_or(|s| s.contrast() < CONTRAST) {
            continue;
        }
        all += 1.0;
        let line = line(around, 0, now[i], outward(&now, i, 1.0));
        let seen = e.look(&line, light);
        there += f64::from(seen.is_some_and(|(off, ..)| off.abs() < 2.0));
    }
    // A few places are no edge.
    if all * 4.0 < edges.len() as f64 {
        0.0
    } else {
        there / all
    }
}

/// The colours on a line across the edge, half a pixel from one to the next, outward.
fn line(around: &Around, level: usize, at: Place, out: Place) -> Line {
    let k = size_of(level);
    std::array::from_fn(|i| {
        let far = (i as f64 - (WIDE / 2) as f64) * 0.5 * k;
        // Three side by side, against grain.
        let mut sum = [0.0; 3];
        for side in [-1.0, 0.0, 1.0] {
            let p = [
                at[0] + out[0] * far - out[1] * side * k,
                at[1] + out[1] * far + out[0] * side * k,
            ];
            let [v, ..] = around.at(level, p)?;
            (0..3).for_each(|c| sum[c] += v[c] / 3.0);
        }
        Some(sum)
    })
}

fn strips(around: &Around, level: usize, places: &[Place]) -> Vec<Option<Strip>> {
    let of = |i: usize| {
        let line = line(around, level, places[i], outward(places, i, size_of(level)));
        let middle = WIDE / 2;
        let mut s = Strip {
            inside: [[0.0; 3]; DEEP],
            outside: [[0.0; 3]; DEEP],
            cover: cover(&line, 0)?,
        };
        for n in 0..DEEP {
            s.inside[n] = line[middle - 2 * n - 1]?;
            s.outside[n] = line[middle + 2 * n + 1]?;
        }
        Some(s)
    };
    (0..places.len()).map(of).collect()
}

/// The way out of a closed line at one of its places, looking about `near` to both sides.
fn outward(places: &[Place], i: usize, near: f64) -> Place {
    let n = places.len();
    let apart = |a: Place, b: Place| (a[0] - b[0]).hypot(a[1] - b[1]);
    let go = |step: usize| {
        let mut j = i;
        for _ in 0..n / 4 {
            j = (j + step) % n;
            if apart(places[i], places[j]) >= 1.5 * near {
                break;
            }
        }
        places[j]
    };
    let (a, b) = (go(n - 1), go(1));
    let d = [b[0] - a[0], b[1] - a[1]];
    let long = d[0].hypot(d[1]);
    if long < 1e-9 {
        return [0.0; 2];
    }
    let turn = if signed(places) > 0.0 { 1.0 } else { -1.0 };
    [d[1] / long * turn, -d[0] / long * turn]
}

/// Twice nothing: positive if it goes round clockwise on the screen.
fn signed(line: &[Place]) -> f64 {
    let next = line.iter().cycle().skip(1);
    let all = line.iter().zip(next);
    all.map(|(a, b)| a[0] * b[1] - a[1] * b[0]).sum::<f64>() / 2.0
}

fn area(line: &[Place]) -> f64 {
    signed(line).abs().max(1e-6)
}

fn length(line: &[Place]) -> f64 {
    let next = line.iter().cycle().skip(1);
    let all = line.iter().zip(next);
    all.map(|(a, b)| (a[0] - b[0]).hypot(a[1] - b[1])).sum()
}

/// So many places along a closed line, the same way from one to the next.
fn evenly(line: &[Place], count: usize) -> Vec<Place> {
    let step = length(line) / count as f64;
    if step <= 0.0 {
        return vec![line[0]; count];
    }
    let mut out = Vec::with_capacity(count);
    let mut gone = 0.0;
    for (a, b) in line.iter().zip(line.iter().cycle().skip(1)) {
        let long = (a[0] - b[0]).hypot(a[1] - b[1]);
        while out.len() < count && out.len() as f64 * step < gone + long {
            let part = (out.len() as f64 * step - gone) / long;
            out.push([0, 1].map(|i| a[i] + (b[i] - a[i]) * part));
        }
        gone += long;
    }
    out.resize(count, line[line.len() - 1]);
    out
}

/// Enough of it is in the picture.
fn is_seen(outline: &[Place], picture: &Picture) -> bool {
    let size = picture.size().map(|v| v as f64);
    let within = |p: &&Place| (0..2).all(|i| p[i] >= 0.0 && p[i] <= size[i]);
    outline.iter().filter(within).count() as f64 >= FITS * outline.len() as f64
}
