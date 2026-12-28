// SPDX-License-Identifier: GPL-3.0-only
//! Keyframes on the timeline: selected in a rectangle, stuck to with Shift, stretched with Alt,
//! copied with the primary key, and what the menu does with them.

use super::ui_tests::{COMP, World, aim, at, busy_world, drag, harness, key_at, layer, lock};
use super::ui_tests::{opacity, world};
use super::*;
use egui::{Event, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use mish_core::Keyframe;
use mish_core::layer::Marker;
use mish_core::property::{Ease, Interp};
use mish_core::value::Value;

const FR: FrameRate = FrameRate::FPS_25;
/// The row of opacity under an open layer.
const OPACITY: usize = 5;

fn scale() -> Vec<String> {
    path(&[props::TRANSFORM, props::SCALE])
}

fn set(w: &mut World, id: u64, path: &[String], keys: &[(i64, f64)]) {
    for (f, v) in keys {
        let l = &w.doc.project().comp(COMP).expect("comp").layers[&Id(id)];
        let prop = l.props.get(path).expect("a property");
        let dims = prop.temporal_dims();
        let n = prop.value.components().len();
        let value = Value::from_components(prop.kind, &vec![*v; n]).expect("a value");
        let key = Keyframe::linear(FR.frame_to_time(*f), value, dims);
        let (at, path) = (at(id), path.to_vec());
        w.doc.apply(Command::SetKey { at, path, key }).expect("key");
    }
}

/// One open layer with keyframes on its opacity.
fn one(keys: &[(i64, f64)]) -> World {
    let mut w = world(1);
    set(&mut w, 1, &opacity(), keys);
    w.st.expanded.insert(Id(1));
    w
}

fn frames_of(w: &World, id: u64, path: &[String]) -> Vec<i64> {
    let l = &w.doc.project().comp(COMP).expect("comp").layers[&Id(id)];
    let keys = l.props.get(path).expect("a property").keys.iter();
    keys.map(|k| FR.time_to_frame(comp_time(l, k.time)))
        .collect()
}

fn frames(h: &Harness<'_, World>) -> Vec<i64> {
    frames_of(h.state(), 1, &opacity())
}

/// The selected keyframes: layer and frame.
fn picked(w: &World) -> Vec<(u64, i64)> {
    let keys = w.st.keys.iter();
    keys.map(|k| (k.layer.0, FR.time_to_frame(k.time)))
        .collect()
}

fn hold(h: &mut Harness<'_, World>, m: Modifiers) {
    h.event(Event::ModifiersChanged(m));
    h.step();
}

fn drag_with(h: &mut Harness<'_, World>, m: Modifiers, from: egui::Pos2, to: egui::Pos2) {
    hold(h, m);
    drag(h, from, to);
    hold(h, Modifiers::NONE);
}

fn undo_steps(w: &World) -> usize {
    w.doc.undo_labels().count()
}

/// Layers 1 and 2 are open, 3 is closed, 4 is locked.
fn many() -> World {
    let mut w = world(4);
    for id in 1..=4 {
        set(
            &mut w,
            id,
            &opacity(),
            &[(10, 0.0), (20, 50.0), (60, 100.0)],
        );
    }
    w.st.expanded.insert(Id(1));
    w.st.expanded.insert(Id(2));
    lock(&mut w, 4);
    w
}

#[test]
fn a_rectangle_selects_keyframes() {
    let mut h = harness(many());
    h.run_steps(2);
    // Each open layer has a row and five for its properties; the closed ones come after.
    let (first, second, locked) = (OPACITY, 6 + OPACITY, 13);
    let from = aim(h.state(), 6.0, first) - Vec2::new(0.0, 8.0);
    let to = aim(h.state(), 24.0, first) + Vec2::new(0.0, 8.0);
    drag(&mut h, from, to);
    assert_eq!(picked(h.state()), [(1, 10), (1, 20)]);

    // From the lower right to the upper left, over what is closed and what is locked.
    let from = aim(h.state(), 24.0, 14);
    let to = aim(h.state(), 14.0, second);
    drag(&mut h, from, to);
    assert_eq!(picked(h.state()), [(2, 20), (3, 20)], "not the locked one");

    // With Shift they are added. A rectangle that touches the edge of one has it.
    let from = aim(h.state(), 70.0, locked) + Vec2::new(0.0, 6.0);
    let to = aim(h.state(), 60.0, locked) + Vec2::new(4.0, -4.0);
    drag_with(&mut h, Modifiers::SHIFT, from, to);
    assert_eq!(
        picked(h.state()),
        [(2, 20), (3, 20)],
        "nothing there is free"
    );
    let to = aim(h.state(), 60.0, second) + Vec2::new(4.0, 0.0);
    let from = aim(h.state(), 70.0, second);
    drag_with(&mut h, Modifiers::SHIFT, from, to);
    assert_eq!(picked(h.state()), [(2, 20), (2, 60), (3, 20)]);

    // Escape gives back what was selected before.
    let (from, to) = (aim(h.state(), 6.0, first), aim(h.state(), 70.0, first));
    h.hover_at(from);
    h.step();
    h.drag_at(from);
    h.step();
    h.hover_at(to);
    h.run_steps(2);
    assert_eq!(picked(h.state()), [(1, 10), (1, 20), (1, 60)]);
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    h.drop_at(to);
    h.run_steps(2);
    assert_eq!(picked(h.state()), [(2, 20), (2, 60), (3, 20)]);

    // A click beside them selects none, and nothing was changed by all of this.
    let beside = aim(h.state(), 40.0, first);
    h.hover_at(beside);
    h.drag_at(beside);
    h.drop_at(beside);
    h.run_steps(2);
    assert_eq!(picked(h.state()), []);
    assert_eq!(undo_steps(h.state()), undo_steps(&many()));
}

/// The list goes along with a rectangle that is taken below it.
#[test]
fn a_rectangle_reaches_what_is_out_of_view() {
    let mut w = world(40);
    for id in 1..=40 {
        set(&mut w, id, &opacity(), &[(80, 0.0)]);
    }
    let mut h = harness(w);
    h.run_steps(2);
    let from = aim(h.state(), 70.0, 1);
    let below = pos2(aim(h.state(), 90.0, 0).x, h.state().area.bottom() - 2.0);
    h.hover_at(from);
    h.step();
    h.drag_at(from);
    h.step();
    for _ in 0..200 {
        h.hover_at(below);
        h.step();
    }
    h.drop_at(below);
    h.run_steps(2);
    assert_eq!(h.state().st.keys.len(), 39, "all but the first");
}

#[test]
fn with_shift_the_playhead_sticks_to_keyframes() {
    let mut h = harness(many());
    h.run_steps(2);
    let near = f64::from(9.0 / h.state().st.px_per_frame);
    assert!(near > 1.0, "or there is nothing to see");
    let on_ruler = |h: &Harness<'_, World>, f: f64| {
        let w = h.state();
        pos2(aim(w, f, 0).x, w.area.top() + 10.0)
    };
    let (from, to) = (on_ruler(&h, 40.0), on_ruler(&h, 60.0 - near));
    drag(&mut h, from, to);
    assert_ne!(h.state().frame, 60, "on its own it goes where it is put");
    drag_with(&mut h, Modifiers::SHIFT, from, to);
    assert_eq!(h.state().frame, 60);
    // Far from everything it is where the pointer is.
    let to = on_ruler(&h, 35.0);
    drag_with(&mut h, Modifiers::SHIFT, from, to);
    assert_eq!(h.state().frame, 35);
    // A keyframe out of view does not hold it.
    h.state_mut().st.expanded.clear();
    h.state_mut().st.search = "nothing has this name".into();
    h.run_steps(2);
    let to = on_ruler(&h, 60.0 - near);
    drag_with(&mut h, Modifiers::SHIFT, from, to);
    assert_ne!(h.state().frame, 60);
}

