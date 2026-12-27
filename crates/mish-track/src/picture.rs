// SPDX-License-Identifier: GPL-3.0-only
//! A picture to look for something in.

/// Three colours a pixel, rows from the top. Whatever numbers they are, equal steps should look
/// about equal: values as they go to a screen do, linear light does not.
///
/// Places are in pixels from the top left corner, so the middle of the first pixel is at 0.5.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Picture {
    width: usize,
    height: usize,
    data: Vec<[f32; 3]>,
    /// Where its corner is in the whole picture, and the size of that.
    corner: [usize; 2],
    whole: [usize; 2],
}

impl Picture {
    /// `None` if there are not as many pixels as the size says, or none at all.
    pub fn new(width: usize, height: usize, data: Vec<[f32; 3]>) -> Option<Picture> {
        let right = width > 0 && width.checked_mul(height) == Some(data.len()) && height > 0;
        right.then_some(Picture {
            width,
            height,
            data,
            corner: [0; 2],
            whole: [width, height],
        })
    }

    /// It is only the part of a picture of the size `whole` that begins at `corner`. Places are
    /// those in the whole one. `None` if it does not lie within.
    pub fn part_of(self, corner: [usize; 2], whole: [usize; 2]) -> Option<Picture> {
        let ends = [corner[0] + self.width, corner[1] + self.height];
        let inside = ends[0] <= whole[0] && ends[1] <= whole[1];
        inside.then_some(Picture {
            corner,
            whole,
            ..self
        })
    }

    /// From four bytes a pixel, premultiplied by the last one.
    pub fn from_rgba8(width: usize, height: usize, bytes: &[u8]) -> Option<Picture> {
        let (pixels, rest) = bytes.as_chunks::<4>();
        let of = |p: &[u8; 4]| [p[0], p[1], p[2]].map(|v| f32::from(v) / 255.0);
        let data: Vec<_> = pixels.iter().map(of).collect();
        Picture::new(width, height, data).filter(|_| rest.is_empty())
    }

    /// The colours of a pixel, by its place in the whole picture.
    pub fn pixel(&self, x: usize, y: usize) -> Option<[f32; 3]> {
        let (x, y) = (
            x.checked_sub(self.corner[0])?,
            y.checked_sub(self.corner[1])?,
        );
        let i = (x < self.width).then_some(y * self.width + x)?;
        self.data.get(i).copied()
    }

    /// The size of the whole picture.
    pub fn size(&self) -> [usize; 2] {
        self.whole
    }

    /// The part around a place, as far as there is any: with where its corner is, which is at a
    /// multiple of `step`.
    pub(crate) fn part(&self, at: [f64; 2], far: [f64; 2], step: usize) -> (Picture, [f64; 2]) {
        let size = [self.width, self.height];
        let at = [0, 1].map(|i| at[i] - self.corner[i] as f64);
        let range = [0, 1].map(|i| {
            let from = (at[i] - far[i]).max(0.0) as usize / step * step;
            let from = from.min((size[i] - 1) / step * step);
            let to = ((at[i] + far[i]).max(0.0).ceil() as usize).clamp(from + 1, size[i]);
            (from, to)
        });
        let [(x0, x1), (y0, y1)] = range;
        let lines = (y0..y1).flat_map(|y| &self.data[y * self.width + x0..y * self.width + x1]);
        let part = Picture {
            width: x1 - x0,
            height: y1 - y0,
            data: lines.copied().collect(),
            corner: [0; 2],
            whole: [x1 - x0, y1 - y0],
        };
        let corner = [x0 + self.corner[0], y0 + self.corner[1]];
        (part, corner.map(|v| v as f64))
    }

    /// A little softer. Between the pixels a picture is smoother than on them, so that grain is
    /// weaker there and everything seems to fit better: this takes the difference away.
    pub(crate) fn soft(&self) -> Picture {
        const K: [f32; 5] = [0.0625, 0.25, 0.375, 0.25, 0.0625];
        let (w, h) = (self.width as isize, self.height as isize);
        let along = |from: &[[f32; 3]], dx: isize, dy: isize| {
            let mut out = Vec::with_capacity(from.len());
            for y in 0..h {
                for x in 0..w {
                    let mut sum = [0.0; 3];
                    for (k, d) in K.iter().zip(-2..=2) {
                        let (x, y) = ((x + d * dx).clamp(0, w - 1), (y + d * dy).clamp(0, h - 1));
                        let p = from[(y * w + x) as usize];
                        (0..3).for_each(|c| sum[c] += k * p[c]);
                    }
                    out.push(sum);
                }
            }
            out
        };
        Picture {
            data: along(&along(&self.data, 1, 0), 0, 1),
            ..*self
        }
    }

    /// Of half the size, each pixel from the four in its place.
    pub(crate) fn half(&self) -> Picture {
        let (w, h) = (self.width.div_ceil(2), self.height.div_ceil(2));
        let mut data = Vec::with_capacity(w * h);
        for y in 0..h {
            let y1 = (2 * y + 1).min(self.height - 1);
            for x in 0..w {
                let x1 = (2 * x + 1).min(self.width - 1);
                let four = [[2 * x, 2 * y], [x1, 2 * y], [2 * x, y1], [x1, y1]];
                let mut sum = [0.0; 3];
                for [x, y] in four {
                    let p = self.data[y * self.width + x];
                    (0..3).for_each(|c| sum[c] += p[c] / 4.0);
                }
                data.push(sum);
            }
        }
        Picture {
            width: w,
            height: h,
            data,
            corner: [0; 2],
            whole: [w, h],
        }
    }

    /// Between the pixels, with the slopes to the right and down. `None` outside.
    pub(crate) fn at(&self, x: f64, y: f64) -> Option<[[f32; 3]; 3]> {
        let (w, h) = (self.width as f64, self.height as f64);
        if !(x >= 0.0 && y >= 0.0 && x <= w && y <= h) {
            return None;
        }
        // The outer half of the outer pixels has nothing to go over into.
        let (x, y) = ((x - 0.5).clamp(0.0, w - 1.0), (y - 0.5).clamp(0.0, h - 1.0));
        let (x0, y0) = (x as usize, y as usize);
        let (x1, y1) = ((x0 + 1).min(self.width - 1), (y0 + 1).min(self.height - 1));
        let (fx, fy) = ((x - x0 as f64) as f32, (y - y0 as f64) as f32);
        let p = |x: usize, y: usize| &self.data[y * self.width + x];
        let (a, b, c, d) = (p(x0, y0), p(x1, y0), p(x0, y1), p(x1, y1));
        let mut out = [[0.0; 3]; 3];
        for i in 0..3 {
            let (top, low) = (a[i] + (b[i] - a[i]) * fx, c[i] + (d[i] - c[i]) * fx);
            out[0][i] = top + (low - top) * fy;
            out[1][i] = (b[i] - a[i]) * (1.0 - fy) + (d[i] - c[i]) * fy;
            out[2][i] = low - top;
        }
        Some(out)
    }
}
