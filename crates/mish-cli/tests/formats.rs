// SPDX-License-Identifier: GPL-3.0-only
//! Every format from a project to a file: solid colours in, and the reference ffmpeg says what
//! came out. The layers of an OpenEXR file, written by the `mish-cli` binary, are read one by one.

use mish_core::command::{Command, LayerRef};
use mish_core::layer::{Layer, LayerKind, Switch, props};
use mish_core::project::{BitDepth, CompSettings, ItemKind, MotionBlur};
use mish_core::property::path;
use mish_core::time::{FLICKS_PER_SECOND, FrameRate, Time};
use mish_core::value::Value;
use mish_core::{Doc, Id, Project};
use mish_export::Export;
use mish_media::client::MediaClient;
use mish_render::{FootageMedia, NoMedia, RenderSettings};
use std::path::{Path, PathBuf};
use std::process::Command as Proc;

const W: usize = 384;
const H: usize = 192;
const GROUND: [f64; 3] = [0.2, 0.4, 0.6];
/// Name, colour, opacity in percent, and where its middle is. 96 by 96 pixels each.
const BOXES: [(&str, [f64; 3], f64, [f64; 2]); 3] = [
    ("Red box", [0.85, 0.2, 0.15], 100.0, [64.0, 96.0]),
    ("Половина", [0.9, 0.75, 0.2], 50.0, [192.0, 96.0]),
    ("Red box", [0.2, 0.6, 0.3], 100.0, [320.0, 96.0]),
];
const COMP: Id = Id(1);

fn have_tools() -> bool {
    let runs = |p: &str| {
        let o = Proc::new(p).arg("-version").output();
        o.is_ok_and(|o| o.status.success())
    };
    let ff = runs("ffmpeg");
    let helper = Path::new(env!("CARGO_BIN_EXE_mish-cli"))
        .with_file_name(format!("mish-media-helper{}", std::env::consts::EXE_SUFFIX))
        .is_file();
    if std::env::var("MISH_REQUIRE_FFMPEG").as_deref() == Ok("1") {
        assert!(ff && helper, "ffmpeg {ff}, helper {helper}");
    }
    ff && helper
}

fn cli(args: &[&str]) -> Result<String, String> {
    let o = Proc::new(env!("CARGO_BIN_EXE_mish-cli"))
        .args(args)
        .output()
        .expect("run mish-cli");
    let said = String::from_utf8_lossy(&o.stderr).into_owned();
    if o.status.success() {
        Ok(said)
    } else {
        Err(said)
    }
}

fn run(p: &str, args: &[&str]) -> Vec<u8> {
    let o = Proc::new(p).args(args).output().expect(p);
    let said = String::from_utf8_lossy(&o.stderr).into_owned();
    assert!(o.status.success(), "{p} {args:?}: {said}");
    o.stdout
}

fn layer(name: &str, kind: LayerKind) -> Layer {
    Layer::new(name, kind, Time::ZERO, Time(FLICKS_PER_SECOND))
}

/// Three boxes over blue, one that is switched off, a null, and ten frames of it.
fn project() -> Project {
    let mut empty = Project::new();
    empty.settings.bit_depth = BitDepth::Sixteen;
    let mut doc = Doc::new(empty);
    doc.apply(Command::AddComp {
        id: COMP,
        name: "Main".into(),
        parent: None,
        settings: CompSettings {
            width: W as u32,
            height: H as u32,
            pixel_aspect: [1, 1],
            frame_rate: FrameRate::FPS_25,
            duration: Time(FLICKS_PER_SECOND * 2 / 5),
            start_time: Time::ZERO,
            background: GROUND,
            motion_blur: MotionBlur::default(),
        },
    })
    .expect("comp");
    let mut add = |id: u64, l: Layer| {
        doc.apply(Command::AddLayer {
            comp: COMP,
            id: Id(id),
            index: 0,
            layer: Box::new(l),
        })
        .expect("layer");
        LayerRef {
            comp: COMP,
            layer: Id(id),
        }
    };
    let solid = |[r, g, b]: [f64; 3]| LayerKind::Solid {
        color: [r, g, b, 1.0],
        width: 96,
        height: 96,
    };
    let mut set = Vec::new();
    for (i, (name, color, opacity, [x, y])) in BOXES.into_iter().enumerate() {
        let at = add(10 + i as u64, layer(name, solid(color)));
        set.extend([
            (at, props::ANCHOR, Value::Vec3([48.0, 48.0, 0.0])),
            (at, props::POSITION, Value::Vec3([x, y, 0.0])),
            (at, props::OPACITY, Value::Scalar(opacity)),
        ]);
    }
    let off = add(20, layer("Off", solid([1.0; 3])));
    add(21, layer("Null", LayerKind::Null));
    for (at, prop, value) in set {
        let path = path(&[props::TRANSFORM, prop]);
        doc.apply(Command::SetValue { at, path, value })
            .expect("value");
    }
    doc.apply(Command::SetSwitch {
        at: off,
        switch: Switch::Visible,
        on: false,
    })
    .expect("switch");
    doc.project().clone()
}