#[test]
fn with_shift_a_keyframe_sticks_to_others() {
    let mut w = one(&[(10, 0.0), (30, 100.0)]);
    set(&mut w, 1, &scale(), &[(50, 100.0)]);
    let markers = vec![Marker {
        time: FR.frame_to_time(80),
        duration: Time::ZERO,
        comment: String::new(),
        label: 0,
    }];
    let comp = COMP;
    let mark = Command::SetCompMarkers { comp, markers };
    w.doc.apply(mark).expect("marker");
    w.frame = 65;
    let mut h = harness(w);
    h.run_steps(2);
    let near = f64::from(9.0 / h.state().st.px_per_frame);
    let mut at = 30.0;
    // One of another property, the playhead, a marker, another one of its own.
    for (to, all) in [(50, [10, 50]), (65, [10, 65]), (80, [10, 80])] {
        let from = aim(h.state(), at, OPACITY);
        let there = aim(h.state(), f64::from(to) + near, OPACITY);
        drag(&mut h, from, there);
        assert_ne!(frames(&h)[1], i64::from(to), "without Shift");
        h.state_mut().doc.undo();
        h.state_mut().st.keys.clear();
        h.step();
        drag_with(&mut h, Modifiers::SHIFT, from, there);
        assert_eq!(frames(&h), all);
        at = f64::from(to);
        // It was grabbed with Shift: it is selected, and by a click elsewhere no more.
        assert_eq!(picked(h.state()), [(1, i64::from(to))]);
        h.state_mut().st.keys.clear();
    }
}

