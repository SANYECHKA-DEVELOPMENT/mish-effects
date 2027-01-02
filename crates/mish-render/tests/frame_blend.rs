// SPDX-License-Identifier: GPL-3.0-only
//! Frames of a video that is slower or faster than the composition, blended.

mod common;

use common::{B, at, engine};
use mish_core::layer::{LayerKind, Switch};
use mish_core::project::{AlphaMode, BitDepth, Footage, FootageMeta};
use mish_core::{Command, FrameRate, Id, LayerRef, Time};
use mish_render::{CancelToken, Image, Media, RenderSettings};
use std::sync::Arc;

const FRAMES: u64 = 60;

/// Every frame has a brightness of its own, and a corner that is half there.
struct Counted(f64);

fn shade(frame: f64) -> f32 {
    (frame.clamp(0.0, FRAMES as f64 - 1.0) / 64.0) as f32
}

impl Media for Counted {
    fn frame(&self, _: Id, seconds: f64) -> Option<Arc<Image>> {
        let v = shade((seconds * self.0 + 1e-3).floor());
        let mut px: Vec<f32> = [v, v, v, 1.0].repeat(16);
        px[..4].copy_from_slice(&[v * 0.5, v * 0.5, v * 0.5, 0.5]);
        Some(Arc::new(Image::new(4, 4, px)))
    }
}

fn scene(rate: u32, still: bool, on: bool) -> (B, Id) {
    let mut b = B::new();
    b.depth(BitDepth::ThirtyTwo, false, None);
    let item = b.p().peek_id();
    let mut footage = Footage::file("/video.mov");
    footage.alpha = AlphaMode::Premultiplied;
    footage.meta = Some(FootageMeta {
        width: 4,
        height: 4,
        frames: if still { 1 } else { FRAMES },
        frame_rate: FrameRate::new(rate, 1).expect("rate"),
        duration: Time(FRAMES as i64 * common::S / i64::from(rate)),
        has_video: true,
        has_audio: false,
        still,
        sounds: Vec::new(),
        layers: Vec::new(),
    });
    b.ap(Command::AddFootage {
        id: item,
        name: "video".into(),
        parent: None,
        footage,
    });
    let c = b.comp(8, 8, [0.0; 3]);
    let l: LayerRef = b.layer(c, LayerKind::Footage { item }, [2.0, 2.0]);
    b.ap(Command::SetSwitch {
        at: l,
        switch: Switch::FrameBlend,
        on,
    });
    (b, c)
}

/// The brightness and the opacity in the corner of the layer and in its middle.
fn seen(e: &mut mish_render::Engine, (b, c): &(B, Id), rate: u32, frame: i64) -> [[f32; 2]; 2] {
    let settings = RenderSettings {
        transparent: true,
        ..RenderSettings::default()
    };
    let t = FrameRate::FPS_30.frame_to_time(frame);
    let media = Counted(f64::from(rate));
    let made = e
        .render(b.p(), *c, t, &settings, &media, &CancelToken::new())
        .expect("render");
    let px = e.read_f32(&made).expect("read");
    [(2, 2), (4, 4)].map(|(x, y)| {
        let p = at(&px, 8, x, y);
        [p[0], p[3]]
    })
}

fn check(got: [[f32; 2]; 2], v: f32, what: &str) {
    let want = [[v * 0.5, 0.5], [v, 1.0]];
    for (g, w) in got.iter().flatten().zip(want.iter().flatten()) {
        assert!((g - w).abs() < 2e-5, "{what}: {got:?} instead of {want:?}");
    }
}

#[test]
fn slow_video_goes_evenly_from_frame_to_frame() {
    let Some(mut e) = engine() else {
        return;
    };
    let (on, off) = (scene(10, false, true), scene(10, false, false));
    for f in 0..9 {
        let exact = f as f64 / 3.0;
        let v = exact as f32 / 64.0;
        check(seen(&mut e, &on, 10, f), v, &format!("frame {f}"));
        let v = shade(exact.floor());
        check(seen(&mut e, &off, 10, f), v, &format!("frame {f} without"));
    }
}

#[test]
fn fast_video_mixes_all_that_goes_by() {
    let Some(mut e) = engine() else {
        return;
    };
    let on = scene(120, false, true);
    for f in [0, 3, 7] {
        let mean = (0..4).map(|i| shade((f * 4 + i) as f64)).sum::<f32>() / 4.0;
        check(seen(&mut e, &on, 120, f), mean, &format!("frame {f}"));
    }
}

/// At its own rate, or as good as that, nothing is mixed; nor is a picture that stands still.
#[test]
fn a_video_at_its_own_rate_stays_sharp() {
    let Some(mut e) = engine() else {
        return;
    };
    let on = scene(30, false, true);
    for f in [0, 1, 17] {
        check(seen(&mut e, &on, 30, f), shade(f as f64), "own rate");
    }
    let still = scene(10, true, true);
    check(seen(&mut e, &still, 10, 1), shade(0.0), "still");
}
