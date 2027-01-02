// SPDX-License-Identifier: GPL-3.0-only
//! Canonical frame layouts.
//!
//! Decoders produce dozens of pixel formats. The main process understands planar layouts
//! only (see `mish_media::frame`): Y'CbCr, G'B'R' or grey planes, little-endian, one
//! sample per element, 8/16-bit integers or 32-bit float. A frame in such a format is sent
//! as it is. One with the two colours beside each other in one plane, as graphics cards decode,
//! is taken apart on its way into shared memory, so that this is no copy more. Planes of half
//! floats become floats here. Any other format (packed, big-endian, paletted) is rearranged with
//! swscale into the nearest canonical one. None of this changes a value: only the order and width
//! of samples change.

use ff::ffi;
use ff::format::Pixel;
use ff::software::scaling;
use ffmpeg_next as ff;
use half::f16;
use mish_media::frame::{ColorDesc, Family, FrameDesc};

/// Layout of a canonical format.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub family: Family,
    pub bits: u8,
    pub alpha: bool,
    pub shift: [u8; 2],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Plan {
    Direct(Pixel, Layout),
    /// Both colours are in one plane.
    Split {
        to: Pixel,
        layout: Layout,
    },
    /// Planes of half floats. swscale makes 16 bits of them on the way, which cuts off all that is
    /// brighter than 1.
    Widen {
        to: Pixel,
        layout: Layout,
    },
    Convert {
        to: Pixel,
        layout: Layout,
    },
}

impl Plan {
    pub fn target(&self) -> (Pixel, Layout) {
        match *self {
            Plan::Direct(p, l)
            | Plan::Split { to: p, layout: l }
            | Plan::Widen { to: p, layout: l }
            | Plan::Convert { to: p, layout: l } => (p, l),
        }
    }
}

struct Desc {
    nb: usize,
    log2w: u8,
    log2h: u8,
    flags: u64,
    comp: [ffi::AVComponentDescriptor; 4],
}

fn desc(p: Pixel) -> Option<Desc> {
    let d = p.descriptor()?;
    // SAFETY: `descriptor()` returned a pointer into FFmpeg's static descriptor table,
    // valid for the life of the program.
    #[allow(unsafe_code)]
    let raw = unsafe { &*d.as_ptr() };
    Some(Desc {
        nb: usize::from(raw.nb_components),
        log2w: raw.log2_chroma_w,
        log2h: raw.log2_chroma_h,
        flags: raw.flags,
        comp: raw.comp,
    })
}

fn has(d: &Desc, flag: i32) -> bool {
    d.flags & flag as u64 != 0
}

/// The canonical layout of `p` if `p` is already canonical.
fn direct(p: Pixel, d: &Desc) -> Option<Layout> {
    use ffi::*;
    // Single-component formats (grey) are planar without saying so.
    if !(has(d, AV_PIX_FMT_FLAG_PLANAR) || d.nb == 1)
        || has(d, AV_PIX_FMT_FLAG_BE)
        || has(d, AV_PIX_FMT_FLAG_PAL)
        || has(d, AV_PIX_FMT_FLAG_HWACCEL)
        || has(d, AV_PIX_FMT_FLAG_BAYER)
        || has(d, AV_PIX_FMT_FLAG_BITSTREAM)
        || has(d, AV_PIX_FMT_FLAG_XYZ)
        || cfg!(target_endian = "big")
    {
        return None;
    }
    let comps = &d.comp[..d.nb];
    let depth = comps.first()?.depth;
    let float = has(d, AV_PIX_FMT_FLAG_FLOAT);
    let bytes = if float {
        if depth != 32 {
            return None;
        }
        4
    } else if depth <= 8 {
        1
    } else if depth <= 16 {
        2
    } else {
        return None;
    };
    if comps
        .iter()
        .any(|c| c.depth != depth || c.step != bytes || c.offset != 0 || c.shift != 0)
    {
        return None;
    }
    let planes: Vec<i32> = comps.iter().map(|c| c.plane).collect();
    let rgb = has(d, AV_PIX_FMT_FLAG_RGB);
    let alpha = has(d, AV_PIX_FMT_FLAG_ALPHA);
    let family = match (rgb, d.nb) {
        // R in plane 2, G in plane 0, B in plane 1.
        (true, 3 | 4) if planes[..3] == [2, 0, 1] => Family::Gbr,
        (false, 1) => Family::Gray,
        (false, 3 | 4) if planes[..3] == [0, 1, 2] => Family::Yuv,
        _ => return None,
    };
    if alpha && (d.nb != 4 || planes[3] != 3) {
        return None;
    }
    if family == Family::Yuv && float {
        return None;
    }
    let _ = p;
    Some(Layout {
        family,
        bits: depth as u8,
        alpha,
        shift: [d.log2w, d.log2h],
    })
}