#[test]
fn with_alt_keyframes_keep_their_proportions() {
    let all = [(10, 0.0), (20, 50.0), (50, 100.0)];
    let mut w = one(&all);
    set(&mut w, 1, &scale(), &[(30, 100.0)]);
    w.st.keys = [10, 20, 50].map(key_at).into();
    w.st.keys.insert(KeyRef {
        path: scale(),
        ..key_at(30)
    });
    let before = undo_steps(&w);
    let mut h = harness(w);
    h.run_steps(2);
    let pull = |h: &mut Harness<'_, World>, from: f64, to: f64| {
        let (from, to) = (aim(h.state(), from, OPACITY), aim(h.state(), to, OPACITY));
        drag_with(h, Modifiers::ALT, from, to);
    };
    // Twice as long, from the first one.
    pull(&mut h, 50.0, 90.0);
    assert_eq!(frames(&h), [10, 30, 90]);
    assert_eq!(frames_of(h.state(), 1, &scale()), [50]);
    assert_eq!(undo_steps(h.state()), before + 1, "one step");
    assert_eq!(
        picked(h.state()),
        [(1, 10), (1, 30), (1, 90), (1, 50)],
        "they stay selected"
    );
    // The first one pulled: the last one stays.
    pull(&mut h, 10.0, 50.0);
    assert_eq!(frames(&h), [50, 60, 90]);
    // Pulled past the other end they come as close as they can, and stay in order.
    pull(&mut h, 90.0, 0.0);
    assert_eq!(frames(&h), [50, 51, 54]);
    // Not out of the composition of 100 frames, however far the pointer goes.
    pull(&mut h, 54.0, 300.0);
    let there = frames(&h);
    assert_eq!((there[0], there[2]), (50, 99));
    // Undone, everything is where it was.
    for _ in 0..4 {
        h.state_mut().doc.undo();
    }
    assert_eq!(frames(&h), [10, 20, 50]);
}

/// Twice as long means half as fast: the curve has the same shape.
#[test]
fn stretched_keyframes_keep_the_shape_of_their_motion() {
    let mut w = one(&[(10, 0.0), (30, 100.0), (50, 20.0)]);
    let keys = [(10, 40.0), (30, -30.0), (50, 90.0)];
    for (f, speed) in keys {
        let l = layer_of(&w, 1);
        let prop = l.props.get(&opacity()).expect("opacity");
        let mut key = prop.keys[prop.key_at(FR.frame_to_time(f)).expect("key")].clone();
        (key.in_interp, key.out_interp) = (Interp::Bezier, Interp::Bezier);
        key.in_ease = vec![Ease::new(speed, 0.4)];
        key.out_ease = vec![Ease::new(speed, 0.6)];
        let (at, path) = (at(1), opacity());
        w.doc.apply(Command::SetKey { at, path, key }).expect("key");
    }
    let value = |w: &World, f: i64| {
        let l = layer_of(w, 1);
        let prop = l.props.get(&opacity()).expect("opacity");
        mish_anim::scalar_at(prop, FR.frame_to_time(f))
    };
    let was: Vec<f64> = (10..=50).map(|f| value(&w, f)).collect();
    w.st.keys = [10, 30, 50].map(key_at).into();
    let mut h = harness(w);
    h.run_steps(2);
    let (from, to) = (aim(h.state(), 50.0, OPACITY), aim(h.state(), 90.0, OPACITY));
    drag_with(&mut h, Modifiers::ALT, from, to);
    assert_eq!(frames(&h), [10, 50, 90]);
    for (n, was) in was.into_iter().enumerate() {
        let is = value(h.state(), 10 + 2 * n as i64);
        assert!((is - was).abs() < 1e-6, "{n}: {was} became {is}");
    }
}

