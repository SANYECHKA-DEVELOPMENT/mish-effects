// SPDX-License-Identifier: GPL-3.0-only
//! Rendering footage while the decoder process is killed under it.
//!
//! The helper is killed before every frame. Each frame must still render, identical to
//! the same frame rendered without interruptions: the program carries on.

mod common;

use mish_core::command::Command;
use mish_core::layer::{Layer, LayerKind, props};
use mish_core::project::{CompSettings, Footage, FootageMeta, MotionBlur};
use mish_core::property::path;
use mish_core::time::{FLICKS_PER_SECOND, FrameRate, Time};
use mish_core::value::Value;
use mish_core::{Doc, Id, Project};
use mish_media::client::{HelperCommand, MediaClient};
use mish_render::{FootageMedia, Media, RenderSettings};
use std::path::PathBuf;
use std::process::Command as Proc;

fn helper() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let name = format!("mish-media-helper{}", std::env::consts::EXE_SUFFIX);
    let found = exe
        .ancestors()
        .skip(1)
        .take(2)
        .map(|d| d.join(&name))
        .find(|p| p.is_file());
    if found.is_none() {
        assert!(
            std::env::var("MISH_REQUIRE_FFMPEG").as_deref() != Ok("1"),
            "the media helper is not built"
        );
        eprintln!("skipping: media helper not built");
    }
    found
}

#[test]
fn rendering_survives_a_killed_decoder() {
    let Some(helper) = helper() else { return };
    if !Proc::new("ffmpeg")
        .arg("-version")
        .output()
        .is_ok_and(|o| o.status.success())
    {
        return;
    }
    let Some(mut engine) = common::engine() else {
        return;
    };
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("render-footage");
    std::fs::create_dir_all(&dir).unwrap();
    let clip = dir.join("clip.mp4");
    let o = Proc::new("ffmpeg")
        .args([
            "-y",
            "-v",
            "error",
            "-f",
            "lavfi",
            "-i",
            "testsrc2=s=160x120:r=25:d=2",
        ])
        .args(["-c:v", "libx264", "-pix_fmt", "yuv420p", "-g", "10"])
        .arg(&clip)
        .output()
        .unwrap();
    assert!(o.status.success());

    let mut d = Doc::new(Project::new());
    d.apply(Command::AddFootage {
        id: Id(1),
        name: "clip".into(),
        parent: None,
        footage: Footage::file(clip.to_string_lossy()),
    })
    .unwrap();
    d.apply(Command::AddComp {
        id: Id(2),
        name: "Main".into(),
        parent: None,
        settings: CompSettings {
            width: 160,
            height: 120,
            pixel_aspect: [1, 1],
            frame_rate: FrameRate::FPS_25,
            duration: Time(2 * FLICKS_PER_SECOND),
            start_time: Time::ZERO,
            background: [0.0; 3],
            motion_blur: MotionBlur::default(),
        },
    })
    .unwrap();
    let mut layer = Layer::new(
        "clip",
        LayerKind::Footage { item: Id(1) },
        Time::ZERO,
        Time(2 * FLICKS_PER_SECOND),
    );
    for (n, v) in [
        (props::ANCHOR, [80.0, 60.0, 0.0]),
        (props::POSITION, [80.0, 60.0, 0.0]),
    ] {
        layer
            .props
            .get_mut(&path(&[props::TRANSFORM, n]))
            .unwrap()
            .value = Value::Vec3(v);
    }
    d.apply(Command::AddLayer {
        comp: Id(2),
        id: Id(3),
        index: 0,
        layer: Box::new(layer),
    })
    .unwrap();
    let project = d.project().clone();
    let settings = RenderSettings::default();

    let calm = FootageMedia::new(MediaClient::with_command(HelperCommand::new(&helper)));
    calm.sync(&project);
    let rough = FootageMedia::new(MediaClient::with_command(HelperCommand::new(&helper)));
    rough.sync(&project);
    for f in [0i64, 7, 3, 24, 49, 12] {
        let want = engine
            .render_rgba8(&project, Id(2), f, &settings, &calm)
            .unwrap();
        // Nothing cached anywhere: the frame must come from a new decoder process.
        engine.clear_cache();
        rough.clear_cache();
        rough.kill_helper();
        let got = engine
            .render_rgba8(&project, Id(2), f, &settings, &rough)
            .unwrap();
        assert!(want.2.iter().any(|v| *v > 0), "frame {f} is not empty");
        assert_eq!(want.2, got.2, "frame {f} after a killed decoder");
        engine.clear_cache();
    }
    assert!(
        rough.helper_restarts() >= 5,
        "restarts {}",
        rough.helper_restarts()
    );
    println!(
        "6 frames rendered, decoder killed before each; {} restarts",
        rough.helper_restarts()
    );
}

