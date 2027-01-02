// SPDX-License-Identifier: GPL-3.0-only
//! How much room a render needs on the disk, told before it starts. It is a guess: how small a
//! picture gets depends on what is in it.

use crate::Kind;
use mish_core::Comp;
use mish_media::proto::VideoCodec;

/// Bits for a pixel of a frame, of a picture with a good deal in it.
fn bits(kind: Kind) -> f64 {
    use VideoCodec::*;
    match kind {
        Kind::Movie(c) => match c {
            H264 => 0.12,
            Hevc | HevcTen => 0.08,
            Av1 => 0.06,
            Vp9 => 0.1,
            ProResProxy => 0.9,
            ProResLt => 2.0,
            ProRes422 => 2.9,
            ProRes422Hq => 4.4,
            ProRes4444 => 6.6,
            ProRes4444Xq => 10.0,
            DnxhrLb => 0.9,
            DnxhrSq => 2.9,
            DnxhrHq | DnxhrHqx => 4.4,
            Dnxhr444 => 8.8,
            Gif => 3.0,
            Apng => 12.0,
            Webp => 1.0,
        },
        Kind::Png8 => 12.0,
        Kind::Png16 => 40.0,
        Kind::Exr | Kind::ExrLayers => 64.0,
        Kind::Wav => 0.0,
    }
}

/// Bytes that the disk needs for `frames` of `c` written like this, while it is rendered.
pub fn room_needed(kind: Kind, c: &Comp, frames: i64) -> u64 {
    let frames = frames.max(0) as f64;
    let pixels = f64::from(c.settings.width) * f64::from(c.settings.height);
    let layers = match kind {
        Kind::ExrLayers => 1 + crate::layers::named(c).len(),
        _ => 1,
    };
    let picture = pixels * bits(kind) / 8.0 * frames * layers as f64;
    // A film is joined out of its pieces. If there is no room for both they give way, all but one.
    let film = matches!(kind, Kind::Movie(k) if !k.is_picture());
    let picture = if film { picture * 1.1 } else { picture };
    let fps = c.settings.frame_rate;
    let seconds = frames * f64::from(fps.den()) / f64::from(fps.num()).max(1.0);
    let sound = if film || kind == Kind::Wav {
        seconds * 48_000.0 * 6.0
    } else {
        0.0
    };
    (picture + sound) as u64
}
