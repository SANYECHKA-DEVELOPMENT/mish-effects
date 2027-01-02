// SPDX-License-Identifier: GPL-3.0-only
//! Effects from the window: found, put on layers, dragged, changed, kept as presets.
//!
//! Needs a GPU, as the viewer does; without one it skips, unless MISH_REQUIRE_GPU=1.

use super::handle_tests::{BOX, Bench, COMP, OTHER, solid, the_box};
use super::viewer_tests::gpu;
use crate::actions::Action;
use crate::effects::browser::State;
use crate::i18n::{tr, trf};
use crate::panels::Panel;
use egui::{Key, Modifiers, Pos2, Vec2};
use egui_kittest::kittest::Queryable as _;
use mish_core::effect::Effect;
use mish_core::layer::Layer;
use mish_core::{Id, Value};
use mish_project::preset::Presets;

fn two() -> Vec<(Id, Layer)> {
    let other = solid("Other", [100, 100], [100.0, 100.0]);
    vec![(BOX, the_box()), (OTHER, other)]
}

impl Bench {
    fn effects(&self, layer: Id) -> Vec<Effect> {
        let s = self.h.state().session.as_ref().expect("open");
        let c = s.doc.project().comp(COMP).expect("there");
        c.layers[&layer].effects.iter().cloned().collect()
    }

    fn value(&self, layer: Id, effect: Id, name: &str) -> Value {
        let s = self.h.state().session.as_ref().expect("open");
        let l = &s.doc.project().comp(COMP).expect("there").layers[&layer];
        let p = l.props.get(&Effect::prop(effect, name)).expect("a value");
        p.value.clone()
    }

    fn keys(&mut self, m: Modifiers, key: Key) {
        self.h.key_press_modifiers(m, key);
        self.h.run_steps(3);
    }

    fn write(&mut self, text: &str) {
        self.h.event(egui::Event::Text(text.into()));
        self.h.run_steps(2);
    }

    /// The middle of the row in a list with this name.
    fn row(&self, role: egui::Role, name: &str) -> Pos2 {
        let all = self.h.query_all_by_role_and_label(role, name);
        let mut at = all.map(|n| n.rect().center());
        at.next().unwrap_or_else(|| panic!("no {name}"))
    }

    fn drop_effect(&mut self, to: Pos2) {
        // It may be below what the panel shows.
        let tint = self.h.get_by_role_and_label(egui::Role::ListItem, "Tint");
        tint.scroll_to_me();
        self.h.run_steps(20);
        let from = self.row(egui::Role::ListItem, "Tint");
        self.drag(from, to, Modifiers::NONE);
        self.h.run_steps(3);
    }
}

fn kinds(all: &[Effect]) -> Vec<&str> {
    all.iter().map(|e| e.kind.as_str()).collect()
}

#[test]
fn an_effect_is_found_and_applied_with_the_keyboard() {
    let Some(_turn) = gpu() else {
        return;
    };
    let mut b = Bench::new(two());
    b.select(&[BOX, OTHER]);
    b.keys(Modifiers::COMMAND | Modifiers::SHIFT, Key::F);
    b.write("tin");
    b.keys(Modifiers::NONE, Key::Enter);
    for layer in [BOX, OTHER] {
        assert_eq!(kinds(&b.effects(layer)), ["tint"]);
    }
    let ids = [BOX, OTHER].map(|l| b.effects(l)[0].id);
    assert_ne!(ids[0], ids[1]);
    // It is selected: the usual keys copy, switch the order and delete it.
    b.keys(Modifiers::COMMAND, Key::D);
    assert_eq!(b.effects(BOX).len(), 2);
    b.keys(Modifiers::ALT, Key::ArrowUp);
    assert_eq!(b.effects(BOX)[1].id, ids[0]);
    b.keys(Modifiers::NONE, Key::Delete);
    assert_eq!(b.effects(BOX).len(), 1);
    // One step each.
    for _ in 0..4 {
        b.keys(Modifiers::COMMAND, Key::Z);
    }
    assert!(b.effects(BOX).is_empty() && b.effects(OTHER).is_empty());
}

