// SPDX-License-Identifier: GPL-3.0-only
//! How long a frame takes from the file to the memory of the main process.
//!
//! `cargo test --release -p mish-media-helper --test speed -- --ignored --nocapture`

mod common;

use common::*;
use mish_media::client::OpenOptions;
use std::time::{Duration, Instant};

#[test]
#[ignore = "a measurement"]
fn how_long_a_4k_frame_takes() {
    if !have_ffmpeg() {
        return;
    }
    for (name, coder, pix) in [
        ("h264", "libx264", "yuv420p"),
        ("hevc10", "libx265", "yuv420p10le"),
    ] {
        let clip = dir("media-speed").join(format!("{name}.mp4"));
        if !clip.exists() {
            let mut a = s(&["-f", "lavfi", "-i", "testsrc2=s=3840x2160:r=30:d=5"]);
            a.extend(s(&["-c:v", coder, "-preset", "veryfast", "-crf", "20"]));
            a.extend(s(&["-pix_fmt", pix]));
            a.push(clip.to_string_lossy().into_owned());
            ffmpeg(&a);
        }
        for hardware in [true, false] {
            let mut c = client();
            let how = OpenOptions {
                sequence: None,
                hardware,
            };
            let (h, info) = c.open(&clip, how).expect("opens");
            let v = info.video.expect("video");
            let mut all = Vec::new();
            for n in 0..v.frames {
                let start = Instant::now();
                c.video(h, n, |_, _| ()).expect("a frame");
                all.push(start.elapsed());
            }
            let whole: Duration = all.iter().sum();
            // The first ones wait for the decoder to begin.
            let mut all = all.split_off(10);
            all.sort_unstable();
            println!(
                "{name} by {}: median {:.1} ms, slowest {:.1}, {:.0} frames a second",
                v.hardware.as_deref().unwrap_or("the processor"),
                all[all.len() / 2].as_secs_f64() * 1e3,
                all[all.len() - 1].as_secs_f64() * 1e3,
                v.frames as f64 / whole.as_secs_f64()
            );
        }
    }
}

#[test]
#[ignore = "a measurement"]
fn how_long_a_large_still_takes() {
    if !have_ffmpeg() {
        return;
    }
    let file = dir("media-speed").join("large.png");
    if !file.exists() {
        let noise = "testsrc2=s=20000x10000:r=1:d=1,noise=alls=8:all_seed=1";
        let mut a = s(&["-f", "lavfi", "-i", noise]);
        a.extend(s(&["-frames:v", "1", "-pix_fmt", "rgb24"]));
        a.push(file.to_string_lossy().into_owned());
        ffmpeg(&a);
    }
    for _ in 0..3 {
        let mut c = client();
        let how = OpenOptions {
            sequence: None,
            hardware: false,
        };
        let start = Instant::now();
        let (h, _) = c.open(&file, how).expect("opens");
        let opened = start.elapsed();
        c.video(h, 0, |_, _| ()).expect("the picture");
        println!(
            "20 000 x 10 000 of PNG: open in {:.2} s, shown after {:.2}",
            opened.as_secs_f64(),
            start.elapsed().as_secs_f64()
        );
    }
}
