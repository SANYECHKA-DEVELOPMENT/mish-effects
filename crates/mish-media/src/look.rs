// SPDX-License-Identifier: GPL-3.0-only
//! What the pictures of a file say about how it is to be read, where the file itself does not:
//! whether its colours are multiplied with its transparency, and whether its fields hold film.
//!
//! A guess is made only where the pictures leave little doubt. Otherwise the file is read as
//! files of its kind usually are, and the settings of the footage say the rest.

use crate::client::{Handle, MediaClient};
use crate::frame::{Family, FrameDesc, code, to_rgba};
use crate::proto::{MediaInfo, VideoInfo};
use mish_core::film::{CYCLE, Film};
use mish_core::frames::is_exr;
use mish_core::project::{AlphaMode, FieldMode, Footage};
use std::path::Path;

/// Frames looked at for transparency, and places looked at for film.
const PLACES: u64 = 4;
/// Pixels of a picture that are looked at, roughly. Of larger ones only some rows are.
const PIXELS: u64 = 8 << 20;
/// Rows at a time: whole samples of the coarsest chroma.
const ROWS: u32 = 64;

/// Sets what the pictures of an open file tell about `footage`, which was just made for it.
/// What cannot be read tells nothing: the file says so itself once it is shown.
pub fn interpret(client: &mut MediaClient, h: Handle, info: &MediaInfo, footage: &mut Footage) {
    let Some(v) = &info.video else { return };
    if v.alpha {
        let mut all = Alpha::default();
        for frame in places(v.frames, 1) {
            let _ = client.video(h, frame, |desc, bytes| all.add(desc, bytes));
        }
        // OpenEXR keeps its colours multiplied. Programs that do not know this are told apart.
        let usual = info.container.contains("exr") || is_exr(Path::new(&footage.path));
        let multiplied = if usual {
            !all.plainly_straight()
        } else {
            all.premultiplied().unwrap_or(false)
        };
        footage.alpha = if multiplied {
            AlphaMode::Premultiplied
        } else {
            AlphaMode::Straight
        };
    }
    if footage.may_be_film()
        && let Some((fields, film)) = film(client, h, v)
    {
        footage.fields = fields;
        footage.pulldown = Some(film.start);
    }
}

/// The first of `many` frames at some places of a file, each place once.
fn places(frames: u64, many: u64) -> Vec<u64> {
    let last = frames.saturating_sub(many);
    let mut all: Vec<u64> = (0..PLACES).map(|i| last / (PLACES - 1) * i).collect();
    all.dedup();
    all
}

/// The brightest colour of pixels and how opaque they are, added up.
#[derive(Clone, Copy, Debug, Default)]
struct Sum {
    pixels: u64,
    color: f64,
    alpha: f64,
}

impl Sum {
    fn add(&mut self, color: f32, alpha: f32) {
        self.pixels += 1;
        self.color += f64::from(color);
        self.alpha += f64::from(alpha);
    }
}

/// What is seen of the transparency of pictures.
#[derive(Clone, Copy, Debug, Default)]
struct Alpha {
    /// Pixels that are neither clear nor opaque.
    partly: u64,
    /// Pixels brighter than they could be if their colour was multiplied.
    brighter: u64,
    faint: Sum,
    dense: Sum,
    /// The planes were brightness and colour, which were made smaller: edges are not exact.
    coarse: bool,
}

/// `desc` with nothing but the rows from `y`, a multiple of [`ROWS`].
fn rows(desc: &FrameDesc, y: u32) -> FrameDesc {
    let mut d = desc.clone();
    d.height = ROWS.min(desc.height - y);
    // It is guessed from the height.
    if d.family == Family::Yuv && d.color.matrix == code::MATRIX_UNSPECIFIED {
        d.color.matrix = if desc.height >= 720 {
            code::MATRIX_BT709
        } else {
            code::MATRIX_SMPTE170M
        };
    }
    for (i, p) in d.planes.iter_mut().enumerate() {
        let chroma = d.family == Family::Yuv && (i == 1 || i == 2);
        let shift = if chroma { d.chroma_shift[1] } else { 0 };
        p.offset += u64::from(y >> shift) * p.stride;
        p.height = d.height.div_ceil(1 << shift);
    }
    d
}

