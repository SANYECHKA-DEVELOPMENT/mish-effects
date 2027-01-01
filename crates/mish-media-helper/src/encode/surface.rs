// SPDX-License-Identifier: GPL-3.0-only
//! Encoders that take nothing but pictures in the memory of the graphics card: VAAPI on Linux.
//! Ours are in the memory of the processor, so each is copied there first.

use crate::video::Fail;
use ff::ffi;
use ff::format::Pixel;
use ffmpeg_next as ff;
use std::ptr;

/// Pictures that an encoder may hold on to at once: it looks ahead, and keeps some to refer to.
const POOL: i32 = 32;

/// The card, and memory on it for pictures of one size and layout.
pub struct Surface {
    frames: *mut ffi::AVBufferRef,
}

fn said(what: &str, r: i32) -> Fail {
    Fail::new(format!("{what}: {}", ff::Error::from(r)))
}

impl Surface {
    /// Opens the card, and gives an encoder that is not open yet its memory. `held` is how the
    /// pictures are called there, `plain` how they are laid out.
    pub fn attach(
        enc: &mut ff::codec::encoder::video::Video,
        device: ffi::AVHWDeviceType,
        held: Pixel,
        plain: Pixel,
        [w, h]: [u32; 2],
    ) -> Result<Surface, Fail> {
        let mut card: *mut ffi::AVBufferRef = ptr::null_mut();
        // SAFETY: `card` receives a new reference on success; no name and no options.
        #[allow(unsafe_code)]
        let r = unsafe {
            ffi::av_hwdevice_ctx_create(&mut card, device, ptr::null(), ptr::null_mut(), 0)
        };
        if r < 0 || card.is_null() {
            return Err(said("no such device", r));
        }
        // SAFETY: `card` is a device. The frames take a reference to it of their own, and ours is
        // given back at once. They are ours until `Drop`, and are set up before `init`.
        #[allow(unsafe_code)]
        let (own, r) = unsafe {
            let frames = ffi::av_hwframe_ctx_alloc(card);
            ffi::av_buffer_unref(&mut card);
            if frames.is_null() {
                return Err(Fail::new("no memory for pictures of the card"));
            }
            let own = Surface { frames };
            let c = (*frames).data as *mut ffi::AVHWFramesContext;
            (*c).format = held.into();
            (*c).sw_format = plain.into();
            (*c).width = w as i32;
            (*c).height = h as i32;
            (*c).initial_pool_size = POOL;
            (own, ffi::av_hwframe_ctx_init(frames))
        };
        if r < 0 {
            return Err(said("no pictures of this kind on the card", r));
        }
        // SAFETY: the encoder is not open, and gets a reference of its own that it frees.
        #[allow(unsafe_code)]
        unsafe {
            (*enc.as_mut_ptr()).hw_frames_ctx = ffi::av_buffer_ref(own.frames);
        }
        Ok(own)
    }

    /// A copy of the picture on the card, with its time and its colours.
    pub fn upload(&self, from: &ff::frame::Video) -> Result<ff::frame::Video, Fail> {
        let mut to = ff::frame::Video::empty();
        // SAFETY: the frames are set up, `to` is empty and gets a buffer of theirs, and `from` is
        // a picture of their size and layout.
        #[allow(unsafe_code)]
        let r = unsafe {
            match ffi::av_hwframe_get_buffer(self.frames, to.as_mut_ptr(), 0) {
                r if r < 0 => r,
                _ => match ffi::av_hwframe_transfer_data(to.as_mut_ptr(), from.as_ptr(), 0) {
                    r if r < 0 => r,
                    _ => ffi::av_frame_copy_props(to.as_mut_ptr(), from.as_ptr()),
                },
            }
        };
        if r < 0 {
            return Err(said("a picture could not be copied to the card", r));
        }
        Ok(to)
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        // SAFETY: made by `av_hwframe_ctx_alloc`, and given back only here.
        #[allow(unsafe_code)]
        unsafe {
            ffi::av_buffer_unref(&mut self.frames);
        }
    }
}

// VAAPI is for Linux with a card, which no test machine has. Direct3D 12 of Windows takes its
// pictures the same way, by the same calls.
#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn pictures_reach_an_encoder_on_the_card() {
        ff::init().expect("ffmpeg");
        let (w, h) = (640u32, 368u32);
        let Some(codec) = ff::encoder::find_by_name("h264_d3d12va") else {
            return;
        };
        let ctx = ff::codec::Context::new_with_codec(codec);
        let mut enc = ctx.encoder().video().expect("an encoder");
        enc.set_width(w);
        enc.set_height(h);
        enc.set_format(Pixel::D3D12);
        enc.set_time_base(ff::Rational(1, 25));
        enc.set_bit_rate(4_000_000);
        enc.set_gop(12);
        enc.set_max_b_frames(0);
        let device = ffi::AVHWDeviceType::AV_HWDEVICE_TYPE_D3D12VA;
        let card = Surface::attach(&mut enc, device, Pixel::D3D12, Pixel::NV12, [w, h]);
        let card = match card {
            Ok(c) => c,
            Err(e) => {
                eprintln!("skipping: {}", e.message);
                return;
            }
        };
        let mut plain = ff::frame::Video::new(Pixel::NV12, w, h);
        for plane in 0..2 {
            let data = plain.data_mut(plane).iter_mut();
            data.enumerate()
                .for_each(|(i, b)| *b = 40 + (i % 151) as u8);
        }
        plain.set_pts(Some(7));
        let there = card.upload(&plain).expect("a copy");
        assert_eq!(there.pts(), Some(7));
        let back = crate::hw::download(&there, &mut crate::hw::Pool::default()).expect("back");
        for plane in 0..2 {
            let rows = plain.plane_height(plane) as usize;
            for y in 0..rows {
                let row = |f: &ff::frame::Video| {
                    let at = y * f.stride(plane);
                    f.data(plane)[at..at + w as usize].to_vec()
                };
                assert_eq!(row(&back), row(&plain), "plane {plane}, row {y}");
            }
        }
        // Not every card encodes, but one that does takes what was copied.
        let Ok(mut open) = enc.open_as(codec) else {
            eprintln!("skipping: the card does not encode");
            return;
        };
        let mut packets = 0;
        for n in 0..5 {
            plain.set_pts(Some(n));
            open.send_frame(&card.upload(&plain).expect("a copy"))
                .expect("taken");
            while open.receive_packet(&mut ff::Packet::empty()).is_ok() {
                packets += 1;
            }
        }
        open.send_eof().expect("the end");
        while open.receive_packet(&mut ff::Packet::empty()).is_ok() {
            packets += 1;
        }
        assert_eq!(packets, 5);
    }
}
