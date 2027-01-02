// SPDX-License-Identifier: GPL-3.0-only
//! Objects of a rendered picture are chosen by a click in it.
//!
//! Needs the media helper and a GPU; without them it skips, unless they are required.

use super::handle_tests::{BOX, Bench, COMP, the_box};
use super::viewer_tests::gpu;
use crate::i18n::tr;
use crate::panels::Panel;
use egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable as _;
use made::{HIGH, LEFT, MATERIAL, Made, RIGHT, WIDE, write};
use mish_core::effect::Effect;
use mish_core::layer::{Layer, LayerKind, props};
use mish_core::project::{Footage, FootageMeta};
use mish_core::property::path;
use mish_core::time::{FLICKS_PER_SECOND, FrameRate, Time};
use mish_core::{Command, Id, LayerRef, Property, Value};
use std::time::{Duration, Instant};

#[path = "../../../mish-media-helper/tests/common/exr.rs"]
#[allow(dead_code)]
mod made;

const FILM: LayerRef = LayerRef {
    comp: COMP,
    layer: Id(800),
};
const EFFECT: Id = Id(900);
const OBJECTS: &str = "View.CryptoObject";

fn helper() -> bool {
    let there = mish_media::client::HelperCommand::locate().is_ok();
    let must = std::env::var("MISH_REQUIRE_FFMPEG").as_deref() == Ok("1");
    assert!(there || !must, "the media helper is not built");
    there
}

impl Bench {
    fn run(&mut self, c: Command) {
        let s = self.h.state_mut().session.as_mut().expect("open");
        assert!(s.apply_in(c, None), "refused");
    }

    fn of_effect(&self, name: &str) -> String {
        let s = self.h.state().session.as_ref().expect("open");
        let l = &s.doc.project().comp(COMP).expect("there").layers[&FILM.layer];
        let p = l.props.get(&Effect::prop(EFFECT, name)).expect("a value");
        match &p.value {
            Value::Text(t) => t.clone(),
            v => panic!("{v:?}"),
        }
    }

    fn until(&mut self, what: &str, done: impl Fn(&Bench) -> bool) {
        let start = Instant::now();
        while !done(self) {
            assert!(start.elapsed() < Duration::from_secs(30), "no {what}");
            std::thread::sleep(Duration::from_millis(10));
            self.h.step();
        }
    }

    /// The picture on screen at a pixel of the footage.
    fn seen(&self, x: usize) -> [u8; 4] {
        let v = self.h.state().viewer.as_ref().expect("a viewer");
        let Some((_, _, [w, h])) = v.shown() else {
            return [0; 4];
        };
        let px = v.shown_pixels();
        let [cx, cy] = place(x);
        let at = [cx / 640.0 * f64::from(w), cy / 360.0 * f64::from(h)].map(|v| v as usize);
        let i = (at[1] * w as usize + at[0]) * 4;
        [px[i], px[i + 1], px[i + 2], px[i + 3]]
    }

    fn click_on(&mut self, x: usize) {
        let [cx, cy] = place(x);
        let q = self.screen(cx, cy);
        self.click(q, Modifiers::NONE);
    }
}

/// Where a pixel in the middle row of the footage is in the composition.
fn place(x: usize) -> [f64; 2] {
    [320.0 + (x as f64 + 0.5 - WIDE as f64 / 2.0) * 5.0, 182.5]
}