impl Alpha {
    fn add(&mut self, desc: &FrameDesc, bytes: &[u8]) {
        if !desc.alpha || desc.validate(bytes.len()).is_err() {
            return;
        }
        self.coarse |= desc.family == Family::Yuv;
        let over = if self.coarse { 0.06 } else { 0.012 };
        let all = u64::from(desc.width) * u64::from(desc.height);
        let step = all.div_ceil(PIXELS).max(1) as usize;
        let mut px = vec![0.0; desc.width as usize * ROWS as usize * 4];
        for y in (0..desc.height).step_by(ROWS as usize * step) {
            let part = rows(desc, y);
            let px = &mut px[..desc.width as usize * part.height as usize * 4];
            if to_rgba(&part, bytes, px).is_err() {
                return;
            }
            for p in px.as_chunks::<4>().0 {
                let (c, a) = (p[0].max(p[1]).max(p[2]), p[3]);
                // Damaged numbers say nothing.
                if !(c.is_finite() && a.is_finite()) {
                    continue;
                }
                let partly = (0.02..0.98).contains(&a);
                self.partly += u64::from(partly);
                self.brighter += u64::from(a < 0.98 && c > a + over);
                if (0.05..0.35).contains(&a) {
                    self.faint.add(c, a);
                } else if a > 0.65 {
                    self.dense.add(c, a);
                }
            }
        }
    }

    /// For files whose colours are multiplied as a rule and may be brighter than white: such a
    /// colour can be above its alpha all the same. Straight ones do not get darker with it.
    fn plainly_straight(&self) -> bool {
        let darker = self.darker().map_or(0.0, |(darker, _)| darker);
        self.brighter >= 16 && (0.75..1.35).contains(&darker)
    }

    /// How bright the faint pixels are beside the dense ones, and how bright they would be if all
    /// of them had the same colour, multiplied. Straight it is 1.
    fn darker(&self) -> Option<(f64, f64)> {
        let (faint, dense) = (self.faint, self.dense);
        if faint.pixels < 16 || dense.pixels < 16 || dense.color / dense.pixels as f64 <= 0.02 {
            return None;
        }
        let mean = |s: f64, of: Sum| s / of.pixels as f64;
        Some((
            mean(faint.color, faint) / mean(dense.color, dense),
            mean(faint.alpha, faint) / mean(dense.alpha, dense),
        ))
    }

    /// Whether the colours are multiplied; `None` if the pictures do not tell.
    ///
    /// A multiplied colour is never brighter than its alpha, and gets darker as the alpha does.
    /// The first alone would also be so in a dark picture.
    fn premultiplied(&self) -> Option<bool> {
        if self.partly < 16 {
            // Colour where nothing is to be seen can only be straight.
            return (self.brighter >= 16).then_some(false);
        }
        let share = self.brighter as f64 / self.partly as f64;
        let few = if self.coarse { 0.02 } else { 0.002 };
        if share > few && self.faint.pixels < 16 {
            return Some(false);
        }
        let (darker, multiplied) = self.darker()?;
        let between = multiplied.sqrt();
        if share <= few {
            (0.25 * multiplied..between)
                .contains(&darker)
                .then_some(true)
        } else {
            (darker > between || share > 0.5).then_some(false)
        }
    }
}

/// Frames looked at in one place: three cycles, and one to begin with.
const WINDOW: u64 = 3 * CYCLE as u64 + 1;
/// Blocks a picture is compared in, in samples and lines.
const BLOCK: usize = 32;

/// The brightness of a picture, one sample of two.
struct Light {
    wide: usize,
    lines: Vec<Vec<f32>>,
}

impl Light {
    fn of(desc: &FrameDesc, bytes: &[u8]) -> Option<Light> {
        desc.validate(bytes.len()).ok()?;
        let p = desc.planes.first()?;
        let most = ((1u64 << desc.bits.min(16)) - 1) as f32;
        let size = desc.bytes_per_sample();
        let line = |y: u32| {
            let from = (p.offset + u64::from(y) * p.stride) as usize;
            let row = &bytes[from..from + p.width as usize * size];
            let of = |s: &[u8]| match *s {
                [v] => f32::from(v) / most,
                [a, b] => f32::from(u16::from_le_bytes([a, b])) / most,
                [a, b, c, d] => f32::from_le_bytes([a, b, c, d]),
                _ => 0.0,
            };
            row.chunks_exact(size).step_by(2).map(of).collect()
        };
        Some(Light {
            wide: p.width.div_ceil(2) as usize,
            lines: (0..p.height).map(line).collect(),
        })
    }

