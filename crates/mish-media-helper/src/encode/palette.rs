// SPDX-License-Identifier: GPL-3.0-only
//! 255 colours and a hole for a picture, as GIF has them.
//!
//! The colours are those of the picture itself if they are few. Otherwise the box of colours that
//! is furthest from its mean is cut in two until there are enough, and the means are moved to
//! where they are needed. The outermost colours are there as they are: what lies further out than
//! all of the palette cannot be mixed of it. A palette stays while it does for the next pictures: a still background
//! does not flicker, and the file is smaller.
//!
//! What lies between two colours is made of both in a pattern that depends on the place alone
//! (T. Knoll's): with errors that are passed on to the neighbours, everything to the right of
//! something that moves would boil.

use crate::scale::threads;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU16, Ordering};

const COLORS: usize = 255;
/// The index of a pixel that is not there.
pub const HOLE: u8 = 255;
/// Bits of a channel in the table of nearest colours.
const FINE: u32 = 6;
/// Bits of a channel when colours are counted.
const COARSE: u32 = 5;
/// How many colours may be mixed in one place.
const MIXED: usize = 16;
const UNKNOWN: u16 = u16::MAX;
/// How much a difference counts: green more than blue, and blue more than red.
const WEIGHT: [f32; 3] = [2.0, 4.0, 3.0];

fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    (0..3).map(|k| WEIGHT[k] * (a[k] - b[k]).powi(2)).sum()
}

fn nearest(colors: &[[f32; 3]], c: [f32; 3]) -> (usize, f32) {
    let mut best = (0, f32::MAX);
    for (i, p) in colors.iter().enumerate() {
        let d = distance(*p, c);
        if d < best.1 {
            best = (i, d);
        }
    }
    best
}

fn key(c: [u8; 3]) -> u32 {
    u32::from_be_bytes([0, c[0], c[1], c[2]])
}

/// A 16-bit pixel in steps of 8 bits, or nothing if it is a hole.
fn color(p: &[u8]) -> Option<[f32; 3]> {
    let v = |k: usize| f32::from(u16::from_le_bytes([p[2 * k], p[2 * k + 1]])) / 257.0;
    (v(3) >= 127.5).then(|| [v(0), v(1), v(2)])
}

fn whole(c: [f32; 3]) -> [u8; 3] {
    c.map(|v| (v + 0.5) as u8)
}

/// Colours that are near each other: their mean, and how much they weigh together.
#[derive(Clone, Copy)]
struct Near {
    mean: [f32; 3],
    weight: f32,
}

enum Colors {
    /// Every colour there is, and where.
    Few(HashMap<u32, u8>),
    Many(Vec<Near>, Vec<[f32; 3]>),
}

fn count(rgba: &[u8]) -> Colors {
    let mut few: HashMap<u32, u8> = HashMap::new();
    let mut last = None;
    let pixels = || rgba.chunks_exact(8).filter_map(color);
    let all_fit = pixels().all(|c| {
        let k = key(whole(c));
        if last == Some(k) {
            return true;
        }
        last = Some(k);
        let n = few.len();
        few.entry(k).or_insert(n as u8);
        few.len() <= COLORS
    });
    if all_fit {
        return Colors::Few(few);
    }
    let mut cells = vec![([0.0f64; 3], 0u32); 1 << (3 * COARSE)];
    let mut outer = Outermost::default();
    for c in pixels() {
        outer.see(c);
        let [r, g, b] = whole(c).map(|v| usize::from(v >> (8 - COARSE)));
        let cell = &mut cells[((r << COARSE) | g) << COARSE | b];
        (0..3).for_each(|k| cell.0[k] += f64::from(c[k]));
        cell.1 += 1;
    }
    let near = cells.into_iter().filter(|c| c.1 > 0).map(|(sum, n)| Near {
        mean: sum.map(|v| (v / f64::from(n)) as f32),
        // By the root: a small thing of its own colour must not be lost in a large sky.
        weight: (n as f32).sqrt(),
    });
    Colors::Many(near.collect(), outer.colors())
}

/// Some of the colours, their mean, and how far they are from it along each channel.
struct Part {
    from: usize,
    to: usize,
    mean: [f32; 3],
    off: [f32; 3],
}