/// Brightness in a plane of its own and both colours in another one: NV12, P010 and the like.
fn is_split(d: &Desc) -> bool {
    use ffi::*;
    let other = AV_PIX_FMT_FLAG_BE
        | AV_PIX_FMT_FLAG_RGB
        | AV_PIX_FMT_FLAG_PAL
        | AV_PIX_FMT_FLAG_HWACCEL
        | AV_PIX_FMT_FLAG_BAYER
        | AV_PIX_FMT_FLAG_BITSTREAM
        | AV_PIX_FMT_FLAG_XYZ
        | AV_PIX_FMT_FLAG_FLOAT
        | AV_PIX_FMT_FLAG_ALPHA;
    if d.nb != 3 || has(d, other) || !has(d, AV_PIX_FMT_FLAG_PLANAR) || cfg!(target_endian = "big")
    {
        return false;
    }
    let [y, u, v, _] = &d.comp;
    let bytes = if y.depth + y.shift > 8 { 2 } else { 1 };
    let same = |c: &AVComponentDescriptor| c.depth == y.depth && c.shift == y.shift;
    let sides = [u.offset, v.offset];
    (y.plane, y.step, y.offset) == (0, bytes, 0)
        && y.depth + y.shift <= 8 * bytes
        && [u, v]
            .iter()
            .all(|c| c.plane == 1 && c.step == 2 * bytes && same(c))
        && (sides == [0, bytes] || sides == [bytes, 0])
}

/// Half floats, each colour in a plane of its own, in the order of the canonical ones.
fn is_half(d: &Desc) -> bool {
    use ffi::*;
    let other = AV_PIX_FMT_FLAG_BE | AV_PIX_FMT_FLAG_HWACCEL | AV_PIX_FMT_FLAG_BITSTREAM;
    let planes: Vec<i32> = d.comp[..d.nb].iter().map(|c| c.plane).collect();
    let apart = |c: &AVComponentDescriptor| (c.depth, c.step, c.offset, c.shift) == (16, 2, 0, 0);
    has(d, AV_PIX_FMT_FLAG_FLOAT)
        && !has(d, other)
        && cfg!(target_endian = "little")
        && d.comp[..d.nb].iter().all(apart)
        && matches!(planes[..], [0] | [2, 0, 1] | [2, 0, 1, 3])
}

fn by_name(name: &str) -> Option<Pixel> {
    name.parse::<Pixel>().ok().filter(|p| *p != Pixel::None)
}