/// Colour and alpha in the middle of each box, then between two of them, in steps of 8 bits.
fn wanted(transparent: bool) -> [[f64; 4]; 4] {
    let over = |c: [f64; 3], o: f64| -> [f64; 4] {
        let seen = |k: usize| match transparent {
            true => c[k],
            false => c[k] * o + GROUND[k] * (1.0 - o),
        };
        let a = if transparent { o } else { 1.0 };
        [seen(0), seen(1), seen(2), a].map(|v| v * 255.0)
    };
    let all = BOXES.map(|(_, c, o, _)| over(c, o / 100.0));
    [all[0], all[1], all[2], over([0.0; 3], 0.0)]
}

fn places() -> [[usize; 2]; 4] {
    [[64, 96], [192, 96], [320, 96], [128, 96]]
}

fn at(px: &[f32], [x, y]: [usize; 2]) -> [f64; 4] {
    let mut sum = [0.0; 4];
    for y in y - 4..y + 4 {
        for x in x - 4..x + 4 {
            (0..4).for_each(|k| sum[k] += f64::from(px[(y * W + x) * 4 + k]));
        }
    }
    sum.map(|v| v / 64.0)
}

fn check(px: &[f32], want: [[f64; 4]; 4], most: f64, who: &str) {
    for (place, want) in places().into_iter().zip(want) {
        let got = at(px, place);
        let colour = if want[3] > 0.0 { 0..4 } else { 3..4 };
        for k in colour {
            let off = (got[k] - want[k]).abs();
            assert!(off <= most, "{who} at {place:?}: {got:?}, not {want:?}");
        }
    }
}

/// A frame as the reference sees it.
fn shown(file: &str, n: u32, before: &[&str]) -> Vec<f32> {
    let pick = format!("select=eq(n\\,{n})");
    let mut args = vec!["-v", "error", "-nostdin"];
    args.extend(before);
    args.extend(["-i", file, "-vf", &pick, "-frames:v", "1"]);
    args.extend(["-sws_flags", "accurate_rnd+full_chroma_int"]);
    args.extend(["-f", "rawvideo", "-pix_fmt", "rgba", "-"]);
    let raw = run("ffmpeg", &args);
    raw.iter().map(|v| f32::from(*v)).collect()
}

