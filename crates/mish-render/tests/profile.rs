// SPDX-License-Identifier: GPL-3.0-only
//! The time of each layer and effect: every layer that draws is there once, under the layer of
//! the composition it belongs to, every effect under its layer, and measuring does not change
//! the picture.

mod common;

use common::{B, engine};
use mish_core::effect::Effect;
use mish_core::layer::{LayerKind, MatteMode, Switch, TrackMatte, props};
use mish_core::property::{PropGroup, Property};
use mish_core::{Command, Id, LayerRef, Time, Value};
use mish_render::{CancelToken, NoMedia, Profile, RenderSettings};

const RED: [f64; 4] = [1.0, 0.0, 0.0, 0.5];

fn profile(e: &mut mish_render::Engine, b: &B, comp: Id) -> Profile {
    let plan = mish_render::plan(b.p(), comp, Time::ZERO, &RenderSettings::default());
    let plan = plan.expect("plan");
    e.profile(&plan, &NoMedia, &CancelToken::new())
        .expect("profile")
}

#[test]
fn every_layer_that_draws_is_timed_once() {
    let Some(mut e) = engine() else { return };
    let mut b = B::new();
    let inner = b.comp(64, 64, [0.0; 3]);
    b.solid(inner, RED, 32, 32, [0.0, 0.0]);
    b.solid(inner, RED, 32, 32, [16.0, 16.0]);
    let comp = b.comp(128, 128, [0.1; 3]);
    let back = b.solid(comp, RED, 128, 128, [0.0, 0.0]).layer;
    let nested = b.layer(comp, LayerKind::Comp { item: inner }, [0.0, 0.0]);
    let open = b.layer(comp, LayerKind::Comp { item: inner }, [40.0, 40.0]);
    b.ap(Command::SetSwitch {
        at: open,
        switch: Switch::Collapse,
        on: true,
    });
    let matte = b.solid(comp, RED, 64, 64, [0.0, 0.0]);
    b.ap(Command::SetSwitch {
        at: matte,
        switch: Switch::Visible,
        on: false,
    });
    let cut = b.solid(comp, RED, 64, 64, [32.0, 0.0]);
    b.ap(Command::SetTrackMatte {
        at: cut,
        matte: Some(TrackMatte {
            layer: matte.layer,
            mode: MatteMode::Alpha,
        }),
    });
    let unseen = b.solid(comp, RED, 64, 64, [32.0, 0.0]);
    b.set(unseen, props::OPACITY, Value::Scalar(0.0));

    let (_, before) = common::render(&mut e, b.p(), comp, 0);
    let p = profile(&mut e, &b, comp);
    let layers: Vec<Id> = p.layers.iter().map(|l| l.layer).collect();
    assert_eq!(layers, [back, nested.layer, open.layer, cut.layer]);
    assert!(p.complete);
    assert!(p.total().as_nanos() > 0);
    // From nothing each time: the second one has as much to do.
    let blends = e.stats.blend_passes;
    let again = profile(&mut e, &b, comp);
    assert_eq!(again.layers.len(), 4);
    let each = e.stats.blend_passes - blends;
    assert!(each >= 6, "{each} passes");
    e.clear_cache();
    let (_, after) = common::render(&mut e, b.p(), comp, 0);
    assert_eq!(before, after);
}

#[test]
fn a_cancelled_profile_says_so() {
    let Some(mut e) = engine() else { return };
    let mut b = B::new();
    let comp = b.comp(64, 64, [0.0; 3]);
    b.solid(comp, RED, 32, 32, [0.0, 0.0]);
    let plan = mish_render::plan(b.p(), comp, Time::ZERO, &RenderSettings::default());
    let stop = CancelToken::new();
    stop.cancel();
    let got = e.profile(&plan.expect("plan"), &NoMedia, &stop);
    assert!(matches!(got, Err(mish_render::RenderError::Cancelled)));
}

#[test]
fn a_heavy_layer_is_found() {
    let Some(mut e) = engine() else { return };
    let mut b = B::new();
    let inner = b.comp(2048, 2048, [0.0; 3]);
    for _ in 0..24 {
        b.solid(inner, RED, 2048, 2048, [0.0, 0.0]);
    }
    let comp = b.comp(256, 256, [0.0; 3]);
    let light = b.solid(comp, RED, 32, 32, [0.0, 0.0]).layer;
    let heavy = b.layer(comp, LayerKind::Comp { item: inner }, [0.0, 0.0]);
    // The first one builds the pipelines.
    profile(&mut e, &b, comp);
    let all: Vec<Profile> = (0..3).map(|_| profile(&mut e, &b, comp)).collect();
    let p = Profile::median(&all);
    let of = |id| p.of(id).expect("timed").total();
    assert!(of(heavy.layer) > of(light), "{p:?}");
}