/// Footage whose file is missing is opened once the file is there, without reloading
/// the project: a drive mounted late, a file copied in.
#[test]
fn missing_footage_opens_once_it_appears() {
    let Some(helper) = helper() else { return };
    if !Proc::new("ffmpeg")
        .arg("-version")
        .output()
        .is_ok_and(|o| o.status.success())
    {
        return;
    }
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("render-footage-late");
    std::fs::create_dir_all(&dir).unwrap();
    let clip = dir.join("late.mp4");
    let _ = std::fs::remove_file(&clip);
    let mut d = Doc::new(Project::new());
    d.apply(Command::AddFootage {
        id: Id(1),
        name: "late".into(),
        parent: None,
        footage: Footage::file(clip.to_string_lossy()),
    })
    .unwrap();
    let media = FootageMedia::new(MediaClient::with_command(HelperCommand::new(&helper)));
    media.sync(d.project());
    assert!(media.info(Id(1)).is_none());
    assert!(media.error(Id(1)).is_some(), "the missing file is reported");
    let o = Proc::new("ffmpeg")
        .args([
            "-y",
            "-v",
            "error",
            "-f",
            "lavfi",
            "-i",
            "testsrc2=s=64x48:r=25:d=1",
        ])
        .args(["-c:v", "libx264", "-pix_fmt", "yuv420p"])
        .arg(&clip)
        .output()
        .unwrap();
    assert!(o.status.success());
    let info = media.info(Id(1)).expect("opens once the file exists");
    assert_eq!(info.video.expect("video").width, 64);
    assert!(media.error(Id(1)).is_none());
}

/// A proxy is kept as small as it is, however large the file it stands in for: scaled up in
/// memory, one of 20 000 pixels a side took 6 GB.
#[test]
fn a_proxy_takes_no_more_memory_than_it_has_pixels() {
    let Some(helper) = helper() else { return };
    if !Proc::new("ffmpeg")
        .arg("-version")
        .output()
        .is_ok_and(|o| o.status.success())
    {
        return;
    }
    let Some(mut engine) = common::engine() else {
        return;
    };
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("render-footage-proxy");
    std::fs::create_dir_all(&dir).unwrap();
    let small = dir.join("small.png");
    // Red on the left, blue on the right.
    let o = Proc::new("ffmpeg")
        .args(["-y", "-v", "error", "-f", "lavfi", "-i"])
        .arg("color=red:s=100x200,format=rgb24,pad=200:200:0:0:blue")
        .args(["-frames:v", "1"])
        .arg(&small)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let side = 20_000;
    let mut b = common::B::new();
    let c = b.comp(64, 48, [0.0; 3]);
    let item = b.p().peek_id();
    let mut footage = Footage::file("/nowhere/large.png");
    footage.proxy = Some(small.to_string_lossy().into());
    footage.use_proxy = true;
    footage.meta = Some(FootageMeta {
        width: side,
        height: side,
        frames: 1,
        frame_rate: FrameRate::FPS_25,
        duration: Time::ZERO,
        has_video: true,
        has_audio: false,
        still: true,
        sounds: Vec::new(),
        layers: Vec::new(),
    });
    b.ap(Command::AddFootage {
        id: item,
        name: "large".into(),
        parent: None,
        footage,
    });
    let l = b.layer(c, LayerKind::Footage { item }, [0.0, 0.0]);
    // The middle of the file, at its own size, is in the middle of the frame.
    let half = f64::from(side) / 2.0;
    b.set(
        l,
        props::POSITION,
        Value::Vec3([32.0 - half, 24.0 - half, 0.0]),
    );
    let media = FootageMedia::new(MediaClient::with_command(HelperCommand::new(&helper)));
    media.sync(b.p());
    let kept = media.frame(item, 0.0).expect("a picture").bytes();
    assert!(kept <= 200 * 200 * 4, "{kept} bytes");
    let (w, _, px) = engine
        .render_rgba8(b.p(), c, 0, &RenderSettings::default(), &media)
        .unwrap();
    // A pixel of the proxy is a hundred of the file: from the left end of the frame to the
    // right one there is a third of the way from red to blue.
    let at = |x: u32| px[((24 * w + x) * 4) as usize..][..3].to_vec();
    let want = |x: u32| {
        let blue = 0.5 + (f64::from(x) + 0.5 - 32.0) / 100.0;
        [1.0 - blue, 0.0, blue].map(|v| (v * 255.0).round())
    };
    for x in [0, 20, 32, 63] {
        for (got, want) in at(x).iter().zip(want(x)) {
            assert!(
                (f64::from(*got) - want).abs() <= 2.0,
                "{x}: {:?} not {:?}",
                at(x),
                want
            );
        }
    }
}

