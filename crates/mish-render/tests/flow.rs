// SPDX-License-Identifier: GPL-3.0-only
//! Where everything goes from one frame to the next, on films whose movement is known, and the
//! frames that are made between two others.

mod common;

use common::{B, engine, smooth};
use mish_core::effect::Effect;
use mish_core::layer::{LayerKind, Switch};
use mish_core::project::{AlphaMode, BitDepth, Footage, FootageMeta};
use mish_core::property::PropGroup;
use mish_core::{Command, FrameRate, Id, LayerRef, Time};
use mish_render::{CancelToken, Engine, Image, Media, RenderSettings};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

const W: u32 = 480;
const H: u32 = 270;
/// Of the film; the composition has 30.
const RATE: u32 = 10;

type At = [f64; 2];

/// What is seen at a place at a time, counted in frames of the film, and the way it goes until the
/// next one.
type Film = fn(At, f64) -> ([f32; 3], At);

struct Shot {
    film: Film,
    kept: Mutex<HashMap<u64, Arc<Image>>>,
}

impl Shot {
    fn new(film: Film) -> Shot {
        Shot {
            film,
            kept: Mutex::default(),
        }
    }
}

/// The picture at a time, each pixel the mean of four places in it.
fn picture(film: Film, n: f64) -> Vec<f32> {
    drawn(film, n, 2)
}