#[test]
fn a_colour_is_taken_from_the_picture() {
    let Some(_turn) = gpu() else {
        return;
    };
    let mut b = Bench::new(two());
    b.select(&[BOX]);
    let (at, id) = (
        mish_core::LayerRef {
            comp: COMP,
            layer: BOX,
        },
        Id(900),
    );
    let red = [0.8, 0.2, 0.2, 1.0];
    let mut props = mish_core::property::PropGroup::default();
    let color = mish_core::property::Property::new(Value::Color(red));
    props.insert(&["color".to_owned()], color);
    let add = mish_core::Command::AddEffect {
        at,
        index: 0,
        effect: Effect::new(id, "screen_key"),
        props,
    };
    let s = b.h.state_mut().session.as_mut().expect("open");
    assert!(s.apply_in(add, None));
    b.show(Panel::EffectControls);
    let pipette = tr("pick-color");
    let wait = |b: &mut Bench, done: &dyn Fn(&Bench) -> bool| {
        let start = std::time::Instant::now();
        while !done(b) {
            assert!(start.elapsed().as_secs() < 30, "it takes too long");
            std::thread::sleep(std::time::Duration::from_millis(10));
            b.h.step();
        }
    };
    let middle = |b: &Bench| {
        let v = b.h.state().viewer.as_ref().expect("a viewer");
        let Some((_, _, [w, h])) = v.shown() else {
            return 100;
        };
        let px = v.shown_pixels();
        let i = ((h / 2 * w + w / 2) * 4) as usize;
        px[i]
    };
    // The key has taken the box away.
    wait(&mut b, &|b| middle(b) < 20);
    b.h.get_by_label(pipette).click();
    b.h.run_steps(2);
    // Until there is a click it is there again, as the effect gets it.
    wait(&mut b, &|b| middle(b) > 200);
    // Escape leaves all as it was.
    b.keys(Modifiers::NONE, Key::Escape);
    wait(&mut b, &|b| middle(b) < 20);
    assert_eq!(b.value(BOX, id, "color"), Value::Color(red));

    b.h.get_by_label(pipette).click();
    b.h.run_steps(2);
    let on_the_box = b.screen(260.0, 170.0);
    b.click(on_the_box, Modifiers::NONE);
    wait(&mut b, &|b| b.value(BOX, id, "color") != Value::Color(red));
    let Value::Color(got) = b.value(BOX, id, "color") else {
        panic!("a colour");
    };
    for (g, w) in got.iter().zip([0.9, 0.3, 0.2, 1.0]) {
        assert!((g - w).abs() < 0.005, "{got:?}");
    }
    // The click was for the colour alone, and is one step.
    assert_eq!(b.selected(), [BOX]);
    wait(&mut b, &|b| middle(b) < 20);
    b.keys(Modifiers::COMMAND, Key::Z);
    assert_eq!(b.value(BOX, id, "color"), Value::Color(red));

    // With colour management the screen shows other numbers than the project has: those of the
    // project are taken.
    let s = b.h.state_mut().session.as_mut().expect("open");
    let mut settings = s.doc.project().settings.clone();
    settings.working_space = Some("ACEScg".into());
    assert!(s.apply_in(mish_core::Command::SetProjectSettings { settings }, None));
    b.h.run_steps(2);
    b.h.get_by_label(pipette).click();
    b.h.run_steps(2);
    b.click(on_the_box, Modifiers::NONE);
    wait(&mut b, &|b| b.value(BOX, id, "color") != Value::Color(red));
    let Value::Color(got) = b.value(BOX, id, "color") else {
        panic!("a colour");
    };
    for (g, w) in got.iter().zip([0.9, 0.3, 0.2, 1.0]) {
        assert!((g - w).abs() < 0.01, "{got:?}");
    }
}

#[test]
fn the_layer_menu_has_all_effects() {
    let Some(_turn) = gpu() else {
        return;
    };
    let mut b = Bench::new(two());
    b.select(&[OTHER]);
    for name in ["Layer", "Effects", "Colour", "Tint"] {
        // Captions in the panels have the same names.
        let item = b.h.get_by_role_and_label(egui::Role::Button, name);
        let at = item.rect().center();
        b.click(at, Modifiers::NONE);
        b.h.run_steps(3);
    }
    assert_eq!(kinds(&b.effects(OTHER)), ["tint"]);
    assert!(b.effects(BOX).is_empty());
}