fn layer_of(w: &World, id: u64) -> Layer {
    w.doc.project().comp(COMP).expect("comp").layers[&Id(id)].clone()
}

#[test]
fn with_the_primary_key_a_copy_goes() {
    let mut w = one(&[(10, 0.0), (20, 100.0)]);
    w.st.keys = [10, 20].map(key_at).into();
    let before = undo_steps(&w);
    let mut h = harness(w);
    h.run_steps(2);
    let (from, to) = (aim(h.state(), 20.0, OPACITY), aim(h.state(), 60.0, OPACITY));
    drag_with(&mut h, Modifiers::COMMAND, from, to);
    assert_eq!(frames(&h), [10, 20, 50, 60]);
    assert_eq!(picked(h.state()), [(1, 50), (1, 60)], "the copies");
    assert_eq!(undo_steps(h.state()), before + 1);

    // Let go of the key on the way, and they move after all.
    let to = aim(h.state(), 80.0, OPACITY);
    let from = aim(h.state(), 60.0, OPACITY);
    hold(&mut h, Modifiers::COMMAND);
    h.hover_at(from);
    h.step();
    h.drag_at(from);
    h.step();
    h.hover_at(to);
    h.run_steps(2);
    assert_eq!(frames(&h), [10, 20, 50, 60, 70, 80]);
    hold(&mut h, Modifiers::NONE);
    h.step();
    assert_eq!(frames(&h), [10, 20, 70, 80]);
    h.drop_at(to);
    h.run_steps(2);
    assert_eq!(picked(h.state()), [(1, 70), (1, 80)]);
    assert_eq!(undo_steps(h.state()), before + 2);
}

fn done(w: &mut World, how: Assist) -> bool {
    let comp = w.doc.project().comp(COMP).expect("comp").clone();
    let command = assist(COMP, &comp, &mut w.st, how);
    let there = command.is_some();
    if let Some(c) = command {
        w.doc.apply(c).expect("it can be done");
    }
    there
}

fn select_all(w: &mut World, ids: &[u64]) {
    for id in ids {
        for f in frames_of(w, *id, &opacity()) {
            let layer = Id(*id);
            w.st.keys.insert(KeyRef { layer, ..key_at(f) });
        }
    }
}

#[test]
fn keyframes_go_backwards_and_back_again() {
    let values = |w: &World, id: u64, range: std::ops::RangeInclusive<i64>| -> Vec<f64> {
        let l = layer_of(w, id);
        let prop = l.props.get(&opacity()).expect("opacity").clone();
        range
            .map(|f| mish_anim::scalar_at(&prop, FR.frame_to_time(f)))
            .collect()
    };
    let near = |a: &[f64], b: &[f64]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-6);
    let world_of = || {
        let mut w = world(3);
        set(&mut w, 1, &opacity(), &[(10, 0.0), (20, 80.0), (40, 30.0)]);
        set(&mut w, 2, &opacity(), &[(15, 10.0), (30, 90.0)]);
        set(&mut w, 3, &opacity(), &[(0, 10.0), (90, 90.0)]);
        lock(&mut w, 3);
        // Smooth ones follow their neighbours, which are others afterwards.
        select_all(&mut w, &[1, 2, 3]);
        let comp = w.doc.project().comp(COMP).expect("comp").clone();
        let smooth = interpolation_command(COMP, &comp, &w.st.keys, Interpolation::Auto);
        let smooth = smooth.expect("those of the locked layer do not hold it up");
        w.doc.apply(smooth).expect("smooth");
        w
    };
    let mut w = world_of();
    let was = [1, 2].map(|id| values(&w, id, 10..=40));
    assert!(done(&mut w, Assist::Reverse));
    assert_eq!(frames_of(&w, 1, &opacity()), [10, 30, 40]);
    assert_eq!(frames_of(&w, 2, &opacity()), [20, 35]);
    assert_eq!(frames_of(&w, 3, &opacity()), [0, 90], "locked");
    for (id, was) in (1..).zip(&was) {
        let mut is = values(&w, id, 10..=40);
        is.reverse();
        assert!(near(&is, was), "layer {id}: {was:?} became {is:?}");
    }
    assert_eq!(w.st.keys.len(), 7);
    // Twice is as it was.
    assert!(done(&mut w, Assist::Reverse));
    assert!(near(&values(&w, 1, 10..=40), &was[0]));

    let mut w = world_of();
    assert!(done(&mut w, Assist::Back));
    assert_eq!(frames_of(&w, 1, &opacity()), [10, 20, 40, 60, 70]);
    assert_eq!(frames_of(&w, 2, &opacity()), [15, 30, 50, 65]);
    for (id, was) in (1..).zip(&was) {
        assert!(near(&values(&w, id, 10..=40), was), "layer {id}, there");
        let mut is = values(&w, id, 40..=70);
        is.reverse();
        assert!(near(&is, was), "layer {id}, back: {was:?}, {is:?}");
    }
    // One keyframe has no way to go.
    let mut w = one(&[(10, 0.0)]);
    select_all(&mut w, &[1]);
    assert!(!done(&mut w, Assist::Reverse) && !done(&mut w, Assist::Back));
}

