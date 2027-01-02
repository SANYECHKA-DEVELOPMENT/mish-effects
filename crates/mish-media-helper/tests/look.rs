// SPDX-License-Identifier: GPL-3.0-only
//! Files that are read right without a setting by hand: multiplied transparency, film in
//! interlaced video, and every layer of an OpenEXR file.

mod common;

use common::*;
use exr::prelude::{
    AnyChannel, AnyChannels, Encoding, FlatSamples, Image, ImageAttributes, IntegerBounds, Layer,
    LayerAttributes, Text, Vec2, WritableImage, f16,
};
use mish_core::project::{AlphaMode, FieldMode, Footage};
use mish_media::client::{Handle, MediaClient, OpenOptions};
use mish_media::proto::MediaInfo;
use mish_media::{look, source, to_rgba};
use std::path::Path;

const SOFTWARE: OpenOptions = OpenOptions {
    sequence: None,
    hardware: false,
};

/// A file as an import reads it.
fn import(c: &mut MediaClient, file: &Path) -> (Handle, MediaInfo, Footage) {
    let (h, info) = c.open(file, SOFTWARE).expect("opens");
    let mut f = source::footage_for(&file.to_string_lossy(), None, &info, false);
    look::interpret(c, h, &info, &mut f);
    (h, info, f)
}

fn make(filter: &str, more: &[&str], file: &Path) {
    let mut a = s(&["-f", "lavfi", "-i", filter]);
    a.extend(s(more));
    a.push(file.to_string_lossy().into_owned());
    ffmpeg(&a);
}

#[test]
fn transparency_is_read_as_it_was_written() {
    if !have_ffmpeg() {
        return;
    }
    let dir = dir("media-look");
    let mut c = client();
    // A round thing with a soft edge, whose colour changes from left to right.
    let a = "clip((70-hypot(X-96\\,Y-80))*6\\,0\\,255)";
    let red = "(90+X*0.8)";
    let of = |k: &str| {
        let one = |v: &str| format!("'{v}{k}'");
        let (r, g, b) = (one(red), one("120"), one("40"));
        format!("color=black:s=192x160:r=25:d=0.2,format=rgba,geq=r={r}:g={g}:b={b}:a='{a}'")
    };
    let straight = of("");
    let multiplied = of(&format!("*{a}/255"));
    let one: &[&str] = &["-frames:v", "1"];
    let prores: &[&str] = &[
        "-c:v",
        "prores_ks",
        "-profile:v",
        "4444",
        "-pix_fmt",
        "yuva444p10le",
    ];
    for (name, more) in [
        ("a.png", one),
        ("a.tif", one),
        ("rle.mov", &["-c:v", "qtrle"]),
        ("prores.mov", prores),
    ] {
        for (kind, filter, want) in [
            ("straight", &straight, AlphaMode::Straight),
            ("multiplied", &multiplied, AlphaMode::Premultiplied),
        ] {
            let file = dir.join(format!("{kind}-{name}"));
            make(filter, more, &file);
            let (h, _, f) = import(&mut c, &file);
            assert_eq!(f.alpha, want, "{kind} {name}");
            c.close(h);
        }
    }
    assert_eq!(c.restarts(), 0);
}

/// The brightness of a picture as the footage shows it.
fn light(c: &mut MediaClient, h: Handle, info: &MediaInfo, f: &Footage, seconds: f64) -> Vec<u8> {
    let pick = source::pick(info.video.as_ref().expect("pictures"), f, seconds);
    assert_eq!(pick.field, None);
    let take = |desc: &mish_media::FrameDesc, bytes: &[u8]| (desc.clone(), bytes.to_vec());
    let (desc, mut bytes) = c.video(h, pick.frame, take).expect("a frame");
    if let Some((n, field)) = pick.woven {
        let other = c.video(h, n, take).expect("the other frame");
        assert!(source::weave(
            &desc,
            &mut bytes,
            (&other.0, &other.1),
            field
        ));
    }
    assert_eq!(desc.bits, 8);
    let p = desc.planes[0];
    let row = |y: u32| &bytes[(p.offset + u64::from(y) * p.stride) as usize..][..p.width as usize];
    (0..p.height).flat_map(row).copied().collect()
}

fn apart(a: &[u8], b: &[u8]) -> f64 {
    assert_eq!(a.len(), b.len());
    let all = a.iter().zip(b).map(|(a, b)| f64::from(a.abs_diff(*b)));
    all.sum::<f64>() / a.len() as f64
}