#[test]
fn an_effect_goes_where_it_is_dropped() {
    let Some(_turn) = gpu() else {
        return;
    };
    let mut b = Bench::new(two());
    b.show(Panel::Effects);
    // On the picture, though another layer is selected.
    b.select(&[BOX]);
    let at = b.screen(100.0, 100.0);
    b.drop_effect(at);
    assert_eq!(kinds(&b.effects(OTHER)), ["tint"]);
    assert!(b.effects(BOX).is_empty());
    assert_eq!(b.selected(), [OTHER]);
    // Beside the layers nothing happens.
    let nowhere = b.screen(600.0, 340.0);
    b.drop_effect(nowhere);
    assert_eq!((b.effects(OTHER).len(), b.effects(BOX).len()), (1, 0));
    // On a layer of the timeline.
    b.show(Panel::Effects);
    let row = b.row(egui::Role::Row, "Box");
    b.drop_effect(row);
    assert_eq!(b.effects(BOX).len(), 1);
    // Among the effects in their panel: above the first one.
    let first = b.effects(BOX)[0].id;
    let head = b.at("Show the properties of Tint");
    b.drop_effect(head - Vec2::new(0.0, 8.0));
    let now = b.effects(BOX);
    assert_eq!((now.len(), now[1].id), (2, first));
}

#[test]
fn effects_are_changed_in_their_panel() {
    let Some(_turn) = gpu() else {
        return;
    };
    let mut b = Bench::new(two());
    b.select(&[BOX]);
    let what = crate::effects::What::Effect("tint");
    b.h.state_mut().apply_effect(what, None);
    b.h.run_steps(3);
    let id = b.effects(BOX)[0].id;
    // The number, and back again.
    let field = b.h.get_by_role_and_label(egui::Role::Slider, "Amount");
    let field = field.rect().center();
    b.click(field, Modifiers::NONE);
    b.write("30");
    b.keys(Modifiers::NONE, Key::Enter);
    assert_eq!(b.value(BOX, id, "amount"), Value::Scalar(30.0));
    let reset = b.at("Reset: Tint");
    b.click(reset, Modifiers::NONE);
    assert_eq!(b.value(BOX, id, "amount"), Value::Scalar(100.0));
    // Off and on.
    for on in [false, true] {
        let eye = b.at("Effect is on: Tint");
        b.click(eye, Modifiers::NONE);
        assert_eq!(b.effects(BOX)[0].enabled, on);
    }
    // Closed, its parameters are gone.
    let chevron = b.at("Show the properties of Tint");
    b.click(chevron, Modifiers::NONE);
    assert!(b.h.query_by_label("Amount").is_none());
    b.click(chevron, Modifiers::NONE);
    // A second one is dragged above the first.
    b.h.state_mut().apply_effect(what, None);
    b.h.run_steps(3);
    let second = b.effects(BOX)[1].id;
    let mut heads: Vec<Pos2> =
        b.h.get_all_by_role_and_label(egui::Role::Row, "Tint")
            .map(|n| n.rect().center())
            .collect();
    heads.sort_by(|a, b| a.y.total_cmp(&b.y));
    b.drag(heads[1], heads[0] - Vec2::new(0.0, 8.0), Modifiers::NONE);
    b.h.run_steps(2);
    assert_eq!(b.effects(BOX)[0].id, second);
}

