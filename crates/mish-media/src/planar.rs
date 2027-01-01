// SPDX-License-Identifier: GPL-3.0-only
//! How the picture of an encoder lies in shared memory, if the graphics card makes it: brightness
//! and colour in planes of their own, limited range BT.709. It is a half to a fifth of what 16-bit
//! RGBA takes, and the processor has nothing to convert.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Planar {
    /// 8 bits, colour at half the size each way: Y, U, V.
    Yuv420,
    /// The same with U and V beside each other in one plane.
    Nv12,
    /// [`Planar::Yuv420`] and alpha, 8 bits.
    Yuva420,
    /// 10 bits in the lower part of 16, colour at half the size each way.
    Yuv420Ten,
    /// 10 bits in the upper part of 16, U and V beside each other: what graphics cards encode.
    P010,
    /// 8 bits, colour at half the width.
    Yuv422,
    /// 10 bits in 16, colour at half the width.
    Yuv422Ten,
    /// 10 bits in 16, colour at the whole size.
    Yuv444Ten,
    /// 10 bits in 16, colour at the whole size, and alpha.
    Yuva444Ten,
}

/// A plane: where it begins, how far its rows are apart, and what is in a row. All in bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plane {
    pub at: usize,
    pub stride: usize,
    pub row: usize,
    pub rows: usize,
}

impl Planar {
    pub const ALL: [Planar; 9] = [
        Planar::Yuv420,
        Planar::Nv12,
        Planar::Yuva420,
        Planar::Yuv420Ten,
        Planar::P010,
        Planar::Yuv422,
        Planar::Yuv422Ten,
        Planar::Yuv444Ten,
        Planar::Yuva444Ten,
    ];

    /// Whether the last plane says how opaque a pixel is.
    pub fn alpha(self) -> bool {
        matches!(self, Planar::Yuva420 | Planar::Yuva444Ten)
    }

    /// The planes of a picture, in the order of FFmpeg. Rows begin at multiples of four bytes: a
    /// shader writes four at once.
    pub fn planes(self, width: u32, height: u32) -> Vec<Plane> {
        let (w, h) = (width as usize, height as usize);
        let (cw, ch) = (w.div_ceil(2), h.div_ceil(2));
        let sizes: &[(usize, usize)] = match self {
            Planar::Yuv420 => &[(w, h), (cw, ch), (cw, ch)],
            Planar::Nv12 => &[(w, h), (2 * cw, ch)],
            Planar::Yuva420 => &[(w, h), (cw, ch), (cw, ch), (w, h)],
            Planar::Yuv420Ten => &[(2 * w, h), (2 * cw, ch), (2 * cw, ch)],
            Planar::P010 => &[(2 * w, h), (4 * cw, ch)],
            Planar::Yuv422 => &[(w, h), (cw, h), (cw, h)],
            Planar::Yuv422Ten => &[(2 * w, h), (2 * cw, h), (2 * cw, h)],
            Planar::Yuv444Ten => &[(2 * w, h); 3],
            Planar::Yuva444Ten => &[(2 * w, h); 4],
        };
        let mut at = 0;
        let one = |&(row, rows): &(usize, usize)| {
            let stride = row.next_multiple_of(4);
            let p = Plane {
                at,
                stride,
                row,
                rows,
            };
            at += stride * rows;
            p
        };
        sizes.iter().map(one).collect()
    }

    /// How many bytes a picture has.
    pub fn len(self, width: u32, height: u32) -> usize {
        let all = self.planes(width, height);
        all.last().map_or(0, |p| p.at + p.stride * p.rows)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn planes_follow_each_other() {
        let p = Planar::Yuv420.planes(6, 4);
        let at = |at, stride, row, rows| Plane {
            at,
            stride,
            row,
            rows,
        };
        assert_eq!(p, [at(0, 8, 6, 4), at(32, 4, 3, 2), at(40, 4, 3, 2)]);
        assert_eq!(Planar::Yuv420.len(6, 4), 48);
        assert_eq!(Planar::Nv12.len(1920, 1080), 1920 * 1080 * 3 / 2);
        assert_eq!(Planar::P010.len(1920, 1080), 1920 * 1080 * 3);
        assert_eq!(Planar::Yuv422Ten.len(1920, 1080), 1920 * 1080 * 4);
        assert_eq!(Planar::Yuva444Ten.len(1920, 1080), 1920 * 1080 * 8);
        for p in Planar::ALL {
            for plane in p.planes(7, 5) {
                assert!(plane.at % 4 == 0 && plane.stride % 4 == 0 && plane.row <= plane.stride);
            }
        }
    }
}
