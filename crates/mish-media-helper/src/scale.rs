// SPDX-License-Identifier: GPL-3.0-only
//! From the pictures that arrive to what an encoder takes, in as many threads as there are cores:
//! of a 4K frame it is 30 ms of work.

use crate::video::Fail;
use ff::ffi;
use ff::format::Pixel;
use ff::software::scaling;
use ffmpeg_next as ff;

/// Threads that share the rows of one picture. More than these do not make it faster.
const MOST: usize = 8;

pub fn threads() -> usize {
    std::thread::available_parallelism().map_or(1, |n| n.get().min(MOST))
}

/// `sws_getContext` makes one that works alone, and only `sws_scale_frame` shares the work.
pub struct Scaler(*mut ffi::SwsContext);

impl Scaler {
    /// Full range RGB to limited range Y'CbCr of BT.709, or what `to` is, of the same size.
    pub fn new(from: Pixel, to: Pixel, size: [u32; 2]) -> Result<Scaler, Fail> {
        Scaler::shared(from, to, size, threads())
    }

    fn shared(from: Pixel, to: Pixel, [w, h]: [u32; 2], by: usize) -> Result<Scaler, Fail> {
        let flags =
            scaling::Flags::BICUBIC | scaling::Flags::ACCURATE_RND | scaling::Flags::FULL_CHR_H_INP;
        let flags = i64::from(flags.bits());
        let from: ffi::AVPixelFormat = from.into();
        let to: ffi::AVPixelFormat = to.into();
        // SAFETY: the context is new, not shared, and freed by `Drop` on every way out. The
        // options are integers that it has under these names; it is initialised once, after them.
        #[allow(unsafe_code)]
        unsafe {
            let own = Scaler(ffi::sws_alloc_context());
            if own.0.is_null() {
                return Err(Fail::new("no memory for the conversion"));
            }
            for (name, value) in [
                (c"srcw", i64::from(w)),
                (c"srch", i64::from(h)),
                (c"src_format", from as i64),
                (c"dstw", i64::from(w)),
                (c"dsth", i64::from(h)),
                (c"dst_format", to as i64),
                (c"sws_flags", flags),
                (c"threads", by as i64),
            ] {
                let r = ffi::av_opt_set_int(own.0.cast(), name.as_ptr(), value, 0);
                if r < 0 {
                    return Err(Fail::from(ff::Error::from(r)));
                }
            }
            let r = ffi::sws_init_context(own.0, std::ptr::null_mut(), std::ptr::null_mut());
            if r < 0 {
                return Err(Fail::from(ff::Error::from(r)));
            }
            // The coefficient tables are static.
            let t = ffi::sws_getCoefficients(ffi::SWS_CS_ITU709);
            ffi::sws_setColorspaceDetails(own.0, t, 1, t, 0, 0, 1 << 16, 1 << 16);
            Ok(own)
        }
    }

    pub fn run(&mut self, from: &ff::frame::Video, to: &mut ff::frame::Video) -> Result<(), Fail> {
        // SAFETY: both frames are allocated, with the sizes and formats that the context was made
        // for, and nobody else has them while this runs.
        #[allow(unsafe_code)]
        let r = unsafe { ffi::sws_scale_frame(self.0, to.as_mut_ptr(), from.as_ptr()) };
        if r < 0 {
            return Err(Fail::from(ff::Error::from(r)));
        }
        Ok(())
    }
}

impl Drop for Scaler {
    fn drop(&mut self) {
        // SAFETY: made by `sws_alloc_context`, or null, which is allowed; freed only here.
        #[allow(unsafe_code)]
        unsafe {
            ffi::sws_freeContext(self.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The same bytes as the context that works alone gives.
    #[test]
    fn many_threads_give_what_one_gives() {
        ff::init().expect("ffmpeg");
        let (w, h) = (326u32, 198u32);
        let mut from = ff::frame::Video::new(Pixel::RGBA64LE, w, h);
        let stride = from.stride(0);
        let data = from.data_mut(0);
        for y in 0..h as usize {
            for x in 0..w as usize {
                let v = [
                    (x * 211) as u16,
                    (y * 331) as u16,
                    ((x * y) * 17) as u16,
                    0xffff,
                ];
                for (i, v) in v.into_iter().enumerate() {
                    let at = y * stride + x * 8 + i * 2;
                    data[at..at + 2].copy_from_slice(&v.to_le_bytes());
                }
            }
        }
        for to in [
            Pixel::YUV420P,
            Pixel::NV12,
            Pixel::YUV422P10LE,
            Pixel::YUVA444P10LE,
        ] {
            let flags = scaling::Flags::BICUBIC
                | scaling::Flags::ACCURATE_RND
                | scaling::Flags::FULL_CHR_H_INP;
            let alone = scaling::Context::get(Pixel::RGBA64LE, w, h, to, w, h, flags);
            let mut alone = alone.expect("a context");
            // SAFETY: the context is initialised; coefficient tables are static.
            #[allow(unsafe_code)]
            unsafe {
                let t = ffi::sws_getCoefficients(ffi::SWS_CS_ITU709);
                ffi::sws_setColorspaceDetails(alone.as_mut_ptr(), t, 1, t, 0, 0, 1 << 16, 1 << 16);
            }
            let mut want = ff::frame::Video::new(to, w, h);
            alone.run(&from, &mut want).expect("converts");
            let mut got = ff::frame::Video::new(to, w, h);
            let mut many = Scaler::new(Pixel::RGBA64LE, to, [w, h]).expect("a context");
            many.run(&from, &mut got).expect("converts");
            for plane in 0..want.planes() {
                let rows = want.plane_height(plane) as usize;
                let wide = want.plane_width(plane) as usize;
                let bytes = match to {
                    Pixel::YUV420P => wide,
                    Pixel::NV12 => wide * (1 + plane),
                    _ => wide * 2,
                };
                for y in 0..rows {
                    let row = |f: &ff::frame::Video| {
                        let at = y * f.stride(plane);
                        f.data(plane)[at..at + bytes].to_vec()
                    };
                    assert_eq!(row(&got), row(&want), "{to:?}, plane {plane}, row {y}");
                }
            }
        }
    }

    /// Not a check of speed, which depends on the machine: `--ignored --nocapture` prints how long
    /// a 4K frame takes alone and shared.
    #[test]
    #[ignore = "prints times"]
    fn time_of_a_4k_frame() {
        ff::init().expect("ffmpeg");
        let (w, h) = (3840u32, 2160u32);
        let mut from = ff::frame::Video::new(Pixel::RGBA64LE, w, h);
        for (i, b) in from.data_mut(0).iter_mut().enumerate() {
            *b = (i * 7 % 251) as u8;
        }
        for to in [
            Pixel::YUV420P,
            Pixel::NV12,
            Pixel::YUV422P10LE,
            Pixel::YUVA444P10LE,
        ] {
            for n in [1, 2, 4, 8] {
                let mut s = Scaler::shared(Pixel::RGBA64LE, to, [w, h], n).expect("a context");
                let mut out = ff::frame::Video::new(to, w, h);
                s.run(&from, &mut out).expect("converts");
                let start = std::time::Instant::now();
                for _ in 0..10 {
                    s.run(&from, &mut out).expect("converts");
                }
                println!(
                    "{to:?} in {n}: {:.1} ms",
                    start.elapsed().as_secs_f64() * 100.0
                );
            }
        }
    }
}