    /// How much each field differs from that of another picture: where it does most, so that
    /// something small that moves is seen.
    fn change(&self, other: &Light) -> Option<[f32; 2]> {
        if self.wide != other.wide || self.lines.len() != other.lines.len() {
            return None;
        }
        let of = |field: usize| {
            let across = self.wide.div_ceil(BLOCK);
            let mut all = Vec::new();
            for from in (0..self.lines.len()).step_by(BLOCK) {
                let to = (from + BLOCK).min(self.lines.len());
                let mut sums = vec![(0.0f32, 0u32); across];
                for y in (from..to).filter(|y| y % 2 == field) {
                    let both = self.lines[y].iter().zip(&other.lines[y]);
                    for (x, (a, b)) in both.enumerate() {
                        let s = &mut sums[x / BLOCK];
                        *s = (s.0 + (a - b).abs(), s.1 + 1);
                    }
                }
                all.extend(sums.iter().filter(|s| s.1 > 0).map(|s| s.0 / s.1 as f32));
            }
            all.sort_by(|a, b| b.total_cmp(a));
            let most = all.len().div_ceil(20).max(1);
            all.iter().take(most).sum::<f32>() / most as f32
        };
        Some([of(0), of(1)])
    }
}

/// What a place in a file says about film.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Says {
    Film(FieldMode, u8),
    /// It moves as video does.
    Video,
    /// Too little moves.
    Nothing,
}

/// Which of five frames repeats a field of the one before it, by how much the field of each
/// frame from `first` on changed.
fn repeats(first: u64, change: &[f32]) -> Result<u64, Says> {
    let mut worst = [0.0f32; CYCLE as usize];
    for (n, c) in (first..).zip(change) {
        let w = &mut worst[(n % u64::from(CYCLE)) as usize];
        *w = w.max(*c);
    }
    let mut order: Vec<usize> = (0..worst.len()).collect();
    order.sort_by(|a, b| worst[*a].total_cmp(&worst[*b]));
    let (best, next) = (worst[order[0]], worst[order[1]]);
    if next < 0.006 {
        Err(Says::Nothing)
    } else if best < 0.3 * next {
        Ok(order[0] as u64)
    } else if best > 0.6 * next {
        Err(Says::Video)
    } else {
        Err(Says::Nothing)
    }
}

/// `change` is that of the upper and the lower field of each frame from `first` on.
fn cadence(first: u64, change: &[[f32; 2]]) -> Says {
    let of = |field: usize| {
        let own: Vec<f32> = change.iter().map(|c| c[field]).collect();
        repeats(first, &own)
    };
    let (upper, lower) = match (of(0), of(1)) {
        (Ok(u), Ok(l)) => (u, l),
        (Err(Says::Video), _) | (_, Err(Says::Video)) => return Says::Video,
        _ => return Says::Nothing,
    };
    let cycle = u64::from(CYCLE);
    // The first field is repeated by the third frame of the cycle, the second by the fifth, or by
    // the fourth on tapes of 24 frames.
    let start = |first: u64| ((first + cycle - 2) % cycle) as u8;
    match (lower + cycle - upper) % cycle {
        1 | 2 => Says::Film(FieldMode::UpperFirst, start(upper)),
        3 | 4 => Says::Film(FieldMode::LowerFirst, start(lower)),
        // Whole frames that are there twice.
        _ => Says::Video,
    }
}