#[test]
fn film_comes_back_out_of_video() {
    if !have_ffmpeg() {
        return;
    }
    let dir = dir("media-look");
    let mut c = client();
    let film = "testsrc2=s=720x480:r=24000/1001:d=4,format=yuv420p";
    let whole = reference(film);
    let mpeg: &[&str] = &["-c:v", "mpeg2video", "-q:v", "2", "-flags", "+ilme+ildct"];
    let x264: &[&str] = &["-c:v", "libx264", "-crf", "12", "-flags", "+ilme+ildct"];
    for (n, (first, pattern, skip, more, ext)) in [
        ("top", "23", 0, mpeg, "mpg"),
        ("bottom", "23", 1, mpeg, "mpg"),
        ("top", "23", 2, x264, "mp4"),
        ("bottom", "23", 3, x264, "mp4"),
        ("top", "23", 4, x264, "mkv"),
        // As cameras for 24 frames write tapes.
        ("top", "2332", 1, mpeg, "mpg"),
        ("bottom", "2332", 4, x264, "mp4"),
    ]
    .into_iter()
    .enumerate()
    {
        let what = format!("{first} {pattern} from {skip}, {ext}");
        let file = dir.join(format!("film-{n}.{ext}"));
        let tape = format!(
            "{film},telecine=first_field={first}:pattern={pattern},select=gte(n\\,{skip}),\
             setpts=N*1001/30000/TB"
        );
        make(&tape, more, &file);
        let (h, info, f) = import(&mut c, &file);
        let fields = if first == "top" {
            FieldMode::UpperFirst
        } else {
            FieldMode::LowerFirst
        };
        assert_eq!(
            (f.fields, f.pulldown),
            (fields, Some((5 - skip) % 5)),
            "{what}"
        );
        let rate = f.rate().expect("a rate");
        assert_eq!([rate.num(), rate.den()], [24000, 1001], "{what}");
        // Every picture is one of the film, whole, and the next is the next.
        let frames = f
            .film()
            .expect("film")
            .count(info.video.as_ref().expect("v").frames);
        assert!(frames >= 90, "{what}: {frames}");
        let at = |n: u64| (n as f64 + 0.5) / rate.as_f64();
        let shown = light(&mut c, h, &info, &f, at(0));
        let begin = (0..5).find(|k| apart(&shown, &whole[*k]) < 2.0);
        let begin = begin.unwrap_or_else(|| panic!("{what}: no such picture"));
        for n in (0..12).chain(frames - 6..frames) {
            let shown = light(&mut c, h, &info, &f, at(n));
            let d = apart(&shown, &whole[begin + n as usize]);
            assert!(d < 2.0, "{what}: picture {n} is {d} away");
        }
        c.close(h);
    }
    assert_eq!(c.restarts(), 0);
}

/// The brightness of every picture a filter makes.
fn reference(filter: &str) -> Vec<Vec<u8>> {
    let all = ffmpeg_out(&s(&[
        "-f", "lavfi", "-i", filter, "-pix_fmt", "yuv420p", "-f", "rawvideo", "-",
    ]));
    let (light, one) = (720 * 480, 720 * 480 * 3 / 2);
    all.chunks_exact(one).map(|f| f[..light].to_vec()).collect()
}

#[test]
fn video_stays_video() {
    if !have_ffmpeg() {
        return;
    }
    let dir = dir("media-look");
    let mut c = client();
    let fast = "testsrc2=s=720x480:r=60000/1001:d=3,format=yuv420p";
    let film = "testsrc2=s=720x480:r=24000/1001:d=3,format=yuv420p";
    for (name, filter) in [
        ("whole", "testsrc2=s=720x480:r=30000/1001:d=3".to_owned()),
        ("fields", format!("{fast},tinterlace=interleave_top")),
        // Frames that are there twice are whole.
        ("twice", format!("{film},fps=30000/1001")),
        ("still", "color=gray:s=720x480:r=30000/1001:d=3".to_owned()),
        // Cut in the middle: no one rule gives the film back.
        (
            "cut",
            format!(
                "{film},telecine=first_field=top,select=not(between(n\\,40\\,41)),setpts=N*1001/30000/TB"
            ),
        ),
    ] {
        let file = dir.join(format!("video-{name}.mp4"));
        make(&filter, &["-c:v", "libx264", "-crf", "16"], &file);
        let (h, _, f) = import(&mut c, &file);
        assert_eq!((f.fields, f.pulldown), (FieldMode::Off, None), "{name}");
        c.close(h);
    }
}

const WIDE: usize = 40;
const HIGH: usize = 24;

fn channel(name: &str, of: impl Fn(usize) -> f32, kind: u8) -> AnyChannel<FlatSamples> {
    let row: Vec<f32> = (0..WIDE).map(of).collect();
    let all = row.repeat(HIGH);
    let samples = match kind {
        0 => FlatSamples::F32(all),
        1 => FlatSamples::F16(all.into_iter().map(f16::from_f32).collect()),
        _ => FlatSamples::U32(all.into_iter().map(|v| v as u32).collect()),
    };
    AnyChannel::new(name, samples)
}