/// The rendered picture, five times as large in the middle, with the effect.
fn bench(name: &str) -> Bench {
    let dir = std::env::temp_dir().join(format!("mish-objects-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a folder");
    let file = dir.join(name);
    write(&file, Made::default());
    let mut b = Bench::new(vec![(BOX, the_box())]);
    let item = Id(700);
    let mut footage = Footage::file(file.to_string_lossy());
    footage.meta = Some(FootageMeta {
        width: WIDE as u32,
        height: HIGH as u32,
        frame_rate: FrameRate::FPS_25,
        duration: Time::ZERO,
        frames: 1,
        has_video: true,
        has_audio: false,
        still: true,
        sounds: Vec::new(),
        layers: Vec::new(),
    });
    b.run(Command::AddFootage {
        id: item,
        name: "render".into(),
        parent: None,
        footage,
    });
    let kind = LayerKind::Footage { item };
    let mut layer = Layer::new("Render", kind, Time::ZERO, Time(2 * FLICKS_PER_SECOND));
    for (name, v) in [
        (props::ANCHOR, [WIDE as f64 / 2.0, HIGH as f64 / 2.0, 0.0]),
        (props::POSITION, [320.0, 180.0, 0.0]),
        (props::SCALE, [500.0, 500.0, 100.0]),
    ] {
        let at = path(&[props::TRANSFORM, name]);
        layer.props.insert(
            &at,
            match name {
                props::SCALE => Property::new(Value::Vec3(v)),
                _ => Property::spatial(Value::Vec3(v)),
            },
        );
    }
    b.run(Command::AddLayer {
        comp: COMP,
        id: FILM.layer,
        index: 0,
        layer: Box::new(layer),
    });
    let d = mish_effects::find("cryptomatte").expect("the effect");
    b.run(Command::AddEffect {
        at: FILM,
        index: 0,
        effect: Effect::new(EFFECT, d.id),
        props: d.props([WIDE as f64, HIGH as f64]),
    });
    b.select(&[FILM.layer]);
    b.show(Panel::EffectControls);
    b
}

#[test]
fn objects_are_chosen_by_a_click_in_the_picture() {
    let Some(_turn) = gpu().filter(|_| helper()) else {
        return;
    };
    let mut b = bench("click.exr");
    let set = tr("effect-cryptomatte-group");
    // The first set that the file has is shown before anything is chosen.
    let shown = |b: &Bench, text: &str| {
        b.h.query_by_label_contains(text).is_some()
            || b.h
                .query_all_by_label(set)
                .any(|n| n.value().is_some_and(|v| v.contains(text)))
    };
    b.until("name of the first set", |b| shown(b, "CryptoMaterial"));
    b.run(Command::SetValue {
        at: FILM,
        path: Effect::prop(EFFECT, "group"),
        value: Value::Text(OBJECTS.into()),
    });
    // On the left the picture is red.
    b.until("picture", |b| b.seen(10)[0] > 200);

    let button = tr("pick-objects");
    b.h.get_by_label(button).click();
    b.h.run_steps(2);
    let apart = |a: [u8; 4], b: [u8; 4]| (0..3).map(|i| a[i].abs_diff(b[i])).max() > Some(40);
    let red = [255, 0, 0, 255];
    b.until("colours", |b| {
        apart(b.seen(10), red) && apart(b.seen(10), b.seen(50))
    });
    b.click_on(10);
    b.until("name", |b| b.of_effect("objects") == LEFT);
    // It goes on: another one, and the first out again.
    b.click_on(50);
    let both = format!("{LEFT}\n{RIGHT}");
    b.until("second name", |b| b.of_effect("objects") == both);
    b.click_on(10);
    b.until("name less", |b| b.of_effect("objects") == RIGHT);
    // Beside everything there is nothing to choose, and what is chosen stays.
    b.click_on(1);
    b.h.run_steps(20);
    assert_eq!(b.of_effect("objects"), RIGHT);
    b.h.key_press_modifiers(Modifiers::NONE, Key::Escape);
    // Only the right one is left in the picture: it is green, and under the rest is the box.
    b.until("matte", |b| {
        let [r, g, ..] = b.seen(50);
        r < 20 && g > 200 && b.seen(10)[0] < 250
    });
    // A click is an ordinary one again.
    b.click_on(50);
    b.h.run_steps(5);
    assert_eq!(b.of_effect("objects"), RIGHT);
    // Every click was a step.
    b.h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    b.h.run_steps(3);
    assert_eq!(b.of_effect("objects"), both);
}

#[test]
fn a_layer_without_objects_says_so() {
    let Some(_turn) = gpu().filter(|_| helper()) else {
        return;
    };
    let mut b = bench("without.exr");
    let set = Effect::prop(EFFECT, "layer");
    b.run(Command::SetValue {
        at: FILM,
        path: set,
        value: Value::Layer(Some(BOX)),
    });
    let none = tr("effects-no-objects");
    b.until("word about it", |b| {
        b.h.query_by_label_contains(none).is_some()
            || b.h
                .query_all_by_label(tr("effect-cryptomatte-group"))
                .any(|n| n.value().is_some_and(|v| v.contains(none)))
    });
    assert!(b.of_effect("objects").is_empty(), "{MATERIAL}");
}