#[test]
fn every_format_has_the_colours_of_the_composition() {
    if !have_tools() {
        return;
    }
    let engine = mish_render::Engine::new(
        mish_gpu::AdapterChoice::Auto,
        std::sync::Arc::new(mish_color::Ocio::new()),
    );
    let mut engine = match engine {
        Ok(e) => e,
        Err(e) => {
            let needed = std::env::var("MISH_REQUIRE_GPU").as_deref() == Ok("1");
            assert!(!needed, "{e}");
            eprintln!("skipping: {e}");
            return;
        }
    };
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("cli-formats");
    std::fs::create_dir_all(&dir).expect("dir");
    let p = project();
    // Name, extension, whether the background is to be left out, and whether it is.
    let all = [
        ("h264", "mp4", Some(true), false),
        ("hevc10", "mp4", None, false),
        ("av1", "mp4", None, false),
        ("av1", "webm", None, false),
        ("vp9", "webm", None, true),
        ("vp9", "webm", Some(false), false),
        ("prores422proxy", "mov", None, false),
        ("prores422lt", "mov", None, false),
        ("prores4444", "mov", None, true),
        ("prores4444xq", "mov", None, true),
        ("dnxhrlb", "mov", None, false),
        ("dnxhrsq", "mov", None, false),
        ("dnxhrhq", "mov", None, false),
        ("dnxhrhqx", "mov", None, false),
        ("dnxhr444", "mov", None, false),
        ("gif", "gif", None, false),
        ("apng", "apng", Some(true), true),
        ("webp", "webp", Some(true), true),
    ];
    for (n, (codec, ext, transparent, bare)) in all.into_iter().enumerate() {
        let out = dir.join(format!("{n}-{codec}.{ext}"));
        let _ = std::fs::remove_file(&out);
        let x = Export {
            kind: mish_export::kind(codec).expect(codec),
            from: 0,
            to: 10,
            // One of each: the graphics card's, and that of everyone.
            hardware: ext != "webm",
            audio: None,
            transparent,
            allow_missing: false,
        };
        match mish_export::export(&mut engine, &p, COMP, &out, &x, &mut |_, _| true) {
            Ok(said) => println!("{codec}: {said}"),
            // Some builds of FFmpeg come without these.
            Err(e)
                if ["vp9", "webp"].contains(&codec) && e.to_string().contains("no encoder for") =>
            {
                continue;
            }
            Err(e) => panic!("{codec}: {e}"),
        }
        let out = out.to_string_lossy().into_owned();
        let count = run(
            "ffprobe",
            &[
                &["-v", "error", "-count_frames", "-select_streams", "v:0"][..],
                &["-show_entries", "stream=nb_read_frames"],
                &["-of", "default=nw=1:nk=1", &out],
            ]
            .concat(),
        );
        // WebP has pictures that stay the same only once, and shows them longer.
        let (frames, seen) = match codec {
            "webp" => ("1", 0),
            _ => ("10", 6),
        };
        assert_eq!(String::from_utf8_lossy(&count).trim(), frames, "{codec}");
        let before: &[&str] = match codec {
            "vp9" => &["-c:v", "libvpx-vp9"],
            _ => &[],
        };
        let px = shown(&out, seen, before);
        check(&px, wanted(bare), 3.0, &format!("{codec} {transparent:?}"));
    }
}

#[test]
fn an_exr_has_every_layer_by_itself() {
    use exr::prelude::{ReadChannels, ReadLayers};
    if !have_tools() {
        return;
    }
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("cli-layers");
    std::fs::create_dir_all(&dir).expect("dir");
    let p = dir.join("p.mish");
    mish_project::save(&project(), &p).expect("save");
    let p = p.to_string_lossy().into_owned();
    let out = dir.join("f_##.exr").to_string_lossy().into_owned();
    let args = ["export", "--project", &p, "--comp", "Main", "--out", &out];
    let more = ["--codec", "exrlayers", "--from", "3", "--to", "5"];
    if let Err(e) = cli(&[&args[..], &more].concat()) {
        let needed = std::env::var("MISH_REQUIRE_GPU").as_deref() == Ok("1");
        assert!(
            !needed && (e.contains("adapter") || e.contains("GPU")),
            "{e}"
        );
        return;
    }
    assert!(!dir.join("f_05.exr").exists());
    for n in [3, 4] {
        let file = dir.join(format!("f_{n:02}.exr"));
        let image = exr::prelude::read()
            .no_deep_data()
            .largest_resolution_level()
            .all_channels()
            .first_valid_layer()
            .all_attributes()
            .from_file(&file)
            .expect("an EXR");
        let list = &image.layer_data.channel_data.list;
        let names: Vec<String> = list
            .iter()
            .map(|c| String::from_utf8_lossy(c.name.as_slice()).into_owned())
            .collect();
        assert_eq!(list.len(), 16, "{names:?}");
        let picture = |layer: &str| -> Vec<f32> {
            let mut px = vec![0.0; W * H * 4];
            for (k, c) in ["R", "G", "B", "A"].into_iter().enumerate() {
                let full = match layer {
                    "" => c.to_owned(),
                    l => format!("{l}.{c}"),
                };
                let i = names.iter().position(|n| *n == full);
                let i = i.unwrap_or_else(|| panic!("{full} in {names:?}"));
                for (to, v) in px
                    .chunks_exact_mut(4)
                    .zip(list[i].sample_data.values_as_f32())
                {
                    to[k] = v * 255.0;
                }
            }
            px
        };
        check(&picture(""), wanted(false), 0.1, "the whole");
        // Colours are multiplied by alpha in such files.
        let multiplied = |[r, g, b, a]: [f64; 4]| {
            let by = a / 255.0;
            [r * by, g * by, b * by, a]
        };
        // The upper of two with one name keeps it.
        for (i, name) in [(0, "Red_box_2"), (1, "Половина"), (2, "Red_box")] {
            let px = picture(name);
            for (k, place) in places().into_iter().enumerate() {
                let want = match k == i {
                    true => multiplied(wanted(true)[i]),
                    false => [0.0; 4],
                };
                let got = at(&px, place);
                let near = (0..4).all(|k| (got[k] - want[k]).abs() < 0.1);
                assert!(near, "{name} at {place:?}: {got:?}, not {want:?}");
            }
        }
        // Programs that know nothing of layers see the finished picture.
        let raw = shown(&file.to_string_lossy(), 0, &[]);
        check(&raw, wanted(false), 1.5, "ffmpeg");
    }
}