#[test]
fn keyframes_are_spaced_and_staggered() {
    let mut w = many();
    set(&mut w, 1, &opacity(), &[(13, 5.0)]);
    set(&mut w, 1, &scale(), &[(10, 5.0), (20, 6.0)]);
    select_all(&mut w, &[1, 2, 4]);
    assert!(done(&mut w, Assist::Even));
    assert_eq!(frames_of(&w, 1, &opacity()), [10, 27, 43, 60]);
    assert_eq!(frames_of(&w, 2, &opacity()), [10, 35, 60]);
    assert_eq!(frames_of(&w, 4, &opacity()), [10, 20, 60], "locked");
    assert!(!done(&mut w, Assist::Even), "they are so already");

    let mut w = many();
    select_all(&mut w, &[1, 2, 3, 4]);
    for _ in 0..3 {
        assert!(done(&mut w, Assist::Stagger(1)));
    }
    assert_eq!(frames_of(&w, 1, &opacity()), [10, 20, 60]);
    assert_eq!(frames_of(&w, 2, &opacity()), [13, 23, 63]);
    assert_eq!(frames_of(&w, 3, &opacity()), [16, 26, 66]);
    assert_eq!(frames_of(&w, 4, &opacity()), [10, 20, 60]);
    // Up to the end of the composition, all of them or none.
    while done(&mut w, Assist::Stagger(1)) {}
    assert_eq!(frames_of(&w, 2, &opacity()), [29, 39, 79]);
    assert_eq!(frames_of(&w, 3, &opacity()), [48, 58, 98]);
    // And back, past where they began.
    for _ in 0..20 {
        assert!(done(&mut w, Assist::Stagger(-1)));
    }
    assert_eq!(frames_of(&w, 3, &opacity()), [8, 18, 58]);

    // In one layer the properties take turns, in the order of the rows.
    let mut w = one(&[(10, 0.0), (20, 1.0)]);
    set(&mut w, 1, &scale(), &[(10, 5.0), (20, 6.0)]);
    select_all(&mut w, &[1]);
    assert!(!done(&mut w, Assist::Stagger(1)), "there is one only");
    select_more(&layers(&w), &mut w.st, More::All);
    for f in [10, 20] {
        let path = scale();
        w.st.keys.insert(KeyRef { path, ..key_at(f) });
    }
    assert!(done(&mut w, Assist::Stagger(1)));
    assert_eq!(frames_of(&w, 1, &scale()), [10, 20]);
    assert_eq!(frames_of(&w, 1, &opacity()), [11, 21]);
}

fn layers(w: &World) -> Comp {
    w.doc.project().comp(COMP).expect("comp").clone()
}