/// The sound of a file for the effects that show it: at its place, silent around it, and again
/// when the footage loops.
#[test]
fn a_file_is_heard_where_it_sounds() {
    let Some(helper) = helper() else { return };
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("render-footage-sound");
    std::fs::create_dir_all(&dir).unwrap();
    let clip = dir.join("tone.wav");
    // Two seconds, quiet in the first one and louder in the second.
    let Ok(o) = Proc::new("ffmpeg")
        .args(["-y", "-v", "error", "-f", "lavfi", "-i"])
        .arg("aevalsrc=if(lt(t\\,1)\\,0.1\\,0.5):s=48000:d=2")
        .args(["-c:a", "pcm_f32le"])
        .arg(&clip)
        .output()
    else {
        return;
    };
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let mut footage = Footage::file(clip.to_string_lossy());
    footage.loops = 2;
    footage.meta = Some(mish_core::project::FootageMeta {
        width: 0,
        height: 0,
        frames: 0,
        frame_rate: FrameRate::FPS_25,
        duration: Time(2 * FLICKS_PER_SECOND),
        has_video: false,
        has_audio: true,
        still: false,
        sounds: Vec::new(),
        layers: Vec::new(),
    });
    let mut d = Doc::new(Project::new());
    d.apply(Command::AddFootage {
        id: Id(1),
        name: "tone".into(),
        parent: None,
        footage,
    })
    .unwrap();
    let media = FootageMedia::new(MediaClient::with_command(HelperCommand::new(&helper)));
    media.sync(d.project());
    let heard = |start: i64| {
        let mut out = [9.0; 4];
        assert!(media.sound(Id(1), start, &mut out));
        out.map(|v| (v * 100.0).round() / 100.0)
    };
    assert_eq!(heard(-10), [0.0; 4]);
    assert_eq!(heard(47_999), [0.1, 0.1, 0.5, 0.5]);
    assert_eq!(heard(95_999), [0.5, 0.5, 0.1, 0.1]);
    assert_eq!(heard(144_100), [0.5; 4]);
    assert_eq!(heard(192_000), [0.0; 4]);
}

