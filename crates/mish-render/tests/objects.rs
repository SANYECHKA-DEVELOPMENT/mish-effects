// SPDX-License-Identifier: GPL-3.0-only
//! Objects of a rendered picture as a matte: from the file to the frame.

mod common;
#[path = "../../mish-media-helper/tests/common/exr.rs"]
mod made;

use common::{B, engine};
use made::{BORDER, HIGH, LEFT, Made, RIGHT, WIDE, write};
use mish_core::effect::Effect;
use mish_core::layer::{LayerKind, props};
use mish_core::project::{Footage, FootageMeta};
use mish_core::time::{FrameRate, Time};
use mish_core::value::Value;
use mish_core::{Command, Id, LayerRef};
use mish_media::client::{HelperCommand, MediaClient};
use mish_render::{Engine, FootageMedia, RenderSettings};
use std::path::{Path, PathBuf};

const OBJECTS: &str = "View.CryptoObject";
const SIZE: [u32; 2] = [WIDE as u32, HIGH as u32];

fn helper() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let name = format!("mish-media-helper{}", std::env::consts::EXE_SUFFIX);
    let dirs = exe.ancestors().skip(1).take(2);
    let found = dirs.map(|d| d.join(&name)).find(|p| p.is_file());
    let must = std::env::var("MISH_REQUIRE_FFMPEG").as_deref() == Ok("1");
    assert!(found.is_some() || !must, "the media helper is not built");
    found
}

struct Scene {
    b: B,
    comp: Id,
    film: LayerRef,
    media: FootageMedia,
    engine: Engine,
}

fn footage(b: &mut B, comp: Id, file: &Path) -> LayerRef {
    let item = b.p().peek_id();
    let mut footage = Footage::file(file.to_string_lossy());
    footage.meta = Some(FootageMeta {
        width: SIZE[0],
        height: SIZE[1],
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
        name: "render".into(),
        parent: None,
        footage,
    });
    b.layer(comp, LayerKind::Footage { item }, [0.0, 0.0])
}

fn scene(name: &str) -> Option<Scene> {
    let media = MediaClient::with_command(HelperCommand::new(helper()?));
    let engine = engine()?;
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("render-objects");
    std::fs::create_dir_all(&dir).expect("a folder");
    let file = dir.join(name);
    write(&file, Made::default());
    let mut b = B::new();
    let comp = b.comp(SIZE[0], SIZE[1], [0.0; 3]);
    let film = footage(&mut b, comp, &file);
    Some(Scene {
        b,
        comp,
        film,
        media: FootageMedia::new(media).software_only(),
        engine,
    })
}

impl Scene {
    fn effect(&mut self, on: LayerRef, values: &[(&str, Value)]) -> Id {
        let id = Id(900);
        let d = mish_effects::find("cryptomatte").expect("the effect");
        self.b.ap(Command::AddEffect {
            at: on,
            effect: Effect::new(id, d.id),
            index: 0,
            props: d.props(SIZE.map(f64::from)),
        });
        for (name, value) in values {
            self.set(on, name, value.clone());
        }
        id
    }

    fn set(&mut self, on: LayerRef, name: &str, value: Value) {
        self.b.ap(Command::SetValue {
            at: on,
            path: Effect::prop(Id(900), name),
            value,
        });
    }

    fn render(&mut self, downsample: u32) -> (usize, Vec<[f32; 4]>) {
        let see = RenderSettings {
            transparent: true,
            downsample,
            ..RenderSettings::default()
        };
        self.media.sync(self.b.p());
        let (w, _, px) = self
            .engine
            .render_rgba8(self.b.p(), self.comp, 0, &see, &self.media)
            .expect("a frame");
        let px = px.as_chunks::<4>().0;
        let px = px.iter().map(|p| p.map(|v| f32::from(v) / 255.0));
        (w as usize, px.collect())
    }

    fn row(&mut self) -> Vec<[f32; 4]> {
        let (w, px) = self.render(1);
        px[w * HIGH / 2..][..w].to_vec()
    }
}

fn text(t: &str) -> Value {
    Value::Text(t.into())
}

/// How much of the pixel in this column the object on the left covers.
fn left(x: usize) -> f32 {
    match x {
        BORDER..31 => 1.0,
        31 | 32 => 0.25,
        _ => 0.0,
    }
}

fn inside(x: usize) -> f32 {
    f32::from(u8::from((BORDER..WIDE - BORDER).contains(&x)))
}

fn covers(row: &[[f32; 4]], want: impl Fn(usize) -> f32, what: &str) {
    for (x, p) in row.iter().enumerate() {
        let w = want(x);
        assert!((p[3] - w).abs() < 0.005, "{what}: {p:?}, not {w} at {x}");
    }
}