/// The film in a video, if it is the same wherever one looks.
fn film(client: &mut MediaClient, h: Handle, v: &VideoInfo) -> Option<(FieldMode, Film)> {
    let rate = f64::from(v.rate[0]) / f64::from(v.rate[1].max(1));
    // Nobody has interlaced video of more lines than these.
    let small = v.width <= 1920 && v.height <= 1088;
    if v.still || v.times.is_some() || !small || !Film::fits(rate) || v.frames < WINDOW {
        return None;
    }
    let mut found = None;
    for at in places(v.frames, WINDOW) {
        let mut before: Option<Light> = None;
        let mut change = Vec::new();
        for n in at..at + WINDOW {
            let now = client.video(h, n, Light::of).ok()??;
            if let Some(b) = &before {
                change.push(now.change(b)?);
            }
            before = Some(now);
        }
        match cadence(at + 1, &change) {
            Says::Nothing => {}
            Says::Film(fields, start) if found.is_none_or(|f| f == (fields, start)) => {
                found = Some((fields, start));
            }
            // Cut after it became video, or half of it is video: no one rule gives it back.
            _ => return None,
        }
    }
    found.map(|(fields, start)| (fields, Film { start }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::packed;

    /// A disc with a soft edge in front of nothing, as `write` keeps colour and alpha.
    fn disc(color: [f32; 3], write: fn(f32, f32) -> f32, family: Family) -> Alpha {
        let (w, h) = (160u32, 130u32);
        let desc = packed(w, h, family, 16, true, [0, 0]);
        let mut planes = vec![Vec::new(); 4];
        for y in 0..h {
            for x in 0..w {
                let (dx, dy) = (x as f32 - 80.0, y as f32 - 65.0);
                let a = ((60.0 - dx.hypot(dy)) / 30.0).clamp(0.0, 1.0);
                let [r, g, b] = color.map(|c| write(c, a));
                for (p, v) in planes.iter_mut().zip([g, b, r, a]) {
                    p.extend(((v * 65535.0) as u16).to_le_bytes());
                }
            }
        }
        let mut all = Alpha::default();
        all.add(&desc, &planes.concat());
        all
    }

    #[test]
    fn multiplied_colours_are_told_from_straight_ones() {
        let gbr = |c, write| disc(c, write, Family::Gbr).premultiplied();
        for c in [[1.0, 0.5, 0.0], [0.3, 0.3, 0.3], [0.1, 0.05, 0.08]] {
            assert_eq!(gbr(c, |c, a| c * a), Some(true), "{c:?}");
        }
        for c in [[1.0, 0.5, 0.0], [0.3, 0.3, 0.3]] {
            assert_eq!(gbr(c, |c, _| c), Some(false), "{c:?}");
            // Most programs write black where nothing is to be seen.
            let clean = |c, a| if a > 0.0 { c } else { 0.0 };
            assert_eq!(gbr(c, clean), Some(false), "{c:?}");
        }
        // Black is the same in both, and one opacity alone may be either.
        assert_eq!(gbr([0.0; 3], |c, _| c), None);
        assert_eq!(gbr([0.4; 3], |_, a| if a > 0.5 { 0.2 } else { 0.0 }), None);
    }

    #[test]
    fn of_a_large_picture_some_rows_are_enough() {
        let (w, h) = (8192u32, 2100u32);
        let desc = packed(w, h, Family::Gbr, 8, true, [0, 0]);
        let one = (w * h) as usize;
        let mut bytes = vec![0u8; one * 4];
        for (i, b) in bytes.iter_mut().enumerate() {
            let a = (i % one) % 256;
            *b = if i >= 3 * one { a } else { a / 2 } as u8;
        }
        let mut all = Alpha::default();
        all.add(&desc, &bytes);
        assert_eq!(all.premultiplied(), Some(true));
        assert!(all.partly < PIXELS + u64::from(w * ROWS));
    }

    /// How the fields of frames change if they show these pictures.
    fn changes(fields: &[[u32; 2]]) -> Vec<[f32; 2]> {
        let of = |a: u32, b: u32| if a == b { 0.002 } else { 0.08 };
        let each = fields.windows(2);
        each.map(|w| [0, 1].map(|i| of(w[0][i], w[1][i]))).collect()
    }

    #[test]
    fn film_is_found_wherever_it_begins_and_whichever_field_is_first() {
        for (cycle, name) in [
            ([[0, 0], [1, 1], [1, 2], [2, 3], [3, 3]], "3:2"),
            ([[0, 0], [1, 1], [1, 2], [2, 2], [3, 3]], "advanced"),
        ] {
            for start in 0..5u8 {
                let frames = (0..16usize).map(|n| {
                    let n = n + 5 - usize::from(start);
                    cycle[n % 5].map(|k: u32| k + 4 * (n / 5) as u32)
                });
                let upper: Vec<[u32; 2]> = frames.collect();
                let lower: Vec<[u32; 2]> = upper.iter().map(|[a, b]| [*b, *a]).collect();
                let says = |f: &[[u32; 2]]| cadence(1, &changes(f));
                let want = |m| Says::Film(m, start);
                assert_eq!(says(&upper), want(FieldMode::UpperFirst), "{name}");
                assert_eq!(says(&lower), want(FieldMode::LowerFirst), "{name}");
            }
        }
    }

    #[test]
    fn video_is_not_taken_for_film() {
        let all = |of: fn(u32) -> [u32; 2]| (0..16).map(of).collect::<Vec<_>>();
        let says = |f: Vec<[u32; 2]>| cadence(1, &changes(&f));
        assert_eq!(says(all(|n| [n, n])), Says::Video, "whole frames");
        assert_eq!(says(all(|n| [2 * n, 2 * n + 1])), Says::Video, "fields");
        assert_eq!(says(all(|n| [n * 4 / 5; 2])), Says::Video, "frames twice");
        assert_eq!(says(all(|_| [1, 1])), Says::Nothing, "a still");
    }
}