impl Part {
    fn of(all: &[Near], from: usize, to: usize) -> Part {
        let (mut mean, mut off, mut weight) = ([0.0; 3], [0.0; 3], 0.0);
        for n in &all[from..to] {
            weight += n.weight;
            (0..3).for_each(|k| mean[k] += n.mean[k] * n.weight);
        }
        mean = mean.map(|v: f32| v / weight.max(f32::MIN_POSITIVE));
        for n in &all[from..to] {
            (0..3).for_each(|k| off[k] += WEIGHT[k] * (n.mean[k] - mean[k]).powi(2) * n.weight);
        }
        Part {
            from,
            to,
            mean,
            off,
        }
    }

    fn worst(&self) -> f32 {
        self.off.iter().sum()
    }
}

/// The colours that are furthest towards each corner of the cube.
#[derive(Default)]
struct Outermost([Option<(f32, [f32; 3])>; 8]);

impl Outermost {
    fn see(&mut self, c: [f32; 3]) {
        for (corner, best) in self.0.iter_mut().enumerate() {
            let side = |k: usize| if corner >> k & 1 == 1 { c[k] } else { -c[k] };
            let far = side(0) + side(1) + side(2);
            if best.is_none_or(|(f, _)| far > f) {
                *best = Some((far, c));
            }
        }
    }

    fn colors(&self) -> Vec<[f32; 3]> {
        let mut out: Vec<[f32; 3]> = self.0.iter().flatten().map(|b| b.1).collect();
        out.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
        out.dedup();
        out
    }
}

fn choose(mut all: Vec<Near>, outer: Vec<[f32; 3]>) -> Vec<[f32; 3]> {
    let mut parts = vec![Part::of(&all, 0, all.len())];
    while parts.len() < COLORS - outer.len() {
        let worst = (0..parts.len())
            .filter(|&i| parts[i].to - parts[i].from > 1)
            .max_by(|&a, &b| parts[a].worst().total_cmp(&parts[b].worst()));
        let Some(i) = worst else { break };
        let p = &parts[i];
        let k = (0..3)
            .max_by(|&a, &b| p.off[a].total_cmp(&p.off[b]))
            .unwrap_or(0);
        let (from, to, at) = (p.from, p.to, p.mean[k]);
        all[from..to].sort_unstable_by(|a, b| a.mean[k].total_cmp(&b.mean[k]));
        let low = all[from..to].partition_point(|n| n.mean[k] <= at);
        let cut = from + low.clamp(1, to - from - 1);
        parts[i] = Part::of(&all, from, cut);
        parts.push(Part::of(&all, cut, to));
    }
    let mut colors: Vec<[f32; 3]> = parts.iter().map(|p| p.mean).collect();
    for _ in 0..3 {
        let mut sums = vec![([0.0f32; 3], 0.0f32); colors.len()];
        for n in &all {
            let s = &mut sums[nearest(&colors, n.mean).0];
            (0..3).for_each(|k| s.0[k] += n.mean[k] * n.weight);
            s.1 += n.weight;
        }
        for (c, (sum, weight)) in colors.iter_mut().zip(sums) {
            if weight > 0.0 {
                *c = sum.map(|v| v / weight);
            }
        }
    }
    colors.extend(outer);
    // What the file will have.
    colors.iter().map(|c| whole(*c).map(f32::from)).collect()
}

/// How far the colours are from those of the palette, on average.
fn off(colors: &[[f32; 3]], all: &[Near]) -> f32 {
    let weight: f32 = all.iter().map(|n| n.weight).sum();
    let sum: f32 = all
        .iter()
        .map(|n| nearest(colors, n.mean).1 * n.weight)
        .sum();
    sum / weight.max(f32::MIN_POSITIVE)
}

#[derive(Default)]
pub struct Palette {
    colors: Vec<[f32; 3]>,
    /// The place of each colour, if the picture has no others.
    exact: HashMap<u32, u8>,
    /// The nearest colour to each of 64 by 64 by 64, as they are asked for.
    table: Vec<AtomicU16>,
}