#[test]
fn the_chosen_objects_stay() {
    let Some(mut s) = scene("stay.exr") else {
        return;
    };
    let plain = s.row();
    let film = s.film;
    s.effect(film, &[("group", text(OBJECTS))]);
    assert_eq!(s.row(), plain, "with nothing chosen it is as it was");

    s.set(film, "objects", text(LEFT));
    covers(&s.row(), left, "one");
    s.set(film, "objects", text(RIGHT));
    covers(&s.row(), |x| inside(x) - left(x), "the other");
    s.set(film, "objects", text(&format!("{LEFT}\n{RIGHT}")));
    covers(&s.row(), inside, "both");
    s.set(film, "objects", text(LEFT));
    s.set(film, "invert", Value::Enum(1));
    // Of what the picture has at all.
    let had: Vec<f32> = plain.iter().map(|p| p[3]).collect();
    covers(&s.row(), |x| (1.0 - left(x)) * had[x], "the rest");
    s.set(film, "objects", text("Nobody"));
    s.set(film, "invert", Value::Enum(0));
    covers(&s.row(), |_| 0.0, "nobody");
    // One of the other set by its name.
    s.set(film, "objects", text(LEFT));
    s.set(film, "group", text("No such set"));
    covers(&s.row(), |_| 0.0, "no set");
}

/// A preview at half the size has the same objects in the same places.
#[test]
fn a_smaller_preview_shows_the_same() {
    let Some(mut s) = scene("small.exr") else {
        return;
    };
    let film = s.film;
    s.effect(film, &[("group", text(OBJECTS)), ("objects", text(LEFT))]);
    let (w, px) = s.render(2);
    assert_eq!(w, WIDE / 2);
    let row = &px[w * HIGH / 4..][..w];
    let own = |x| (left(2 * x) + left(2 * x + 1)) / 2.0;
    // At the edges the pixels around count too.
    for x in (0..w).filter(|x| ![1, 2, 14, 15, 16].contains(x)) {
        assert!((row[x][3] - own(x)).abs() < 0.01, "{x}: {:?}", row[x]);
    }
}

/// The objects may be in another file than the picture.
#[test]
fn another_layer_may_have_the_objects() {
    let Some(mut s) = scene("other.exr") else {
        return;
    };
    let film = s.film;
    let (comp, [w, h]) = (s.comp, SIZE);
    let solid = s.b.solid(comp, [1.0, 0.0, 0.0, 1.0], w, h, [0.0, 0.0]);
    let layer = Value::Layer(Some(film.layer));
    s.effect(
        solid,
        &[
            ("group", text(OBJECTS)),
            ("objects", text(LEFT)),
            ("layer", layer),
        ],
    );
    s.b.set(film, props::OPACITY, Value::Scalar(0.0));
    covers(&s.row(), left, "from the other layer");
    // Without one it looks in its own, and a solid has none.
    s.set(solid, "layer", Value::Layer(None));
    covers(&s.row(), |_| 0.0, "a solid");
}

#[test]
fn every_object_has_a_colour() {
    let Some(mut s) = scene("colours.exr") else {
        return;
    };
    let film = s.film;
    s.effect(film, &[("group", text(OBJECTS)), ("view", Value::Enum(2))]);
    let row = s.row();
    let far = |a: [f32; 4], b: [f32; 4]| (0..3).map(|i| (a[i] - b[i]).abs()).fold(0.0, f32::max);
    assert!(far(row[10], row[50]) > 0.2, "{:?} {:?}", row[10], row[50]);
    assert_eq!(row[10], row[20]);
    s.set(film, "view", Value::Enum(1));
    s.set(film, "objects", text(LEFT));
    let row = s.row();
    assert_eq!(row[10], [1.0; 4]);
    assert_eq!(row[50], [0.0, 0.0, 0.0, row[50][3]]);
}

/// It is known which object is where, for a click.
#[test]
fn an_object_is_found_by_its_place() {
    let Some(s) = scene("place.exr") else {
        return;
    };
    s.media.sync(s.b.p());
    let LayerKind::Footage { item } =
        s.b.p().comp(s.comp).expect("comp").layers[&s.film.layer].kind
    else {
        panic!("footage");
    };
    let at = |x| {
        s.media
            .object_at(item, 0.0, OBJECTS, [x, 0.5])
            .expect("read")
    };
    assert_eq!(at(0.2).object.as_deref(), Some(LEFT));
    assert_eq!(at(0.8).object.as_deref(), Some(RIGHT));
    assert_eq!(at(0.01).object, None);
    assert_eq!(at(0.2).sets, ["View.CryptoMaterial", OBJECTS]);
}
