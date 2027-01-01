// SPDX-License-Identifier: GPL-3.0-only
//! Which encoders write a format, the best first, and how each is set.

use ff::ffi::AVHWDeviceType;
use ff::format::Pixel;
use ffmpeg_next as ff;
use mish_media::proto::VideoCodec;

/// An encoder by its name in FFmpeg, and the pictures it gets.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Choice {
    pub name: &'static str,
    pub pixel: Pixel,
    /// The card that the pictures are copied to first, and how they are called there.
    pub card: Option<(AVHWDeviceType, Pixel)>,
}

const fn plain(name: &'static str, pixel: Pixel) -> Choice {
    Choice {
        name,
        pixel,
        card: None,
    }
}

/// Of the graphics card. All systems compile all of it, and use their own.
fn on_card(codec: VideoCodec) -> Vec<Choice> {
    use VideoCodec::*;
    let (yuv, nv12, p010) = (Pixel::YUV420P, Pixel::NV12, Pixel::P010LE);
    let va = |name, pixel| Choice {
        name,
        pixel,
        card: Some((AVHWDeviceType::AV_HWDEVICE_TYPE_VAAPI, Pixel::VAAPI)),
    };
    let (mac, windows, linux) = match codec {
        H264 => (
            vec![plain("h264_videotoolbox", yuv)],
            vec![
                plain("h264_nvenc", yuv),
                plain("h264_qsv", nv12),
                plain("h264_amf", yuv),
                plain("h264_mf", nv12),
            ],
            vec![plain("h264_nvenc", yuv), va("h264_vaapi", nv12)],
        ),
        Hevc => (
            vec![plain("hevc_videotoolbox", yuv)],
            vec![
                plain("hevc_nvenc", yuv),
                plain("hevc_qsv", nv12),
                plain("hevc_amf", yuv),
                plain("hevc_mf", nv12),
            ],
            vec![plain("hevc_nvenc", yuv), va("hevc_vaapi", nv12)],
        ),
        HevcTen => (
            vec![plain("hevc_videotoolbox", p010)],
            vec![
                plain("hevc_nvenc", p010),
                plain("hevc_qsv", p010),
                plain("hevc_amf", p010),
            ],
            vec![plain("hevc_nvenc", p010), va("hevc_vaapi", p010)],
        ),
        Av1 => (
            vec![],
            vec![
                plain("av1_nvenc", p010),
                plain("av1_qsv", p010),
                plain("av1_amf", p010),
            ],
            vec![plain("av1_nvenc", p010), va("av1_vaapi", p010)],
        ),
        _ => return Vec::new(),
    };
    if cfg!(target_os = "macos") {
        mac
    } else if cfg!(target_os = "windows") {
        windows
    } else {
        linux
    }
}

/// Of the processor.
fn by_hand(codec: VideoCodec) -> Vec<Choice> {
    use VideoCodec::*;
    match codec {
        H264 => vec![
            plain("libx264", Pixel::YUV420P),
            plain("libopenh264", Pixel::YUV420P),
        ],
        Hevc => vec![plain("libx265", Pixel::YUV420P)],
        HevcTen => vec![plain("libx265", Pixel::YUV420P10LE)],
        Av1 => vec![
            plain("libsvtav1", Pixel::YUV420P10LE),
            plain("libaom-av1", Pixel::YUV420P10LE),
        ],
        Vp9 => vec![plain("libvpx-vp9", Pixel::YUVA420P)],
        ProResProxy | ProResLt | ProRes422 | ProRes422Hq => {
            vec![plain("prores_ks", Pixel::YUV422P10LE)]
        }
        ProRes4444 | ProRes4444Xq => vec![plain("prores_ks", Pixel::YUVA444P10LE)],
        DnxhrLb | DnxhrSq | DnxhrHq => vec![plain("dnxhd", Pixel::YUV422P)],
        DnxhrHqx => vec![plain("dnxhd", Pixel::YUV422P10LE)],
        Dnxhr444 => vec![plain("dnxhd", Pixel::YUV444P10LE)],
        Gif => vec![plain("gif", Pixel::PAL8)],
        Apng => vec![plain("apng", Pixel::RGBA)],
        // It makes Y'CbCr of this by the rules of WebP, which are not those of video.
        Webp => vec![plain("libwebp_anim", Pixel::BGRA)],
    }
}

pub fn choices(codec: VideoCodec, hardware: bool) -> Vec<Choice> {
    let mut all = if hardware { on_card(codec) } else { Vec::new() };
    all.extend(by_hand(codec));
    all
}

/// The formats that this build of FFmpeg can write on any computer.
pub fn writes() -> Vec<VideoCodec> {
    let there = |c: &Choice| ff::encoder::find_by_name(c.name).is_some();
    let all = VideoCodec::ALL.into_iter();
    all.filter(|c| by_hand(*c).iter().any(there)).collect()
}

/// Bits for a pixel of a frame, for formats that are given so many a second.
pub fn bits(codec: VideoCodec) -> Option<f64> {
    use VideoCodec::*;
    Some(match codec {
        H264 => 0.12,
        Hevc | HevcTen => 0.08,
        Av1 => 0.06,
        Vp9 => 0.1,
        _ => return None,
    })
}

/// What the encoder is told besides the size and the speed.
pub fn options(codec: VideoCodec, name: &str) -> Vec<(&'static str, &'static str)> {
    use VideoCodec::*;
    let prores = |profile, alpha| {
        let mut all = vec![("profile", profile), ("vendor", "apl0")];
        if alpha {
            all.push(("alpha_bits", "16"));
        }
        all
    };
    match (codec, name) {
        (_, "libx264") => vec![("preset", "medium")],
        (_, "libx265") => vec![("preset", "medium"), ("x265-params", "log-level=error")],
        (HevcTen, "hevc_amf") => vec![("profile", "main10")],
        (_, "libsvtav1") => vec![("preset", "8")],
        (_, "libaom-av1") => vec![("cpu-used", "6"), ("row-mt", "1")],
        // Frames that are not shown would have no alpha.
        (_, "libvpx-vp9") => vec![
            ("deadline", "good"),
            ("cpu-used", "4"),
            ("row-mt", "1"),
            ("auto-alt-ref", "0"),
        ],
        (ProResProxy, _) => prores("proxy", false),
        (ProResLt, _) => prores("lt", false),
        (ProRes422, _) => prores("standard", false),
        (ProRes422Hq, _) => prores("hq", false),
        (ProRes4444, _) => prores("4444", true),
        (ProRes4444Xq, _) => prores("4444xq", true),
        (DnxhrLb, _) => vec![("profile", "dnxhr_lb")],
        (DnxhrSq, _) => vec![("profile", "dnxhr_sq")],
        (DnxhrHq, _) => vec![("profile", "dnxhr_hq")],
        (DnxhrHqx, _) => vec![("profile", "dnxhr_hqx")],
        (Dnxhr444, _) => vec![("profile", "dnxhr_444")],
        (Apng, _) => vec![("pred", "mixed")],
        (Webp, _) => vec![("quality", "90")],
        _ => Vec::new(),
    }
}

/// Whether each frame is a whole picture, so that each core can have one.
pub fn apart(name: &str) -> bool {
    matches!(name, "prores_ks" | "dnxhd" | "apng")
}