/// The same with so many places each way.
fn drawn(film: Film, n: f64, side: u32) -> Vec<f32> {
    let row = |y: u32| -> Vec<f32> {
        let mut out = Vec::new();
        for x in 0..W {
            let mut sum = [0.0f32; 3];
            for i in 0..side * side {
                let at = [x * side + i % side, y * side + i / side];
                let at = at.map(|v| (f64::from(v) + 0.5) / f64::from(side));
                let c = film(at, n).0;
                sum = [0, 1, 2].map(|k| sum[k] + c[k] / (side * side) as f32);
            }
            out.extend(sum);
            out.push(1.0);
        }
        out
    };
    std::thread::scope(|s| {
        let parts: Vec<_> = (0..15)
            .map(|i| {
                s.spawn(move || {
                    (H * i / 15..H * (i + 1) / 15)
                        .flat_map(row)
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        let made = parts.into_iter().map(|p| p.join().expect("drawn"));
        made.flatten().collect()
    })
}

impl Media for Shot {
    fn frame(&self, _: Id, seconds: f64) -> Option<Arc<Image>> {
        let n = (seconds * f64::from(RATE) + 1e-3).floor().max(0.0);
        let mut kept = self.kept.lock().expect("lock");
        let made = kept
            .entry(n as u64)
            .or_insert_with(|| Arc::new(Image::new(W, H, picture(self.film, n))));
        Some(made.clone())
    }
}

/// Spots of all sizes, from 0.1 to 0.9.
fn spots([x, y]: At, seed: u32) -> [f32; 3] {
    [0, 1, 2].map(|c| {
        let of = |size: f64, i: u32| smooth([x / size, y / size, f64::from(c)], seed + i);
        let v = 0.5 * of(40.0, 0) + 0.3 * of(12.0, 1) + 0.2 * of(4.0, 2);
        (0.1 + 0.8 * v) as f32
    })
}

fn slid([x, y]: At, n: f64) -> ([f32; 3], At) {
    let by = [7.3, -3.6];
    (spots([x - by[0] * n, y - by[1] * n], 1), by)
}

fn far([x, y]: At, n: f64) -> ([f32; 3], At) {
    let by = [46.0, 17.0];
    (spots([x - by[0] * n, y - by[1] * n], 1), by)
}

/// Around the middle, two degrees and three percent a frame.
fn turned([x, y]: At, n: f64) -> ([f32; 3], At) {
    let d = [x - 240.0, y - 135.0];
    let to = |n: f64| {
        let (s, c) = (-2.0 * n).to_radians().sin_cos();
        let k = 1.03f64.powf(-n);
        [k * (c * d[0] - s * d[1]), k * (s * d[0] + c * d[1])]
    };
    let next = to(-1.0);
    (spots(to(n), 5), [next[0] - d[0], next[1] - d[1]])
}

/// A card goes to the right in front of a picture that goes slowly to the left.
fn passing([x, y]: At, n: f64) -> ([f32; 3], At) {
    let by = 14.0;
    let own = [x - 120.0 - by * n, y - 80.0];
    if (0.0..120.0).contains(&own[0]) && (0.0..100.0).contains(&own[1]) {
        return (spots(own, 40), [by, 0.0]);
    }
    (spots([x + 3.0 * n, y], 9), [-3.0, 0.0])
}

fn scene(name: &str, on: &[Switch], effect: Option<&str>, rate: FrameRate) -> (B, Id, LayerRef) {
    sized([W, H], name, on, effect, rate)
}

fn sized(
    [width, height]: [u32; 2],
    name: &str,
    on: &[Switch],
    effect: Option<&str>,
    rate: FrameRate,
) -> (B, Id, LayerRef) {
    let mut b = B::new();
    b.depth(BitDepth::ThirtyTwo, false, None);
    let item = b.p().peek_id();
    let mut footage = Footage::file(format!("/{name}.mov"));
    footage.alpha = AlphaMode::Ignore;
    footage.meta = Some(FootageMeta {
        width,
        height,
        frames: 60,
        frame_rate: FrameRate::new(RATE, 1).expect("rate"),
        duration: Time(60 * common::S / i64::from(RATE)),
        has_video: true,
        has_audio: false,
        still: false,
    });
    b.ap(Command::AddFootage {
        id: item,
        name: "film".into(),
        parent: None,
        footage,
    });
    let c = b.comp(width, height, [0.0; 3]);
    let mut own = b.p().comp(c).expect("comp").settings.clone();
    own.frame_rate = rate;
    b.ap(Command::SetCompSettings {
        comp: c,
        settings: own,
    });
    let at = b.layer(c, LayerKind::Footage { item }, [0.0; 2]);
    for switch in on {
        b.ap(Command::SetSwitch {
            at,
            switch: *switch,
            on: true,
        });
    }
    if let Some(kind) = effect {
        let id = b.p().peek_id();
        b.ap(Command::AddEffect {
            at,
            index: 0,
            effect: Effect::new(id, kind),
            props: PropGroup::default(),
        });
    }
    (b, c, at)
}

fn see(e: &mut Engine, (b, c, _): &(B, Id, LayerRef), shot: &Shot, t: Time) -> Vec<f32> {
    let settings = RenderSettings::default();
    let made = e
        .render(b.p(), *c, t, &settings, shot, &CancelToken::new())
        .expect("render");
    assert!(made.complete);
    e.read_f32(&made).expect("read")
}

/// How far the ways that are found are off, in pixels: in the middle one of all, on average, and in
/// how many of a hundred by more than a pixel.
fn off(e: &mut Engine, (name, film): (&str, Film)) -> [f64; 3] {
    let own = FrameRate::new(RATE, 1).expect("rate");
    let s = scene(name, &[], Some("flow_shown"), own);
    let px = see(e, &s, &Shot::new(film), own.frame_to_time(2));
    let mut all = Vec::new();
    for y in 0..H {
        for x in 0..W {
            let at = [x, y].map(|v| f64::from(v) + 0.5);
            let way = film(at, 2.0).1;
            let to = [at[0] + way[0], at[1] + way[1]];
            if to[0] < 0.0 || to[1] < 0.0 || to[0] > f64::from(W) || to[1] > f64::from(H) {
                continue;
            }
            let got = common::at(&px, W, x, y);
            all.push((f64::from(got[0]) - way[0]).hypot(f64::from(got[1]) - way[1]));
        }
    }
    all.sort_by(f64::total_cmp);
    let n = all.len() as f64;
    let wrong = all.iter().filter(|v| **v > 1.0).count() as f64;
    [
        all[all.len() / 2],
        all.iter().sum::<f64>() / n,
        100.0 * wrong / n,
    ]
}

/// How much a frame between two others is like the one that would be there, in decibels.
fn alike(
    e: &mut Engine,
    (name, shot): (&str, &Shot),
    right: &[f32],
    on: &[Switch],
    frame: i64,
) -> f64 {
    let s = scene(name, on, None, FrameRate::FPS_30);
    let px = see(e, &s, shot, FrameRate::FPS_30.frame_to_time(frame));
    keep(&format!("{name}-{frame}-{}-made", on.len()), &px);
    keep(&format!("{name}-{frame}-{}-right", on.len()), right);
    decibels(&px, right)
}

/// A photograph of one's own, for a look at more than spots: MISH_FLOW_PHOTO.
fn photo([x, y]: At) -> [f32; 3] {
    static ALL: std::sync::OnceLock<image::Rgb32FImage> = std::sync::OnceLock::new();
    let own = ALL.get_or_init(|| {
        let path = std::env::var("MISH_FLOW_PHOTO").expect("a photograph");
        let own = image::open(path).expect("opens");
        own.resize_to_fill(960, 540, image::imageops::FilterType::Triangle)
            .to_rgb32f()
    });
    let c = [x, y].map(|v| v.max(0.0) - 0.5);
    let f = c.map(f64::floor);
    let t = [c[0] - f[0], c[1] - f[1]].map(|v| v as f32);
    let of = |i: u32, j: u32| {
        let x = (f[0].max(0.0) as u32 + i).min(959);
        own.get_pixel(x, (f[1].max(0.0) as u32 + j).min(539)).0
    };
    let mix = |a: [f32; 3], b: [f32; 3], t: f32| [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t);
    mix(
        mix(of(0, 0), of(1, 0), t[0]),
        mix(of(0, 1), of(1, 1), t[0]),
        t[1],
    )
}

/// A round piece of it goes over the rest.
fn photographed([x, y]: At, n: f64) -> ([f32; 3], At) {
    let by = [11.0, 5.0];
    let own = [x - 150.0 - by[0] * n, y - 110.0 - by[1] * n];
    if own[0].hypot(own[1]) < 60.0 {
        return (photo([own[0] + 700.0, own[1] + 330.0]), by);
    }
    (
        photo([x + 200.0 + 6.0 * n, y + 150.0 - 1.5 * n]),
        [-6.0, 1.5],
    )
}

const FILMS: [(&str, Film); 4] = [
    ("slid", slid),
    ("far", far),
    ("turned", turned),
    ("passing", passing),
];

/// How much two pictures are alike, in decibels.
fn decibels(a: &[f32], b: &[f32]) -> f64 {
    let sum: f64 = a.iter().zip(b).map(|(a, b)| f64::from(a - b).powi(2)).sum();
    // The opacity is the same all over.
    -10.0 * (sum / (0.75 * a.len() as f64)).log10()
}

fn keep(name: &str, px: &[f32]) {
    if let Ok(to) = std::env::var("MISH_FLOW_TO") {
        let bytes: Vec<u8> = px.iter().map(|v| (v * 255.0).round() as u8).collect();
        let path = format!("{to}/{name}.png");
        image::save_buffer(path, &bytes, W, H, image::ColorType::Rgba8).expect("png");
    }
}

/// The third frame with a trail, and without, against what a shutter that is open for half of the
/// time sees.
fn trail(e: &mut Engine, name: &str, film: Film) -> [f64; 2] {
    let own = FrameRate::new(RATE, 1).expect("rate");
    let shot = Shot::new(film);
    let t = own.frame_to_time(2);
    let with = see(e, &scene(name, &[], Some("motion_trail"), own), &shot, t);
    let sharp = see(e, &scene(name, &[], None, own), &shot, t);
    let mut right = vec![0.0; with.len()];
    for i in 0..16 {
        let n = 2.0 + (f64::from(i) + 0.5) / 32.0 - 0.25;
        for (sum, v) in right.iter_mut().zip(drawn(film, n, 1)) {
            *sum += v / 16.0;
        }
    }
    keep(&format!("{name}-trail"), &with);
    keep(&format!("{name}-open"), &right);
    keep(&format!("{name}-sharp"), &sharp);
    [&with, &sharp].map(|px| decibels(px, &right))
}

#[test]
fn a_trail_is_like_an_open_shutter() {
    let Some(mut e) = engine() else {
        return;
    };
    for ((name, film), least) in FILMS.into_iter().zip([46.0, 38.0, 40.0, 44.0]) {
        let [with, sharp] = trail(&mut e, name, film);
        println!("{name}: {with:.1} dB with a trail, {sharp:.1} dB without");
        assert!(with > least, "{name}: {with}, without {sharp}");
    }
}

#[test]
#[ignore = "needs a photograph"]
fn of_a_photograph() {
    let mut e = engine().expect("engine");
    let [middle, mean, wrong] = off(&mut e, ("photo", photographed));
    println!("photo: {middle:.3} px in the middle, {mean:.3} on average, {wrong:.1} % wrong");
    let [with, sharp] = trail(&mut e, "photo", photographed);
    println!("photo: {with:.1} dB with a trail, {sharp:.1} dB without");
    let shot = Shot::new(photographed);
    for (on, what) in [
        (&[Switch::FrameBlend, Switch::FrameMotion][..], "made"),
        (&[Switch::FrameBlend], "mixed"),
    ] {
        let right = picture(photographed, 7.0 / 3.0);
        let got = alike(&mut e, ("photo", &shot), &right, on, 7);
        println!("photo {what}: {got:.1} dB");
    }
}

/// Another scene begins with the fourth frame.
fn cut([x, y]: At, n: f64) -> ([f32; 3], At) {
    if n < 3.0 {
        return slid([x, y], n);
    }
    (spots([y * 1.3 + 900.0, x - 4.0 * n], 70), [4.0, 0.0])
}

/// Between two scenes there is nothing to be made: the nearer one is shown.
#[test]
fn a_new_scene_is_not_mixed_with_the_one_before() {
    let Some(mut e) = engine() else {
        return;
    };
    let shot = Shot::new(cut);
    let motion = [Switch::FrameBlend, Switch::FrameMotion];
    let slow = scene("cut", &motion, None, FrameRate::FPS_30);
    for (frame, own) in [(7, 2.0), (8, 3.0)] {
        let px = see(&mut e, &slow, &shot, FrameRate::FPS_30.frame_to_time(frame));
        let same = decibels(&px, &picture(cut, own));
        assert!(same > 100.0, "frame {frame}: {same}");
    }
    // Nor does the last frame of the first one get a trail that leads there.
    let own = FrameRate::new(RATE, 1).expect("rate");
    let trail = scene("cut", &[], Some("motion_trail"), own);
    let px = see(&mut e, &trail, &shot, own.frame_to_time(2));
    assert!(decibels(&px, &picture(cut, 2.0)) > 100.0);
}

/// Frames that were shot stay as they are, and so does what stands still.
#[test]
fn what_was_shot_is_not_touched() {
    let Some(mut e) = engine() else {
        return;
    };
    let motion = [Switch::FrameBlend, Switch::FrameMotion];
    let slow = scene("slid", &motion, None, FrameRate::FPS_30);
    let px = see(
        &mut e,
        &slow,
        &Shot::new(slid),
        FrameRate::FPS_30.frame_to_time(6),
    );
    assert!(decibels(&px, &picture(slid, 2.0)) > 100.0);

    let still: Film = |at, _| (spots(at, 3), [0.0; 2]);
    let (shot, right) = (Shot::new(still), picture(still, 0.0));
    let slow = scene("still", &motion, None, FrameRate::FPS_30);
    let made = see(&mut e, &slow, &shot, FrameRate::FPS_30.frame_to_time(7));
    let own = FrameRate::new(RATE, 1).expect("rate");
    let trail = scene("still", &[], Some("motion_trail"), own);
    let blurred = see(&mut e, &trail, &shot, own.frame_to_time(2));
    for px in [made, blurred] {
        let same = decibels(&px, &right);
        assert!(same > 90.0, "{same}");
    }
}

/// Pictures that are smaller than what is looked at around a pixel, and half transparent ones.
#[test]
fn small_pictures_have_no_holes() {
    struct Small([u32; 2]);
    impl Media for Small {
        fn frame(&self, _: Id, seconds: f64) -> Option<Arc<Image>> {
            let n = (seconds * f64::from(RATE) + 1e-3).floor() as f32;
            let [w, h] = self.0;
            let one = |i| [0.2 + 0.1 * n, 0.3, 0.05 * i as f32 % 0.5, 0.5];
            Some(Arc::new(Image::new(
                w,
                h,
                (0..w * h).flat_map(one).collect(),
            )))
        }
    }
    let Some(mut e) = engine() else {
        return;
    };
    let motion = [Switch::FrameBlend, Switch::FrameMotion];
    for size in [[1, 1], [3, 2], [40, 1], [17, 33]] {
        let name = format!("small{size:?}");
        let s = sized(
            size,
            &name,
            &motion,
            Some("motion_trail"),
            FrameRate::FPS_30,
        );
        let settings = RenderSettings::default();
        for frame in [4, 7] {
            let t = FrameRate::FPS_30.frame_to_time(frame);
            let made = e
                .render(
                    s.0.p(),
                    s.1,
                    t,
                    &settings,
                    &Small(size),
                    &CancelToken::new(),
                )
                .expect("render");
            let px = e.read_f32(&made).expect("read");
            assert!(
                px.iter().all(|v| (0.0..=1.0).contains(v)),
                "{size:?}: {px:?}"
            );
            assert!(px.chunks(4).all(|p| p[0] > 0.15), "{size:?}: {px:?}");
        }
    }
}

/// Of film of 4K, each frame a new one. Run alone and in release, see docs/BENCH.md.
#[test]
#[ignore = "a measurement"]
fn time_in_4k() {
    struct Big([Arc<Image>; 2]);
    impl Media for Big {
        fn frame(&self, _: Id, seconds: f64) -> Option<Arc<Image>> {
            let n = (seconds * f64::from(RATE) + 1e-3).floor() as usize;
            Some(self.0[n % 2].clone())
        }
    }
    let mut e = engine().expect("engine");
    let film = Big([0, 1].map(|n| {
        let one = picture(passing, f64::from(n));
        let mut px = Vec::with_capacity(3840 * 2160 * 4);
        for y in 0..2160 {
            for x in 0..3840 {
                px.extend(common::at(&one, W, x * W / 3840, y * H / 2160));
            }
        }
        Arc::new(Image::new(3840, 2160, px))
    }));
    let own = FrameRate::new(RATE, 1).expect("rate");
    let both = [Switch::FrameBlend, Switch::FrameMotion];
    for (what, on, effect, rate) in [
        ("as it is", &[][..], None, FrameRate::FPS_30),
        ("mixed", &both[..1], None, FrameRate::FPS_30),
        ("from the motion", &both, None, FrameRate::FPS_30),
        ("as it is, no slower", &[], None, own),
        ("with a trail", &[], Some("motion_trail"), own),
    ] {
        let (b, c, _) = sized([3840, 2160], what, on, effect, rate);
        let mut took = Vec::new();
        for frame in 0..40 {
            // Those of slow film that are not in it.
            let frame = if rate == own {
                frame
            } else {
                frame * 3 / 2 + 1
            };
            let t = rate.frame_to_time(frame);
            let start = std::time::Instant::now();
            let s = RenderSettings::default();
            e.render(b.p(), c, t, &s, &film, &CancelToken::new())
                .expect("render");
            let done = wgpu::PollType::wait_indefinitely();
            e.gpu().device.poll(done).expect("the GPU answers");
            took.push(start.elapsed().as_secs_f64() * 1e3);
        }
        took.sort_by(f64::total_cmp);
        println!(
            "{what}: median {:.1} ms, worst {:.1} ms",
            took[20], took[39]
        );
    }
}

#[test]
fn the_ways_are_right() {
    let Some(mut e) = engine() else {
        return;
    };
    // On average in pixels, and how many of a hundred are wrong: at most.
    for ((name, film), most) in
        FILMS
            .into_iter()
            .zip([[0.1, 0.2], [0.1, 0.5], [0.1, 0.2], [0.4, 4.0]])
    {
        let [middle, mean, wrong] = off(&mut e, (name, film));
        println!("{name}: {middle:.3} px in the middle, {mean:.3} on average, {wrong:.1} % wrong");
        assert!(mean < most[0] && wrong < most[1], "{name}: {mean}, {wrong}");
    }
}

#[test]
fn a_new_frame_is_like_the_one_that_was_there() {
    let Some(mut e) = engine() else {
        return;
    };
    let motion = [Switch::FrameBlend, Switch::FrameMotion];
    for ((name, film), least) in FILMS.into_iter().zip([50.0, 38.0, 50.0, 40.0]) {
        let shot = Shot::new(film);
        for frame in [7, 8] {
            let right = picture(film, frame as f64 / 3.0);
            let made = alike(&mut e, (name, &shot), &right, &motion, frame);
            let mixed = alike(&mut e, (name, &shot), &right, &motion[..1], frame);
            println!("{name} {frame}: {made:.1} dB, mixed {mixed:.1} dB");
            assert!(made > least, "{name} {frame}: {made}, mixed {mixed}");
        }
    }
}