#[test]
fn more_keyframes_are_selected_from_those_that_are() {
    let mut w = one(&[(10, 0.0), (20, 50.0), (30, 0.0), (40, 100.0)]);
    set(&mut w, 1, &scale(), &[(10, 5.0)]);
    let c = layers(&w);
    for (what, there) in [
        (More::All, vec![10, 20, 30, 40]),
        (More::Before, vec![10, 20, 30]),
        (More::After, vec![30, 40]),
        (More::Equal, vec![10, 30]),
    ] {
        w.st.keys = [key_at(30)].into();
        select_more(&c, &mut w.st, what);
        let is: Vec<i64> = picked(&w).into_iter().map(|(_, f)| f).collect();
        assert_eq!(is, there, "{what:?}");
    }
    // A double click on the name takes all of them.
    w.st.keys.clear();
    let mut h = harness(w);
    h.run_steps(2);
    // Where the names of properties begin, one step in.
    let row = aim(h.state(), 0.0, OPACITY).y;
    let name = pos2(h.state().area.left() + items::inset(1) + 10.0, row);
    for _ in 0..2 {
        h.hover_at(name);
        h.drag_at(name);
        h.drop_at(name);
        h.step();
    }
    h.run_steps(2);
    assert_eq!(h.state().st.keys.len(), 4);
}

#[test]
fn the_steps_of_a_row_go_to_keyframes_and_set_them() {
    let mut w = one(&[(10, 0.0), (50, 100.0)]);
    w.frame = 30;
    let mut h = harness(w);
    h.run_steps(2);
    let press = |h: &mut Harness<'_, World>, label: &str| {
        h.get_by_label(label).click();
        h.run_steps(3);
    };
    press(&mut h, "Previous keyframe of Opacity");
    assert_eq!(h.state().frame, 10);
    press(&mut h, "Next keyframe of Opacity");
    assert_eq!(h.state().frame, 50);
    h.state_mut().frame = 30;
    h.run_steps(2);
    press(&mut h, "Opacity keyframe here");
    assert_eq!(frames(&h), [10, 30, 50]);
    let l = layer(&h, 1);
    let there = &l.props.get(&opacity()).expect("opacity").keys[1];
    assert_eq!(there.value, Value::Scalar(50.0), "what it was there");
    h.state_mut().st.keys = [key_at(30)].into();
    press(&mut h, "Opacity keyframe here");
    assert_eq!(frames(&h), [10, 50]);
    assert_eq!(picked(h.state()), [], "one that is gone is not selected");
    // Without the last one it keeps the value.
    for f in [10, 50] {
        h.state_mut().frame = f;
        h.run_steps(2);
        press(&mut h, "Opacity keyframe here");
    }
    let l = layer(&h, 1);
    let prop = l.props.get(&opacity()).expect("opacity");
    assert!(prop.keys.is_empty());
    assert_eq!(prop.value, Value::Scalar(100.0));
}

/// The key for a keyframe here is about the selected properties, or what moves on the selected
/// layers: all of it gets one, and only then all of it loses it.
#[test]
fn a_keyframe_here_is_for_all_that_is_selected() {
    let mut w = busy_world();
    w.st.selected = [Id(1), Id(2), Id(5)].into();
    let c = layers(&w);
    let places = key_places(&c, &w.st);
    assert_eq!(places, [(Id(1), opacity()), (Id(2), opacity())]);
    let press = |w: &mut World| {
        let c = layers(w);
        let command = key_here(COMP, &c, &mut w.st, &places, 20).expect("a change");
        w.doc.apply(command).expect("keys");
        [1, 2].map(|id| frames_of(w, id, &opacity()))
    };
    assert_eq!(press(&mut w), [vec![5, 20, 45], vec![0, 1, 20, 60]]);
    assert_eq!(press(&mut w), [vec![5, 45], vec![0, 1, 60]]);
    // What is chosen by name goes first, and may be still.
    w.st.props = [(Id(1), scale()), (Id(5), scale())].into();
    let c = layers(&w);
    assert_eq!(
        key_places(&c, &w.st),
        [(Id(1), scale())],
        "not the locked one"
    );
}

/// In, out and stretch in percent of a layer.
fn lasts(w: &World, id: u64) -> (i64, i64, f64) {
    let l = layer_of(w, id);
    let s = l.stretch;
    let percent = f64::from(s.num) / f64::from(s.den) * 100.0;
    (
        FR.time_to_frame(l.in_point),
        FR.time_to_frame(l.out_point),
        percent.round(),
    )
}