type Part = (Option<&'static str>, Vec<AnyChannel<FlatSamples>>);

/// A file whose first part begins at 3, 2 of a picture two pixels larger on each side.
fn exr(file: &Path, parts: Vec<Part>) {
    exr_at(file, parts, 1);
}

/// With the window of the picture from there.
fn exr_at(file: &Path, parts: Vec<Part>, from: i32) {
    let layers: Vec<_> = parts
        .into_iter()
        .map(|(name, channels)| {
            let own = LayerAttributes {
                layer_name: name.map(Text::from),
                layer_position: Vec2(from + 2, from + 1),
                ..LayerAttributes::default()
            };
            let all = AnyChannels::sort(channels.into());
            Layer::new((WIDE, HIGH), own, Encoding::SMALL_LOSSLESS, all)
        })
        .collect();
    let window = IntegerBounds::new((from, from), (WIDE + 4, HIGH + 2));
    let image = Image::from_layers(ImageAttributes::new(window), layers);
    image.write().to_file(file).expect("a file");
}

/// The first line of the file in the picture, and what is left and above of it.
fn row(c: &mut MediaClient, h: Handle, frame: u64) -> Vec<[f32; 4]> {
    c.video(h, frame, |desc, bytes| {
        let (w, high) = (desc.width as usize, desc.height as usize);
        assert_eq!([w, high], [WIDE + 4, HIGH + 2]);
        let mut out = vec![0.0; w * high * 4];
        to_rgba(desc, bytes, &mut out).expect("a picture");
        let px = out.as_chunks::<4>().0;
        let none = if desc.alpha {
            [0.0; 4]
        } else {
            [0.0, 0.0, 0.0, 1.0]
        };
        assert_eq!(px[w + 1], none, "left of it");
        assert_eq!(px[2], none, "above it");
        px[w + 2..][..WIDE].to_vec()
    })
    .expect("a picture")
}

fn layers_of(file: &Path) -> (MediaClient, Vec<String>) {
    let mut c = client();
    let (h, info) = c.open(file, SOFTWARE).expect("opens");
    c.close(h);
    (c, info.video.expect("pictures").layers)
}

#[test]
fn each_layer_of_one_part_can_be_the_picture() {
    let file = dir("media-look").join("layers.exr");
    let ramp = |x: usize| x as f32 / 8.0;
    exr(
        &file,
        vec![(
            None,
            vec![
                channel("R", ramp, 1),
                channel("G", |_| 0.5, 1),
                channel("B", |_| 0.25, 1),
                channel("A", |_| 1.0, 1),
                channel("Z", |x| 100.0 + x as f32, 0),
                channel("glow.R", |_| 2.0, 0),
                channel("glow.G", |x| -ramp(x), 0),
                channel("glow.B", |_| 0.0, 0),
                channel("normal.X", |_| -1.0, 0),
                channel("normal.Y", ramp, 0),
                channel("normal.Z", |_| 1.0, 0),
                channel("uv.U", ramp, 1),
                channel("uv.V", |_| 0.75, 1),
                channel("index.id", |x| x as f32, 2),
            ],
        )],
    );
    let (mut c, names) = layers_of(&file);
    assert_eq!(names, ["RGBA", "Z", "glow", "index.id", "normal", "uv"]);
    let mut of = |layer: Option<&str>| {
        let (h, _) = c.open_layer(&file, SOFTWARE, layer).expect("opens");
        let px = row(&mut c, h, 0);
        c.close(h);
        px[9]
    };
    assert_eq!(of(None), [1.125, 0.5, 0.25, 1.0]);
    assert_eq!(of(Some("RGBA")), [1.125, 0.5, 0.25, 1.0]);
    assert_eq!(of(Some("Z")), [109.0, 109.0, 109.0, 1.0]);
    assert_eq!(of(Some("glow")), [2.0, -1.125, 0.0, 1.0]);
    assert_eq!(of(Some("index.id")), [9.0, 9.0, 9.0, 1.0]);
    assert_eq!(of(Some("normal")), [-1.0, 1.125, 1.0, 1.0]);
    assert_eq!(of(Some("uv")), [1.125, 0.75, 0.0, 1.0]);
    let e = c.open_layer(&file, SOFTWARE, Some("gone")).expect_err("no");
    assert!(e.to_string().contains("gone"), "{e}");
    assert_eq!(c.restarts(), 0);
}

/// What FFmpeg reads and what is read without it is the same picture, bit for bit.
#[test]
fn both_ways_of_reading_give_one_picture() {
    let dir = dir("media-look");
    let mut c = client();
    for (from, name) in [(0, "both-0.exr"), (-7, "both-7.exr")] {
        let file = dir.join(name);
        let one = |n, k: f32| channel(n, move |x| x as f32 * k, 1);
        let all = vec![one("R", 0.3), one("G", -0.1), one("B", 9.0), one("A", 0.02)];
        exr_at(&file, vec![(None, all)], from);
        let mut of = |layer: Option<&str>| {
            let (h, info) = c.open_layer(&file, SOFTWARE, layer).expect("opens");
            let take = |desc: &mish_media::FrameDesc, bytes: &[u8]| pack(desc, bytes);
            let bytes = c.video(h, 0, take).expect("a picture");
            assert_eq!(row(&mut c, h, 0)[2][2], 18.0);
            (bytes, info)
        };
        let (usual, named) = (of(None), of(Some("RGBA")));
        assert!(usual.0 == named.0, "{name}");
        let about = |i: MediaInfo| i.video.map(|v| (v.sample_aspect, v.color, v.pix_fmt));
        assert_eq!(about(usual.1), about(named.1), "{name}");
    }
}

#[test]
fn layers_of_later_parts_are_there_too() {
    let dir = dir("media-look");
    let color = |k: f32| {
        move |at: &str| {
            let name = |c: &str| format!("{at}{c}");
            let one = |c: &str, v: f32| channel(&name(c), move |_| v, 1);
            vec![one("R", k), one("G", 2.0 * k), one("B", 3.0 * k)]
        }
    };
    for n in 1..=2u8 {
        let more = f32::from(n - 1) * 10.0;
        exr(
            &dir.join(format!("parts_{n}.exr")),
            vec![
                (
                    Some("depth"),
                    vec![channel("Z", move |x| x as f32 + more, 0)],
                ),
                (Some("beauty"), color(0.125 + more)("")),
                (Some("fog"), color(0.5 + more)("fog.")),
                (Some("lamps"), color(0.75 + more)("light.")),
            ],
        );
    }
    let file = dir.join("parts_1.exr");
    let (mut c, names) = layers_of(&file);
    assert_eq!(names, ["depth.Z", "beauty", "fog", "lamps.light"]);
    let all = [
        // The picture of the file is in its second part.
        (None, [0.125, 0.25, 0.375, 1.0]),
        (Some("beauty"), [0.125, 0.25, 0.375, 1.0]),
        (Some("depth.Z"), [7.0, 7.0, 7.0, 1.0]),
        (Some("fog"), [0.5, 1.0, 1.5, 1.0]),
        (Some("lamps.light"), [0.75, 1.5, 2.25, 1.0]),
    ];
    for (layer, want) in all {
        let (h, info) = c.open_layer(&file, SOFTWARE, layer).expect("opens");
        assert!(info.video.expect("pictures").still);
        assert_eq!(row(&mut c, h, 0)[7], want, "{layer:?}");
        c.close(h);
    }
    // As a sequence each frame has the same layer.
    let opts = OpenOptions {
        sequence: Some([1, 2]),
        hardware: false,
    };
    let (h, info) = c.open_layer(&file, opts, Some("depth.Z")).expect("opens");
    assert_eq!(info.video.expect("pictures").layers.len(), 4);
    assert_eq!(row(&mut c, h, 1)[7][0], 17.0);
    assert_eq!(row(&mut c, h, 0)[7][0], 7.0);
    assert_eq!(c.restarts(), 0);
}

/// OpenEXR keeps its colours multiplied, and says so nowhere. Some programs do not.
#[test]
fn colours_of_openexr_are_multiplied_unless_it_is_plain_to_see() {
    let dir = dir("media-look");
    let mut c = client();
    let cover = |x: usize| (x as f32 / 30.0).min(1.0);
    let write = |name: &str, color: &dyn Fn(usize) -> f32| {
        let file = dir.join(name);
        let all = ["R", "G", "B"].map(|n| channel(n, color, 0));
        let mut all: Vec<_> = all.into();
        all.push(channel("A", cover, 0));
        exr(&file, vec![(None, all)]);
        file
    };
    let mut read = |file: &Path| import(&mut c, file).2.alpha;
    let as_usual = write("multiplied.exr", &|x| 0.6 * cover(x));
    assert_eq!(read(&as_usual), AlphaMode::Premultiplied);
    // Light that covers nothing.
    let glow = write("glow.exr", &|x| 0.5 * cover(x) + 0.05 * (x as f32 / 40.0));
    assert_eq!(read(&glow), AlphaMode::Premultiplied);
    // Brighter than white, and so brighter than its alpha.
    let bright = write("bright.exr", &|x| 5.0 * cover(x));
    assert_eq!(read(&bright), AlphaMode::Premultiplied);
    let other = write("straight.exr", &|_| 0.6);
    assert_eq!(read(&other), AlphaMode::Straight);
}