/// A canonical format for anything else, keeping depth, alpha and subsampling.
fn target(d: &Desc) -> Option<Pixel> {
    use ffi::*;
    let alpha = has(d, AV_PIX_FMT_FLAG_ALPHA) || has(d, AV_PIX_FMT_FLAG_PAL);
    let depth = d.comp[..d.nb.max(1)]
        .iter()
        .map(|c| c.depth)
        .max()
        .unwrap_or(8);
    let a = if alpha { "a" } else { "" };
    let suffix = |depth: i32| match depth {
        ..=8 => String::new(),
        9 | 10 | 12 | 14 => format!("{depth}le"),
        _ => "16le".to_owned(),
    };
    if has(d, AV_PIX_FMT_FLAG_FLOAT) && d.nb == 1 {
        return by_name("grayf32le");
    }
    if has(d, AV_PIX_FMT_FLAG_FLOAT) {
        return by_name(if alpha { "gbrapf32le" } else { "gbrpf32le" });
    }
    let rgb = has(d, AV_PIX_FMT_FLAG_RGB)
        || has(d, AV_PIX_FMT_FLAG_PAL)
        || has(d, AV_PIX_FMT_FLAG_BAYER)
        || has(d, AV_PIX_FMT_FLAG_XYZ);
    let gray = !rgb && d.nb <= 2;
    let names: Vec<String> = if gray && !alpha {
        vec![format!("gray{}", suffix(depth)), "gray16le".into()]
    } else if rgb || gray {
        vec![format!("gbr{a}p{}", suffix(depth)), format!("gbr{a}p16le")]
    } else {
        let sub = match (d.log2w, d.log2h) {
            (0, 0) => "444",
            (1, 0) => "422",
            (1, 1) => "420",
            (0, 1) => "440",
            (2, 0) => "411",
            (2, 2) => "410",
            _ => "444",
        };
        vec![
            format!("yuv{a}{sub}p{}", suffix(depth)),
            format!("yuv{a}{sub}p16le"),
            format!("yuv{a}444p16le"),
        ]
    };
    names.iter().find_map(|n| by_name(n))
}

pub fn plan(p: Pixel) -> Option<Plan> {
    let d = desc(p)?;
    if let Some(l) = direct(p, &d) {
        return Some(Plan::Direct(p, l));
    }
    let to = target(&d)?;
    let dd = desc(to)?;
    let layout = direct(to, &dd)?;
    if is_split(&d) && i32::from(layout.bits) == d.comp[0].depth {
        return Some(Plan::Split { to, layout });
    }
    if is_half(&d) {
        return Some(Plan::Widen { to, layout });
    }
    Some(Plan::Convert { to, layout })
}

/// The same picture with floats in place of half floats.
fn widened(frame: &ff::frame::Video, to: Pixel) -> Result<ff::frame::Video, String> {
    let (w, h) = (frame.width() as usize, frame.height() as usize);
    let mut out = ff::frame::Video::new(to, frame.width(), frame.height());
    if out.planes() != frame.planes() {
        return Err("no memory for the picture".into());
    }
    for p in 0..frame.planes() {
        let (from, step) = (frame.data(p), frame.stride(p));
        let stride = out.stride(p);
        let rows = out.data_mut(p).chunks_mut(stride).zip(from.chunks(step));
        for (out, from) in rows.take(h) {
            let (Some(out), Some(from)) = (out.get_mut(..w * 4), from.get(..w * 2)) else {
                return Err("decoder plane is smaller than its format".into());
            };
            let out = out.as_chunks_mut::<4>().0.iter_mut();
            for (o, v) in out.zip(from.as_chunks::<2>().0) {
                *o = f16::from_le_bytes(*v).to_f32().to_le_bytes();
            }
        }
    }
    // SAFETY: both are valid frames; only what describes the picture is copied.
    #[allow(unsafe_code)]
    let r = unsafe { ffi::av_frame_copy_props(out.as_mut_ptr(), frame.as_ptr()) };
    if r < 0 {
        return Err(format!("the picture could not be described ({r})"));
    }
    Ok(out)
}

/// Color description of a decoded frame in H.273 code points.
pub fn color_of(frame: &ff::frame::Video) -> ColorDesc {
    // SAFETY: `frame` wraps a valid AVFrame for the duration of the borrow.
    #[allow(unsafe_code)]
    let f = unsafe { &*frame.as_ptr() };
    ColorDesc {
        primaries: f.color_primaries as u8,
        transfer: f.color_trc as u8,
        matrix: f.colorspace as u8,
        range: f.color_range as u8,
        chroma_location: f.chroma_location as u8,
    }
}

/// Interlacing flags of a decoded frame: (interlaced, top field first).
pub fn interlace_of(frame: &ff::frame::Video) -> (bool, bool) {
    // SAFETY: as in `color_of`.
    #[allow(unsafe_code)]
    let flags = unsafe { (*frame.as_ptr()).flags };
    (
        flags & ffi::AV_FRAME_FLAG_INTERLACED != 0,
        flags & ffi::AV_FRAME_FLAG_TOP_FIELD_FIRST != 0,
    )
}