#[test]
fn presets_are_saved_applied_and_deleted() {
    let Some(_turn) = gpu() else {
        return;
    };
    let dir = std::env::temp_dir().join(format!("mish-app-presets-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut b = Bench::new(two());
    b.h.state_mut().browser = State::new(Some(Presets::new(dir.clone())));
    b.select(&[BOX]);
    assert!(!b.h.state().enabled(Action::SavePreset));
    let what = crate::effects::What::Effect("tint");
    b.h.state_mut().apply_effect(what, None);
    b.h.run_steps(2);
    let id = b.effects(BOX)[0].id;
    // An amount that begins to change at the current time.
    b.go_to(20);
    let watch = b.at("Animate Amount");
    b.click(watch, Modifiers::NONE);
    assert!(b.h.state().enabled(Action::SavePreset));
    b.h.state_mut().run(Action::SavePreset);
    b.h.run_steps(3);
    let field = b.at("Name");
    b.click(field, Modifiers::NONE);
    b.keys(Modifiers::COMMAND, Key::A);
    b.write("Night");
    b.keys(Modifiers::NONE, Key::Enter);
    assert!(!b.h.state().dialog.is_open());
    assert_eq!(b.h.state().browser.presets.len(), 1);

    // On another layer, at another time.
    b.go_to(30);
    b.select(&[OTHER]);
    b.show(Panel::Effects);
    b.h.get_by_role_and_label(egui::Role::ListItem, "Night")
        .focus();
    b.h.run_steps(2);
    b.keys(Modifiers::NONE, Key::Enter);
    assert_eq!(kinds(&b.effects(OTHER)), ["tint"]);
    let new = b.effects(OTHER)[0].id;
    let time = |b: &Bench, layer: Id, id: Id| {
        let s = b.h.state().session.as_ref().expect("open");
        let c = s.doc.project().comp(COMP).expect("there");
        let p = c.layers[&layer].props.get(&Effect::prop(id, "amount"));
        c.settings
            .frame_rate
            .time_to_frame(p.expect("there").keys[0].time)
    };
    assert_eq!((time(&b, BOX, id), time(&b, OTHER, new)), (20, 30));

    b.h.state_mut().delete_preset(0);
    b.h.run_steps(2);
    assert!(b.h.state().browser.presets.is_empty());
    assert!(
        b.h.query_by_role_and_label(egui::Role::ListItem, "Night")
            .is_none()
    );
    std::fs::remove_dir_all(&dir).expect("clean up");
}

/// A table is chosen in the panel, and a file that is none is marked.
#[test]
fn a_table_is_chosen_in_the_panel() {
    let Some(_turn) = gpu() else {
        return;
    };
    let mut b = Bench::new(two());
    b.select(&[BOX]);
    b.keys(Modifiers::COMMAND | Modifiers::SHIFT, Key::F);
    b.write("lut");
    b.keys(Modifiers::NONE, Key::Enter);
    let id = b.effects(BOX)[0].id;
    let none = format!("File: {}", tr("table-choose"));
    let looks = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let (good, bad) = (looks.join("luts/dusk.cube"), looks.join("effects.mish"));
    let choose = |b: &mut Bench, label: &str, path: &std::path::Path| {
        crate::files::CHOSEN.set(Some(path.to_owned()));
        let at = b.h.get_by_label(label).rect().center();
        b.click(at, Modifiers::NONE);
        b.h.run_steps(3);
        assert_eq!(
            b.value(BOX, id, "file"),
            Value::Text(path.to_string_lossy().into_owned())
        );
    };
    choose(&mut b, &none, &good);
    choose(&mut b, "File: dusk.cube", &bad);
    // It is read in the background.
    let said = trf("table-unreadable", &[("file", "effects.mish".into())]);
    let said = format!("File: {said}");
    for _ in 0..200 {
        if b.h.query_by_label(&said).is_some() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
        b.h.run_steps(1);
    }
    panic!("nothing is said about it");
}

/// A curve is bent in the window under its button, in one step that is undone.
#[test]
fn a_curve_is_bent_in_the_panel() {
    let Some(_turn) = gpu() else {
        return;
    };
    let mut b = Bench::new(two());
    b.select(&[BOX]);
    b.keys(Modifiers::COMMAND | Modifiers::SHIFT, Key::F);
    b.write("curv");
    b.keys(Modifiers::NONE, Key::Enter);
    let id = b.effects(BOX)[0].id;
    let before = b.value(BOX, id, "red");
    // Captions have the same name.
    let at = b.row(egui::Role::Button, tr("effect-curves-red"));
    b.click(at, Modifiers::NONE);
    b.h.run_steps(3);
    let graph = b.row(egui::Role::Button, tr("curve-add"));
    b.click(graph + Vec2::new(-40.0, -50.0), Modifiers::NONE);
    b.h.run_steps(3);
    let Value::Path(now) = b.value(BOX, id, "red") else {
        panic!("not a curve");
    };
    assert_eq!(now.vertices.len(), 3);
    b.keys(Modifiers::NONE, Key::Escape);
    b.keys(Modifiers::COMMAND, Key::Z);
    assert_eq!(b.value(BOX, id, "red"), before);
}

/// An effect from a project of an older version shows what it can do since then. The first change
/// puts it into the project, in one step that is undone.
#[test]
fn a_parameter_that_came_later_is_there() {
    use mish_core::effect::Effect;
    use mish_core::{Command, LayerRef};
    let Some(_turn) = gpu() else {
        return;
    };
    let mut b = Bench::new(two());
    b.select(&[BOX]);
    b.keys(Modifiers::COMMAND | Modifiers::SHIFT, Key::F);
    b.write("lens blur");
    b.keys(Modifiers::NONE, Key::Enter);
    let id = b.effects(BOX)[0].id;
    let path = Effect::prop(id, "focus");
    let comp = b.h.state().active_comp.expect("open");
    let at = LayerRef { comp, layer: BOX };
    let s = b.h.state_mut().session.as_mut().expect("open");
    let gone = Command::RemoveProperty {
        at,
        path: path.clone(),
    };
    assert!(s.apply_in(gone, None), "{}", s.status);
    b.h.run_steps(3);
    let there = |b: &Bench| {
        let s = b.h.state().session.as_ref().expect("open");
        let l = &s.doc.project().comp(comp).expect("comp").layers[&BOX];
        l.props.get(&path).cloned()
    };
    assert!(there(&b).is_none());
    let name = tr("effect-lens_blur-focus");
    let watch = crate::i18n::trf("a11y-stopwatch", &[("name", name.into())]);
    let to = b.row(egui::Role::CheckBox, &watch);
    b.click(to, Modifiers::NONE);
    b.h.run_steps(3);
    assert_eq!(there(&b).expect("there now").keys.len(), 1);
    b.keys(Modifiers::COMMAND, Key::Z);
    assert!(there(&b).is_none(), "one step");
    // Its expression can be written as well.
    let button = crate::i18n::trf("a11y-expression", &[("name", name.into())]);
    let to = b.row(egui::Role::Button, &button);
    b.click(to, Modifiers::NONE);
    b.h.run_steps(3);
    assert!(there(&b).is_some());
}

/// Music has no picture to draw on: it gets a layer above it that shows its sound.
#[test]
fn an_effect_that_shows_sound_is_put_on_music() {
    use mish_core::layer::{LayerKind, props};
    use mish_core::project::{Footage, FootageMeta};
    use mish_core::{Command, FrameRate, Time};
    let Some(_turn) = gpu() else {
        return;
    };
    let mut b = Bench::new(two());
    let s = b.h.state_mut().session.as_mut().expect("open");
    let item = s.doc.project().peek_id();
    let mut footage = Footage::file("/music.wav");
    footage.meta = Some(FootageMeta {
        width: 0,
        height: 0,
        frames: 0,
        frame_rate: FrameRate::FPS_30,
        duration: Time::from_seconds(2),
        has_video: false,
        has_audio: true,
        still: false,
        sounds: Vec::new(),
        layers: Vec::new(),
    });
    let add = Command::AddFootage {
        id: item,
        name: "music".into(),
        parent: None,
        footage,
    };
    assert!(s.apply_in(add, None));
    let music = s.doc.project().peek_id();
    let (from, to) = (Time::from_seconds(1), Time::from_seconds(2));
    let add = Command::AddLayer {
        comp: COMP,
        id: music,
        index: 1,
        layer: Box::new(Layer::new("music", LayerKind::Footage { item }, from, to)),
    };
    assert!(s.apply_in(add, None));
    let layers = |b: &Bench| {
        let s = b.h.state().session.as_ref().expect("open");
        s.doc.project().comp(COMP).expect("there").clone()
    };
    b.select(&[music]);
    // One that needs a picture does not fit, and makes no layer.
    let state = b.h.state_mut();
    state.apply_effect(crate::effects::What::Effect("tint"), None);
    assert_eq!(layers(&b).order.len(), 3);
    let state = b.h.state_mut();
    state.apply_effect(crate::effects::What::Effect("sound_spectrum"), None);
    b.h.run_steps(3);
    let c = layers(&b);
    let made = c.order[1];
    assert_eq!((c.order.len(), c.order[2]), (4, music));
    let l = &c.layers[&made];
    assert_eq!((l.in_point, l.out_point), (from, to));
    assert!(l.props.get(&[props::EFFECTS.to_owned()]).is_none());
    assert!(b.effects(music).is_empty());
    let effect = b.effects(made)[0].clone();
    assert_eq!(effect.kind, "sound_spectrum");
    assert_eq!(b.value(made, effect.id, "sound"), Value::Layer(Some(music)));
    assert_eq!(b.value(made, effect.id, "blend"), Value::Enum(2));
    assert_eq!(b.selected(), [made]);
    // It is one step back.
    b.undo();
    assert_eq!(layers(&b).order.len(), 3);
}

/// The inks are in sections by what they colour, and only the first one is open.
#[test]
fn the_inks_of_a_range_are_together() {
    let Some(_turn) = gpu() else {
        return;
    };
    let mut b = Bench::new(two());
    b.select(&[BOX]);
    let at = mish_core::LayerRef {
        comp: COMP,
        layer: BOX,
    };
    let of = mish_effects::find("selective_color").expect("built in");
    let s = b.h.state_mut().session.as_mut().expect("open");
    let add = mish_core::Command::AddEffect {
        at,
        index: 0,
        effect: Effect::new(Id(900), of.id),
        props: of.props([100.0, 100.0]),
    };
    s.doc.apply(add).expect("added");
    b.h.state_mut().show_panel(Panel::EffectControls, true);
    b.h.run_steps(5);
    let watch = |b: &Bench, name: &str| {
        let name = trf("a11y-stopwatch", &[("name", tr(name).into())]);
        b.h.query_all_by_label(&name).count()
    };
    assert_eq!(watch(&b, "effect-selective_color-reds_cyan"), 1);
    assert_eq!(watch(&b, "effect-selective_color-blacks_cyan"), 0);
    let title = tr("effect-selective_color-section_blacks");
    let line = trf("a11y-expand", &[("name", title.into())]);
    b.h.get_by_label(&line).scroll_to_me();
    b.h.run_steps(20);
    b.h.get_by_label(&line).click();
    b.h.run_steps(5);
    assert_eq!(watch(&b, "effect-selective_color-blacks_cyan"), 1);
}

/// A grade has sections that open, and above them the histogram of what it makes.
#[test]
fn a_grade_shows_its_sections_and_what_it_makes() {
    let Some(_turn) = gpu() else {
        return;
    };
    let mut b = Bench::new(two());
    b.select(&[BOX]);
    let at = mish_core::LayerRef {
        comp: COMP,
        layer: BOX,
    };
    let of = mish_effects::find("grade").expect("built in");
    let id = Id(900);
    let s = b.h.state_mut().session.as_mut().expect("open");
    let add = mish_core::Command::AddEffect {
        at,
        index: 0,
        effect: Effect::new(id, of.id),
        props: of.props([100.0, 100.0]),
    };
    s.doc.apply(add).expect("added");
    b.h.state_mut().show_panel(Panel::EffectControls, true);
    b.h.run_steps(5);
    let watch = |b: &Bench, name: &str| {
        let name = trf("a11y-stopwatch", &[("name", tr(name).into())]);
        let all = b.h.query_all_by_label(&name);
        all.count()
    };
    assert_eq!(watch(&b, "effect-grade-exposure"), 1);
    assert_eq!(watch(&b, "effect-grade-vignette_size"), 0);
    let title = tr("effect-grade-section_vignette");
    let line = trf("a11y-expand", &[("name", title.into())]);
    b.h.get_by_label(&line).scroll_to_me();
    b.h.run_steps(20);
    b.h.get_by_label(&line).click();
    b.h.run_steps(5);
    assert_eq!(watch(&b, "effect-grade-vignette_size"), 1);
    let title = tr("effect-grade-section_wheels");
    let line = trf("a11y-expand", &[("name", title.into())]);
    b.h.get_by_label(&line).click();
    b.h.run_steps(5);
    // The wheel is there, not two numbers.
    let wheel = tr("effect-grade-shadow_wheel");
    let wheels = b.h.query_all_by_role_and_label(egui::Role::Button, wheel);
    assert_eq!(wheels.count(), 1);
    // The box has one colour, and after the grade another.
    let wanted = crate::histogram::Wanted {
        at,
        effect: id,
        after: true,
    };
    let counted = |b: &mut Bench| {
        for _ in 0..300 {
            b.h.run_steps(1);
            std::thread::sleep(std::time::Duration::from_millis(5));
            let v = b.h.state().viewer.as_ref().expect("a viewer");
            if !v.working() {
                break;
            }
        }
        let ctx = b.h.ctx.clone();
        crate::histogram::want(&ctx, wanted).expect("counted")
    };
    let before = counted(&mut b);
    assert!(before.is_one_tone(), "{before:?}");
    let s = b.h.state_mut().session.as_mut().expect("open");
    let darker = mish_core::Command::SetValue {
        at,
        path: Effect::prop(id, "exposure"),
        value: Value::Scalar(-2.0),
    };
    s.doc.apply(darker).expect("set");
    b.h.run_steps(3);
    let after = counted(&mut b);
    assert!(after.is_one_tone() && after != before);
}