impl Palette {
    /// As FFmpeg wants it: alpha, red, green and blue in a word.
    pub fn words(&self) -> [u32; 256] {
        let mut all = [0xff00_0000; 256];
        for (to, c) in all.iter_mut().zip(&self.colors) {
            *to = 0xff00_0000 | key(whole(*c));
        }
        all[usize::from(HOLE)] = 0;
        all
    }

    /// Choose colours for a picture of 16-bit RGBA, or keep those that are there.
    pub fn fit(&mut self, rgba: &[u8]) {
        match count(rgba) {
            Colors::Few(few) => {
                if few.keys().all(|k| self.exact.contains_key(k)) && !self.colors.is_empty() {
                    return;
                }
                self.colors = vec![[0.0; 3]; few.len()];
                for (k, i) in &few {
                    let [_, r, g, b] = k.to_be_bytes();
                    self.colors[usize::from(*i)] = [r, g, b].map(f32::from);
                }
                self.exact = few;
            }
            Colors::Many(near, outer) => {
                let new = choose(near.clone(), outer);
                let (old, best) = (off(&self.colors, &near), off(&new, &near));
                // A palette of few colours knows nothing between them.
                if !self.colors.is_empty() && self.exact.is_empty() && old <= best * 1.3 + 2.0 {
                    return;
                }
                self.colors = new;
                self.exact.clear();
            }
        }
        self.table.clear();
        self.table
            .resize_with(1 << (3 * FINE), || AtomicU16::new(UNKNOWN));
    }

    fn near(&self, c: [f32; 3]) -> usize {
        let cell = c.map(|v| (v as usize) >> (8 - FINE));
        let slot = &self.table[((cell[0] << FINE) | cell[1]) << FINE | cell[2]];
        match slot.load(Ordering::Relaxed) {
            UNKNOWN => {
                let half = (1 << (8 - FINE)) as f32 / 2.0 - 0.5;
                let middle = cell.map(|v| (v << (8 - FINE)) as f32 + half);
                let i = nearest(&self.colors, middle).0;
                slot.store(i as u16, Ordering::Relaxed);
                i
            }
            i => usize::from(i),
        }
    }

    fn mixed(&self, c: [f32; 3], x: usize, y: usize) -> u8 {
        let mut all = [0u8; MIXED];
        let mut debt = [0.0f32; 3];
        for to in &mut all {
            let want: [f32; 3] = std::array::from_fn(|k| (c[k] + debt[k]).clamp(0.0, 255.0));
            let i = self.near(want);
            *to = i as u8;
            (0..3).for_each(|k| debt[k] += c[k] - self.colors[i][k]);
        }
        let light = |i: u8| {
            let [r, g, b] = self.colors[usize::from(i)];
            0.2126 * r + 0.7152 * g + 0.0722 * b
        };
        all.sort_unstable_by(|a, b| light(*a).total_cmp(&light(*b)).then(a.cmp(b)));
        all[order(x, y) * MIXED / 64]
    }

    /// The indexes of a picture `width` wide, its rows `stride` apart.
    pub fn apply(&self, rgba: &[u8], width: usize, out: &mut [u8], stride: usize) {
        if width == 0 || stride < width {
            return;
        }
        let rows = (rgba.len() / (8 * width)).min(out.len().div_ceil(stride));
        let each = rows.div_ceil(threads()).max(1);
        std::thread::scope(|s| {
            let parts = out
                .chunks_mut(stride * each)
                .zip(rgba.chunks(8 * width * each));
            for (n, (out, rgba)) in parts.enumerate() {
                s.spawn(move || {
                    let rows = out.chunks_mut(stride).zip(rgba.chunks_exact(8 * width));
                    for (y, (out, rgba)) in rows.enumerate() {
                        let y = n * each + y;
                        for (x, (to, p)) in out.iter_mut().zip(rgba.chunks_exact(8)).enumerate() {
                            *to = match color(p) {
                                None => HOLE,
                                Some(c) => match self.exact.get(&key(whole(c))) {
                                    Some(i) => *i,
                                    None => self.mixed(c, x, y),
                                },
                            };
                        }
                    }
                });
            }
        });
    }
}