/// Pull an end of the bar in `row` from one frame to another, with Alt.
fn pull_end(h: &mut Harness<'_, World>, row: usize, from: f64, to: f64) {
    let ppf = f64::from(h.state().st.px_per_frame);
    // Just inside the end that is there.
    let inside = 2.0 / ppf * if from == 0.0 { 1.0 } else { -1.0 };
    let (from, to) = (
        aim(h.state(), from + inside, row),
        aim(h.state(), to + inside, row),
    );
    drag_with(h, Modifiers::ALT, from, to);
}

#[test]
fn with_alt_the_end_of_a_layer_stretches_it_with_its_keyframes() {
    let mut h = harness(one(&[(0, 0.0), (10, 50.0), (40, 100.0)]));
    h.run_steps(2);
    let before = undo_steps(h.state());
    // From 50 frames to 75: everything takes half as long again.
    pull_end(&mut h, 0, 50.0, 75.0);
    assert_eq!(lasts(h.state(), 1), (0, 75, 150.0));
    assert_eq!(frames(&h), [0, 15, 60]);
    assert_eq!(undo_steps(h.state()), before + 1, "one step");
    // The other end: the out point stays, and what it had already counts.
    pull_end(&mut h, 0, 0.0, 25.0);
    assert_eq!(lasts(h.state(), 1), (25, 75, 100.0));
    assert_eq!(frames(&h), [25, 35, 65]);
    // Not out of the composition, and a frame at least.
    pull_end(&mut h, 0, 75.0, 300.0);
    assert_eq!(lasts(h.state(), 1), (25, 100, 150.0));
    pull_end(&mut h, 0, 100.0, -50.0);
    let (from, to, _) = lasts(h.state(), 1);
    assert_eq!(from, 25);
    assert!((26..30).contains(&to), "{to}");
    for _ in 0..4 {
        h.state_mut().doc.undo();
    }
    assert_eq!(lasts(h.state(), 1), (0, 50, 100.0));
    assert_eq!(frames(&h), [0, 10, 40]);
}

#[test]
fn alt_let_go_in_a_drag_trims_instead() {
    let mut h = harness(one(&[(10, 0.0), (40, 100.0)]));
    h.run_steps(2);
    let before = undo_steps(h.state());
    let ppf = f64::from(h.state().st.px_per_frame);
    let from = aim(h.state(), 50.0 - 2.0 / ppf, 0);
    let to = aim(h.state(), 75.0 - 2.0 / ppf, 0);
    hold(&mut h, Modifiers::ALT);
    h.hover_at(from);
    h.step();
    h.drag_at(from);
    h.step();
    for part in [0.5, 1.0] {
        h.hover_at(from + (to - from) * part);
        h.step();
    }
    h.step();
    assert_eq!(lasts(h.state(), 1), (0, 75, 150.0));
    assert_eq!(frames(&h), [15, 60]);
    hold(&mut h, Modifiers::NONE);
    h.step();
    assert_eq!(lasts(h.state(), 1), (0, 75, 100.0));
    assert_eq!(frames(&h), [10, 40]);
    h.drop_at(to);
    h.step();
    assert_eq!(undo_steps(h.state()), before + 1, "one step");
}

#[test]
fn selected_layers_are_stretched_in_the_same_proportion() {
    let mut w = many();
    w.st.expanded.clear();
    w.st.selected = [Id(1), Id(2), Id(4)].into();
    w.doc
        .apply(Command::SetTiming {
            at: at(2),
            in_point: FR.frame_to_time(10),
            out_point: FR.frame_to_time(30),
            start_time: Time::ZERO,
            stretch: mish_core::layer::Stretch::REVERSED,
        })
        .expect("timing");
    let mut h = harness(w);
    h.run_steps(2);
    pull_end(&mut h, 0, 50.0, 75.0);
    assert_eq!(lasts(h.state(), 1), (0, 75, 150.0));
    assert_eq!(lasts(h.state(), 2), (10, 40, -150.0), "it plays backwards");
    assert_eq!(lasts(h.state(), 3), (0, 50, 100.0), "not selected");
    assert_eq!(lasts(h.state(), 4), (0, 50, 100.0), "locked");
}