/// Where the samples of a plane are in the frame of the decoder.
#[derive(Clone, Copy, Debug)]
struct From {
    plane: usize,
    /// In samples: the first one, and from one to the next.
    first: usize,
    step: usize,
    /// They begin at this bit.
    shift: u32,
}

/// A decoded picture and how it is to be laid out. It stays where the decoder put it.
pub struct Canonical {
    pub desc: FrameDesc,
    frame: ff::frame::Video,
    from: Vec<From>,
    len: usize,
}

impl Canonical {
    /// Bytes of the packed planes.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Bytes it takes in memory.
    pub fn held(&self) -> usize {
        (0..self.frame.planes())
            .map(|i| self.frame.data(i).len())
            .sum()
    }

    #[cfg(test)]
    pub fn packed(&self) -> Vec<u8> {
        let mut out = vec![0; self.len];
        self.write_to(&mut out);
        out
    }

    /// Writes the planes, tightly packed, into the first [`Canonical::len`] bytes of `out`.
    pub fn write_to(&self, out: &mut [u8]) {
        let bps = self.desc.bytes_per_sample();
        let mut rest = &mut out[..self.len];
        let mut rows = Vec::new();
        for (p, from) in self.desc.planes.iter().zip(&self.from) {
            // They follow each other: see `packed`.
            let row = p.width as usize * bps;
            let (plane, after) = rest.split_at_mut(row * p.height as usize);
            rest = after;
            let (data, stride) = (self.frame.data(from.plane), self.frame.stride(from.plane));
            let wide = ((p.width as usize - 1) * from.step + from.first + 1) * bps;
            let of = |(y, out)| (out, &data[y * stride..y * stride + wide], *from);
            rows.extend(plane.chunks_exact_mut(row).enumerate().map(of));
        }
        // A picture of 4K is more than one core moves in the time there is.
        let many = if self.len > 4 << 20 { 4 } else { 1 };
        let each = rows.len().div_ceil(many).max(1);
        let copy = |rows: &mut [(&mut [u8], &[u8], From)]| {
            for (out, data, from) in rows {
                copy_row(out, data, *from, bps);
            }
        };
        std::thread::scope(|s| {
            let mut parts = rows.chunks_mut(each);
            let own = parts.next();
            for part in parts {
                s.spawn(move || copy(part));
            }
            if let Some(part) = own {
                copy(part);
            }
        });
    }
}

fn copy_row(out: &mut [u8], data: &[u8], from: From, bps: usize) {
    if from.step == 1 && from.shift == 0 {
        out.copy_from_slice(data);
    } else if bps == 1 {
        for (o, d) in out.iter_mut().zip(data[from.first..].chunks(from.step)) {
            *o = d[0] >> from.shift;
        }
    } else {
        // Plain numbers and whole pairs: the compiler makes many at once of it.
        let shift = from.shift;
        let of = |d: &[u8]| (u16::from_le_bytes([d[0], d[1]]) >> shift).to_le_bytes();
        let data = &data[from.first * 2..];
        for (o, d) in out.chunks_exact_mut(2).zip(data.chunks(from.step * 2)) {
            o.copy_from_slice(&of(d));
        }
    }
}

/// The same picture once more, without copying it.
fn shared(frame: &ff::frame::Video) -> Result<ff::frame::Video, String> {
    let mut out = ff::frame::Video::empty();
    // SAFETY: both are valid frames; `out` is empty and gets its own references to the buffers,
    // which nobody writes to while there is more than one.
    #[allow(unsafe_code)]
    let r = unsafe { ffi::av_frame_ref(out.as_mut_ptr(), frame.as_ptr()) };
    if r < 0 {
        return Err(format!("the picture could not be kept ({r})"));
    }
    Ok(out)
}

