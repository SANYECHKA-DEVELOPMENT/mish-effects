// SPDX-License-Identifier: GPL-3.0-only
//! One message of every kind.
#![allow(dead_code)]

use mish_media::frame::{ColorDesc, Family, packed};
use mish_media::objects::{Found, Wanted};
use mish_media::planar::Planar;
use mish_media::proto::*;
use mish_media::sandbox::Hold;

pub fn info() -> MediaInfo {
    MediaInfo {
        container: "mov".into(),
        duration: 2.0,
        video: Some(VideoInfo {
            codec: "h264".into(),
            width: 64,
            height: 36,
            sample_aspect: [16, 11],
            frames: 50,
            rate: [25, 1],
            times: Some(vec![0.0, 0.04, 0.1, 1.5]),
            still: false,
            pix_fmt: "yuv420p".into(),
            bits: 8,
            alpha: false,
            color: ColorDesc {
                primaries: 1,
                transfer: 1,
                matrix: 1,
                range: 1,
                chroma_location: 1,
            },
            field_order: FieldOrder::TopFirst,
            rotation: 90,
            hardware: None,
            layers: vec!["depth".into()],
        }),
        audio: Some(AudioInfo {
            codec: "aac".into(),
            sample_rate: 48_000,
            channels: 2,
            duration: 2.0,
        }),
        sounds: vec![mish_core::project::SoundTrack {
            name: "Microphone".into(),
            language: "eng".into(),
            channels: 1,
            main: true,
            readable: true,
        }],
        warnings: vec!["one".into()],
    }
}

pub fn responses() -> Vec<Response> {
    let frame = |family, bits, alpha, shift| Response::Frame {
        desc: packed(16, 10, family, bits, alpha, shift),
    };
    vec![
        Response::Hello {
            protocol: PROTOCOL,
            pid: 1,
            ffmpeg: "9.1".into(),
            hold: Hold::Partly("an old kernel".into()),
        },
        Response::Done,
        Response::Opened {
            file: 1,
            info: Box::new(info()),
        },
        frame(Family::Yuv, 8, false, [1, 1]),
        frame(Family::Yuv, 10, true, [1, 0]),
        frame(Family::Gbr, 32, true, [0, 0]),
        frame(Family::Gray, 16, false, [0, 0]),
        Response::Object {
            found: Found {
                sets: vec!["objects".into()],
                object: Some("one".into()),
            },
        },
        Response::Audio { count: 64 },
        Response::NeedSpace { len: 1 << 20 },
        Response::Formats {
            video: VideoCodec::ALL.to_vec(),
        },
        Response::EncodeStarted {
            id: 1,
            video: Some("libx264".into()),
            audio: Some("aac".into()),
            takes: Some(Planar::Nv12),
        },
        Response::Error {
            kind: ErrorKind::OutOfRange,
            message: "no".into(),
        },
    ]
}

pub fn requests() -> Vec<Request> {
    let settings = |codec, sound| EncodeSettings {
        video: Some(VideoEncode {
            codec,
            width: 64,
            height: 36,
            rate: [25, 1],
            pixel_aspect: [1, 1],
            bit_rate: Some(1_000_000),
            hardware: false,
        }),
        audio: Some(AudioEncode {
            codec: sound,
            rate: 48_000,
        }),
    };
    vec![
        Request::Hello { protocol: PROTOCOL },
        Request::Attach {
            name: "name".into(),
            len: 1 << 20,
        },
        Request::Open {
            path: "a.mov".into(),
            sequence: None,
            hardware: false,
            layer: None,
        },
        Request::Open {
            path: "a_001.png".into(),
            sequence: Some([1, 3]),
            hardware: false,
            layer: Some("depth".into()),
        },
        Request::Close { file: 1 },
        Request::Video { file: 1, frame: 3 },
        Request::Objects {
            file: 1,
            frame: 0,
            wanted: Wanted {
                set: String::new(),
                ids: vec![1, 2],
                colors: false,
            },
        },
        Request::ObjectAt {
            file: 1,
            frame: 0,
            set: "objects".into(),
            at: [0.5, 0.5],
        },
        Request::Audio {
            file: 1,
            tracks: Some(vec![0, 2]),
            start: 100,
            count: 512,
            rate: 44_100,
        },
        Request::Formats,
        Request::EncodeStart {
            path: "a.mp4".into(),
            settings: settings(VideoCodec::H264, AudioCodec::Aac),
        },
        Request::EncodeStart {
            path: "a.mov".into(),
            settings: settings(VideoCodec::ProRes4444, AudioCodec::Pcm24),
        },
        Request::EncodeVideo {
            id: 1,
            width: 64,
            height: 36,
            planar: true,
        },
        Request::EncodeAudio { id: 1, count: 1024 },
        Request::JoinStart {
            path: "a.mp4".into(),
            first: "00000.mp4".into(),
            rate: [25, 1],
            audio: settings(VideoCodec::H264, AudioCodec::Aac).audio,
        },
        Request::JoinPiece {
            id: 1,
            path: "00001.mp4".into(),
        },
        Request::EncodeFinish { id: 1 },
    ]
}