fn effect(b: &mut B, at: LayerRef, kind: &str, values: &[(&str, f64)]) -> Id {
    let id = b.p().peek_id();
    let index = b.p().comp(at.comp).expect("comp").layers[&at.layer]
        .effects
        .len();
    let mut props = PropGroup::default();
    for (name, v) in values {
        props.insert(&[(*name).to_owned()], Property::new(Value::Scalar(*v)));
    }
    b.ap(Command::AddEffect {
        at,
        index,
        effect: Effect::new(id, kind),
        props,
    });
    id
}

#[test]
fn every_effect_that_draws_is_timed_under_its_layer() {
    let Some(mut e) = engine() else { return };
    let mut b = B::new();
    let inner = b.comp(64, 64, [0.0; 3]);
    let deep = b.solid(inner, RED, 32, 32, [0.0, 0.0]);
    effect(&mut b, deep, "invert", &[]);
    let comp = b.comp(128, 128, [0.1; 3]);
    b.solid(comp, RED, 128, 128, [0.0, 0.0]);
    let nested = b.layer(comp, LayerKind::Comp { item: inner }, [0.0, 0.0]);
    let of_nested = effect(&mut b, nested, "invert", &[]);
    // Two of the same kind, with one between them that is off.
    let own = b.solid(comp, RED, 64, 64, [0.0, 0.0]);
    let first = effect(&mut b, own, "gaussian_blur", &[("radius", 8.0)]);
    let off = effect(&mut b, own, "invert", &[]);
    let mut quiet = Effect::new(off, "invert");
    quiet.enabled = false;
    b.ap(Command::SetEffect {
        at: own,
        effect: quiet,
    });
    let second = effect(&mut b, own, "gaussian_blur", &[("radius", 4.0)]);
    let over = b.solid(comp, RED, 128, 128, [0.0, 0.0]);
    b.ap(Command::SetSwitch {
        at: over,
        switch: Switch::Adjustment,
        on: true,
    });
    let of_all = effect(&mut b, over, "invert", &[]);
    // A matte has no time of its own, but its effects have.
    let matte = b.solid(comp, RED, 64, 64, [0.0, 0.0]);
    let of_matte = effect(&mut b, matte, "gaussian_blur", &[("radius", 4.0)]);
    b.ap(Command::SetSwitch {
        at: matte,
        switch: Switch::Visible,
        on: false,
    });
    let cut = b.solid(comp, RED, 64, 64, [32.0, 0.0]);
    b.ap(Command::SetTrackMatte {
        at: cut,
        matte: Some(TrackMatte {
            layer: matte.layer,
            mode: MatteMode::Alpha,
        }),
    });

    let (_, before) = common::render(&mut e, b.p(), comp, 0);
    let p = profile(&mut e, &b, comp);
    let effects: Vec<(Id, Id)> = p.effects.iter().map(|t| (t.layer, t.effect)).collect();
    let expected = [
        (nested.layer, of_nested),
        (own.layer, first),
        (own.layer, second),
        (over.layer, of_all),
        (matte.layer, of_matte),
    ];
    assert_eq!(effects, expected);
    // They are a part of the layer they are drawn with.
    for (holder, layer) in [
        (nested.layer, nested.layer),
        (own.layer, own.layer),
        (over.layer, over.layer),
        (cut.layer, matte.layer),
    ] {
        let all = p.effects.iter().filter(|t| t.layer == layer);
        let sum: std::time::Duration = all.map(|t| t.total()).sum();
        assert!(sum <= p.of(holder).expect("timed").total(), "{p:?}");
    }
    e.clear_cache();
    let (_, after) = common::render(&mut e, b.p(), comp, 0);
    assert_eq!(before, after);
}

#[test]
fn a_heavy_effect_is_found() {
    let Some(mut e) = engine() else { return };
    let mut b = B::new();
    let comp = b.comp(2048, 2048, [0.0; 3]);
    let at = b.solid(comp, RED, 2048, 2048, [0.0, 0.0]);
    let light = effect(&mut b, at, "invert", &[]);
    let heavy = effect(&mut b, at, "fractal_noise", &[("complexity", 10.0)]);
    let last = effect(&mut b, at, "invert", &[]);
    profile(&mut e, &b, comp);
    let all: Vec<Profile> = (0..5).map(|_| profile(&mut e, &b, comp)).collect();
    let p = Profile::median(&all);
    let of = |id| p.of_effect(at.layer, id).expect("timed").total();
    assert!(of(heavy) > of(light) && of(heavy) > of(last), "{p:?}");
}