/// 0 to 63 over 8 by 8 pixels, neighbours far apart.
fn order(x: usize, y: usize) -> usize {
    let q = x ^ y;
    (q & 4) >> 2 | (y & 4) >> 1 | (q & 2) << 1 | (y & 2) << 2 | (q & 1) << 4 | (y & 1) << 5
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(w: usize, h: usize, f: impl Fn(usize, usize) -> [f32; 4]) -> Vec<u8> {
        let mut out = Vec::new();
        for y in 0..h {
            for x in 0..w {
                for v in f(x, y) {
                    out.extend_from_slice(&((v * 65535.0).round() as u16).to_le_bytes());
                }
            }
        }
        out
    }

    fn shown(p: &Palette, px: &[u8], w: usize) -> Vec<[u8; 4]> {
        let mut out = vec![0; px.len() / 8];
        p.apply(px, w, &mut out, w);
        let words = p.words();
        let one = |i: u8| {
            let [a, r, g, b] = words[usize::from(i)].to_be_bytes();
            [r, g, b, a]
        };
        out.into_iter().map(one).collect()
    }

    #[test]
    fn a_picture_of_few_colours_keeps_every_one() {
        let px = picture(40, 30, |x, y| {
            let v = (x / 4 + y / 10 * 10) as f32;
            [
                v / 255.0,
                (v + 1.0) / 255.0,
                0.2,
                if x == 7 { 0.0 } else { 1.0 },
            ]
        });
        let mut p = Palette::default();
        p.fit(&px);
        for (got, px) in shown(&p, &px, 40).iter().zip(px.chunks_exact(8)) {
            match color(px) {
                Some(c) => assert_eq!(got[..3], whole(c)),
                None => assert_eq!(*got, [0; 4]),
            }
        }
    }

    /// Every 16 by 16 pixels have the colour that they had, although hardly one pixel does. The
    /// strongest colours of a picture that has them all, at its rim, are a little weaker: nothing
    /// in the palette near them is stronger.
    #[test]
    fn colours_between_those_of_the_palette_are_mixed() {
        let (w, h) = (256, 192);
        let px = picture(w, h, |x, y| {
            let (u, v) = (x as f32 / 255.0, y as f32 / 191.0);
            [u, v, (1.0 - u) * (1.0 - v), 1.0]
        });
        let mut p = Palette::default();
        p.fit(&px);
        let got = shown(&p, &px, w);
        let (mut worst, mut rim) = (0.0f32, 0.0f32);
        for by in (0..h).step_by(16) {
            for bx in (0..w).step_by(16) {
                let mut sum = [0.0f32; 3];
                for y in by..by + 16 {
                    for x in bx..bx + 16 {
                        let i = y * w + x;
                        let c = color(&px[8 * i..8 * i + 8]).expect("opaque");
                        (0..3).for_each(|k| sum[k] += f32::from(got[i][k]) - c[k]);
                    }
                }
                let inside = (16..w - 16).contains(&bx) && (16..h - 16).contains(&by);
                let most = if inside { &mut worst } else { &mut rim };
                *most = sum.iter().fold(*most, |m, v| m.max(v.abs() / 256.0));
            }
        }
        assert!(worst < 2.0, "a part is {worst} off");
        assert!(rim < 6.0, "a part of the rim is {rim} off");
    }

    /// Something small moves over a sky: the sky stays as it was, pixel for pixel.
    #[test]
    fn a_still_background_does_not_boil() {
        let (w, h) = (160, 120);
        let at = |n: usize| {
            picture(w, h, move |x, y| {
                let sky = [0.2 + y as f32 / 400.0, 0.4 + x as f32 / 500.0, 0.9, 1.0];
                let thing = (n * 20..n * 20 + 12).contains(&x) && (50..62).contains(&y);
                if thing { [0.9, 0.1, 0.1, 1.0] } else { sky }
            })
        };
        let mut p = Palette::default();
        p.fit(&at(0));
        let (first, words) = (shown(&p, &at(0), w), p.words());
        p.fit(&at(4));
        assert_eq!(p.words(), words, "the palette stays");
        let second = shown(&p, &at(4), w);
        for i in 0..w * h {
            if !(50..62).contains(&(i / w)) {
                assert_eq!(first[i], second[i]);
            }
        }
        // A red thing among blues is red.
        let red = first[55 * w + 5];
        assert!(red[0] > 215 && red[1] < 45, "{red:?}");
    }
}