/// The canonical form of a decoded (software) frame.
pub fn canonicalize(
    frame: &ff::frame::Video,
    scaler: &mut Option<(Pixel, u32, u32, scaling::Context)>,
) -> Result<Canonical, String> {
    let fmt = frame.format();
    let plan = plan(fmt).ok_or_else(|| format!("pixel format {fmt:?} is not supported"))?;
    let (w, h) = (frame.width(), frame.height());
    let (src, (pix, layout)) = match plan {
        Plan::Direct(..) | Plan::Split { .. } => (shared(frame)?, plan.target()),
        Plan::Widen { to, .. } => (widened(frame, to)?, plan.target()),
        Plan::Convert { to, .. } => {
            let reuse = matches!(scaler, Some((f, sw, sh, _)) if *f == fmt && *sw == w && *sh == h);
            if !reuse {
                let flags = scaling::Flags::POINT
                    | scaling::Flags::BITEXACT
                    | scaling::Flags::ACCURATE_RND
                    | scaling::Flags::FULL_CHR_H_INT
                    | scaling::Flags::FULL_CHR_H_INP;
                let ctx = scaling::Context::get(fmt, w, h, to, w, h, flags)
                    .map_err(|e| format!("no conversion from {fmt:?}: {e}"))?;
                *scaler = Some((fmt, w, h, ctx));
            }
            let mut out = ff::frame::Video::empty();
            if let Some((_, _, _, ctx)) = scaler.as_mut() {
                ctx.run(frame, &mut out).map_err(|e| e.to_string())?;
            }
            out.set_color_space(frame.color_space());
            out.set_color_range(frame.color_range());
            (out, plan.target())
        }
    };
    let mut desc =
        mish_media::frame::packed(w, h, layout.family, layout.bits, layout.alpha, layout.shift);
    desc.pix_fmt = pix
        .descriptor()
        .map_or_else(String::new, |d| d.name().to_owned());
    desc.color = color_of(frame);
    let (il, tff) = interlace_of(frame);
    desc.interlaced = il;
    desc.top_field_first = tff;
    let len = desc.payload_len().map_err(|e| e.to_string())?;
    let bps = desc.bytes_per_sample();
    let comps = match plan {
        Plan::Split { .. } => self::desc(fmt).map(|d| d.comp),
        _ => None,
    };
    let from = |i: usize| match &comps {
        Some(c) => From {
            plane: c[i].plane as usize,
            first: c[i].offset as usize / bps,
            step: c[i].step as usize / bps,
            shift: c[i].shift as u32,
        },
        None => From {
            plane: i,
            first: 0,
            step: 1,
            shift: 0,
        },
    };
    let from: Vec<From> = (0..desc.planes.len()).map(from).collect();
    for (p, from) in desc.planes.iter().zip(&from) {
        let wide = ((p.width as usize - 1) * from.step + from.first + 1) * bps;
        let there = from.plane < src.planes();
        let stride = if there { src.stride(from.plane) } else { 0 };
        if stride < wide || src.data(from.plane).len() < stride * (p.height as usize - 1) + wide {
            return Err("decoder plane is smaller than its format".into());
        }
    }
    Ok(Canonical {
        desc,
        frame: src,
        from,
        len,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name_of(p: Pixel) -> String {
        match plan(p).unwrap() {
            Plan::Direct(p, _)
            | Plan::Split { to: p, .. }
            | Plan::Widen { to: p, .. }
            | Plan::Convert { to: p, .. } => p.descriptor().unwrap().name().to_owned(),
        }
    }

    #[test]
    fn canonical_targets() {
        let cases = [
            ("yuv420p", "yuv420p"),
            ("yuvj422p", "yuvj422p"),
            ("yuv420p10le", "yuv420p10le"),
            ("yuva444p12le", "yuva444p12le"),
            ("nv12", "yuv420p"),
            ("p010le", "yuv420p10le"),
            ("yuyv422", "yuv422p"),
            ("uyvy422", "yuv422p"),
            ("rgb24", "gbrp"),
            ("rgba", "gbrap"),
            ("bgr0", "gbrp"),
            ("rgb48be", "gbrp16le"),
            ("rgba64be", "gbrap16le"),
            ("pal8", "gbrap"),
            ("gray", "gray"),
            ("gray16be", "gray16le"),
            ("ya8", "gbrap"),
            ("gbrp10le", "gbrp10le"),
            ("gbrapf32le", "gbrapf32le"),
            ("gbrpf16le", "gbrpf32le"),
            ("gbrapf16le", "gbrapf32le"),
            ("grayf16le", "grayf32le"),
            ("yuv420p10be", "yuv420p10le"),
        ];
        for (from, want) in cases {
            let p: Pixel = from.parse().unwrap();
            assert_eq!(name_of(p), want, "{from}");
        }
    }

    /// Light brighter than white, and less than none, stays what it is.
    #[test]
    fn half_floats_keep_their_values() {
        for name in ["gbrpf16le", "gbrapf16le", "grayf16le"] {
            let p: Pixel = name.parse().expect(name);
            assert!(matches!(plan(p), Some(Plan::Widen { .. })), "{name}");
            let mut frame = ff::frame::Video::new(p, 33, 5);
            let value = |plane: usize, x: usize| (x as f32 - 4.0) * 1.5 + plane as f32 * 1000.0;
            for i in 0..frame.planes() {
                let stride = frame.stride(i);
                for row in frame.data_mut(i).chunks_mut(stride) {
                    for (x, v) in row[..66].as_chunks_mut::<2>().0.iter_mut().enumerate() {
                        *v = f16::from_f32(value(i, x)).to_le_bytes();
                    }
                }
            }
            let c = canonicalize(&frame, &mut None).expect(name);
            assert_eq!(c.desc.bits, 32);
            let bytes = c.packed();
            for (n, v) in bytes.as_chunks::<4>().0.iter().enumerate() {
                let want = f16::from_f32(value(n / (33 * 5), n % 33)).to_f32();
                assert_eq!(f32::from_le_bytes(*v), want, "{name}: {n}");
            }
        }
    }

    /// Colours taken apart here are what swscale makes of them, in every such format.
    #[test]
    fn colours_beside_each_other_are_taken_apart() {
        let names = [
            "nv12", "nv21", "nv16", "nv24", "nv42", "nv20le", "p010le", "p012le", "p016le",
            "p210le", "p212le", "p216le", "p410le", "p412le", "p416le",
        ];
        let mut tried = 0;
        for name in names {
            let p: Pixel = name.parse().expect(name);
            let Some(Plan::Split { to, .. }) = plan(p) else {
                panic!("{name} is not taken apart: {:?}", plan(p));
            };
            for (w, h) in [(34, 18), (33, 17), (2048, 1100)] {
                let mut frame = ff::frame::Video::new(p, w, h);
                let depth = desc(p).expect(name).comp[0];
                let mut x = 12345u32;
                for i in 0..frame.planes() {
                    for d in frame.data_mut(i).chunks_exact_mut(2) {
                        x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                        let mut v = (x >> 16) as u16;
                        if depth.depth > 8 {
                            v = (v >> (16 - depth.depth)) << depth.shift;
                        }
                        d.copy_from_slice(&v.to_le_bytes());
                    }
                }
                let c = canonicalize(&frame, &mut None).expect(name);
                // More room than it needs, as in shared memory.
                let mut out = vec![7u8; c.len() + 5];
                c.write_to(&mut out);
                assert_eq!(out[c.len()..], [7; 5]);

                let flags = scaling::Flags::POINT
                    | scaling::Flags::BITEXACT
                    | scaling::Flags::ACCURATE_RND
                    | scaling::Flags::FULL_CHR_H_INT
                    | scaling::Flags::FULL_CHR_H_INP;
                let Ok(mut sws) = scaling::Context::get(p, w, h, to, w, h, flags) else {
                    continue;
                };
                let mut there = ff::frame::Video::empty();
                sws.run(&frame, &mut there).expect(name);
                let c = canonicalize(&there, &mut None).expect(name);
                let mut want = vec![7u8; out.len()];
                c.write_to(&mut want);
                assert!(out == want, "{name} {w} x {h}");
                tried += 1;
            }
        }
        assert!(tried > 30, "{tried}");
    }
}