/// Other sound tracks are heard as soon as they are chosen, and not what was kept of the ones
/// before.
#[test]
fn chosen_sound_tracks_are_heard() {
    let Some(helper) = helper() else { return };
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("render-footage-sound");
    std::fs::create_dir_all(&dir).unwrap();
    let clip = dir.join("tracks.mka");
    let Ok(o) = Proc::new("ffmpeg")
        .args(["-y", "-v", "error"])
        .args(["-f", "lavfi", "-i", "aevalsrc=0.1:s=48000:d=2"])
        .args(["-f", "lavfi", "-i", "aevalsrc=0.5:s=48000:d=2"])
        .args(["-map", "0", "-map", "1", "-c:a", "pcm_f32le"])
        .arg(&clip)
        .output()
    else {
        return;
    };
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let mut client = MediaClient::with_command(HelperCommand::new(&helper));
    let (h, info) = client.open(&clip, Default::default()).unwrap();
    client.close(h);
    let file = clip.to_string_lossy();
    let mut footage = mish_media::source::footage_for(&file, None, &info, false);
    let media = FootageMedia::new(client);
    let mut d = Doc::new(Project::new());
    d.apply(Command::AddFootage {
        id: Id(1),
        name: "tracks".into(),
        parent: None,
        footage: footage.clone(),
    })
    .unwrap();
    let mut heard = |change: &dyn Fn(&mut Footage)| {
        change(&mut footage);
        let footage = footage.clone();
        d.apply(Command::SetFootage { id: Id(1), footage }).unwrap();
        media.sync(d.project());
        let mut out = [9.0; 2];
        assert!(media.sound(Id(1), 4800, &mut out));
        (out[0] * 100.0).round() / 100.0
    };
    assert_eq!(heard(&|_| {}), 0.1);
    assert_eq!(heard(&|f| f.hear(1, true)), 0.6);
    assert_eq!(heard(&|f| f.hear(0, false)), 0.5);
    assert_eq!(heard(&|f| f.hear(1, false)), 0.0);
    assert_eq!(heard(&|f| f.hear(0, true)), 0.1);
}

/// Film is put together from the fields of two frames before it is drawn.
#[test]
fn film_in_video_is_drawn_whole() {
    let Some(helper) = helper() else { return };
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("render-footage-film");
    std::fs::create_dir_all(&dir).unwrap();
    let Some(mut engine) = common::engine() else {
        return;
    };
    // Each picture of the film is another grey: 20, 30, 40 and so on.
    let film = "color=black:s=64x48:r=24000/1001:d=1,format=gray,geq=lum='20+N*10'";
    let tape = dir.join("tape.mkv");
    let Ok(o) = Proc::new("ffmpeg")
        .args(["-y", "-v", "error", "-f", "lavfi", "-i"])
        .arg(format!("{film},telecine=first_field=top,format=gbrp"))
        .args(["-c:v", "ffv1"])
        .arg(&tape)
        .output()
    else {
        return;
    };
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let show = |engine: &mut mish_render::Engine, footage: Footage, frame: i64| {
        let mut b = common::B::new();
        let c = b.comp(64, 48, [0.0; 3]);
        let item = b.p().peek_id();
        b.ap(Command::AddFootage {
            id: item,
            name: "tape".into(),
            parent: None,
            footage,
        });
        b.layer(c, LayerKind::Footage { item }, [0.0, 0.0]);
        let media = FootageMedia::new(MediaClient::with_command(HelperCommand::new(&helper)));
        media.sync(b.p());
        let rate = b.p().comp(c).unwrap().settings.frame_rate.as_f64();
        let pick = media.frame(item, (frame as f64 + 0.5) / rate);
        assert!(pick.is_some(), "{:?}", media.error(item));
        let set = RenderSettings::default();
        engine
            .render_rgba8(b.p(), c, frame, &set, &media)
            .unwrap()
            .2
    };
    let mut footage = Footage::file(tape.to_string_lossy());
    footage.fields = mish_core::project::FieldMode::UpperFirst;
    footage.pulldown = Some(0);
    // At the rate of the composition each frame has one picture of the film.
    for n in 0..10i64 {
        let mut one = footage.clone();
        one.frame_rate = Some(FrameRate::FPS_30);
        let px = show(&mut engine, one, n);
        let want = (20 + n * 10) as u8;
        let off = px
            .as_chunks::<4>()
            .0
            .iter()
            .position(|p| p[0].abs_diff(want) > 1);
        assert_eq!(off, None, "picture {n} is {want} all over");
    }
    footage.pulldown = None;
    let px = show(&mut engine, footage, 0);
    assert!(px[0].abs_diff(20) <= 1);
}