/// What is written is what is read: half transparent colours and every way
///  of handling colours, with nothing set by hand.
#[test]
fn an_exr_that_comes_back_looks_the_same() {
    if !have_tools() {
        return;
    }
    let color = std::sync::Arc::new(mish_color::Ocio::new());
    let Ok(mut engine) = mish_render::Engine::new(mish_gpu::AdapterChoice::Auto, color) else {
        let needed = std::env::var("MISH_REQUIRE_GPU").as_deref() == Ok("1");
        assert!(!needed, "no GPU");
        return;
    };
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("cli-exr-back");
    std::fs::create_dir_all(&dir).expect("dir");
    let set = RenderSettings::default();
    let ways = [(false, None), (true, None), (false, Some("ACEScg"))];
    for (linear, space) in ways {
        let who = format!("{linear} {space:?}");
        let mut before = project();
        before.settings.bit_depth = BitDepth::ThirtyTwo;
        before.settings.linear_blending = linear;
        before.settings.working_space = space.map(str::to_owned);
        let (w, h, want) = engine
            .render_rgba8(&before, COMP, 0, &set, &NoMedia)
            .expect("drawn");
        let x = Export {
            kind: mish_export::kind("exr").expect("exr"),
            from: 0,
            to: 1,
            hardware: false,
            audio: None,
            transparent: Some(true),
            allow_missing: false,
        };
        let out = dir.join("back_##.exr");
        mish_export::export(&mut engine, &before, COMP, &out, &x, &mut |_, _| true)
            .expect("written");

        // The same composition with nothing in it but the file.
        let mut empty = before.clone();
        if let Some(ItemKind::Comp(c)) = empty.items.get_mut(&COMP).map(|i| &mut i.kind) {
            c.layers.clear();
            c.order.clear();
        }
        let p = dir.join("p.mish");
        mish_project::save(&empty, &p).expect("save");
        let p = p.to_string_lossy().into_owned();
        let file = dir.join("back_00.exr").to_string_lossy().into_owned();
        cli(&["import", "--project", &p, "--file", &file, "--comp", "Main"]).expect("imported");
        let after = mish_project::load(Path::new(&p)).expect("load");
        let media = FootageMedia::new(MediaClient::new().expect("the helper"));
        media.sync(&after);
        let (w2, h2, got) = engine
            .render_rgba8(&after, COMP, 0, &set, &media)
            .expect("drawn");
        assert_eq!((w2, h2), (w, h));
        let far = got.iter().zip(&want).map(|(g, w)| g.abs_diff(*w)).max();
        assert!(far <= Some(1), "{who}: {far:?} apart");
        assert!(want.chunks_exact(4).any(|p| p[..3] != want[..3]), "{who}");
    }
}
