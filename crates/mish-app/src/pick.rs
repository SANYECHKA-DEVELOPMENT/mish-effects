// SPDX-License-Identifier: GPL-3.0-only
//! Taking a colour from the picture: a button beside a colour, and then a click in the viewer.
//!
//! A colour for an effect is taken from what the effect gets: until the click the picture is
//! shown without it and those after it. A green screen can be shown to a key that has already
//! taken it away.
//!
//! The objects of a rendered picture are chosen in the same way, but there every click adds one or
//! takes it out again, until the button or Escape ends it. Meanwhile each has a colour.

use crate::handles::{Affine2, source_rect};
use crate::i18n::tr;
use crate::icons::Icon;
use crate::widgets;
use egui::{Context, Ui};
use mish_anim::time::{layer_time, source_seconds};
use mish_anim::transform::world_matrix;
use mish_core::effect::Effect;
use mish_core::project::Project;
use mish_core::property::Property;
use mish_core::value::Value;
use mish_core::{Command, Comp, Id, LayerRef, Time};

/// What waits for a click in the picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pick {
    /// The button.
    owner: egui::Id,
    at: LayerRef,
    effect: Option<Id>,
    /// Not a colour is wanted, but objects.
    pub objects: bool,
    /// Where the click was, until the colour there is known.
    pub clicked: Option<[i64; 2]>,
    /// When the button was last drawn. Without it nobody waits any more.
    seen: u64,
}

/// The button and its new colour.
type Found = (egui::Id, [f64; 3]);

fn slot() -> egui::Id {
    egui::Id::unique("mish-pick")
}

fn found() -> egui::Id {
    egui::Id::unique("mish-picked")
}

/// What waits for a click, if something does.
pub fn now(ctx: &Context) -> Option<Pick> {
    let p: Pick = ctx.data(|d| d.get_temp::<Option<Pick>>(slot()))??;
    (ctx.cumulative_pass_nr() <= p.seen + 2).then_some(p)
}

fn set(ctx: &Context, p: Pick) {
    ctx.data_mut(|d| d.insert_temp(slot(), Some(p)));
}

pub fn cancel(ctx: &Context) {
    ctx.data_mut(|d| d.insert_temp(slot(), None::<Pick>));
}

impl Pick {
    /// The project whose picture the colour is taken from, and a number for it that no project
    /// has as its revision.
    pub fn project(&self, p: &Project, revision: u64) -> (Project, u64) {
        let mut p = p.clone();
        let own = self.effect.map_or(0, |e| e.0 & 0x7f_ffff);
        let layer = p.comp(self.at.comp);
        let layer = layer.and_then(|c| c.layers.get(&self.at.layer));
        let all: Vec<_> = layer.map_or(Vec::new(), |l| l.effects.iter().cloned().collect());
        let from = all.iter().position(|e| Some(e.id) == self.effect);
        let mut skip = from.unwrap_or(usize::MAX);
        if self.objects
            && let Some(id) = self.effect
        {
            skip = skip.saturating_add(1);
            let _ = Command::SetProperty {
                at: self.at,
                path: Effect::prop(id, "view"),
                prop: Property::new(Value::Enum(mish_effects::COLOURS)),
            }
            .apply(&mut p);
        }
        for mut effect in all.into_iter().skip(skip) {
            effect.enabled = false;
            // Of an effect that is there this cannot fail.
            let _ = Command::SetEffect {
                at: self.at,
                effect,
            }
            .apply(&mut p);
        }
        (p, 1 << 63 | own << 40 | revision & 0xff_ffff_ffff)
    }

    /// Look for the object under a point of the composition, which is drawn as `drawn`.
    pub fn look(&self, ctx: &Context, p: &Project, drawn: &Comp, t: Time, at: [f64; 2]) {
        let look = || {
            let own = drawn.layers.get(&self.at.layer)?;
            let tau = layer_time(own, t);
            let value = |name| {
                let path = Effect::prop(self.effect?, name);
                Some(mish_anim::eval::value_at(own.props.get(&path)?, tau))
            };
            let Some(Value::Layer(other)) = value("layer") else {
                return None;
            };
            let Some(Value::Text(set)) = value("group") else {
                return None;
            };
            let back = Affine2::of(&world_matrix(drawn, self.at.layer, t)).inverse()?;
            let [x, y] = back.apply(at);
            let [l, t0, r, b] = source_rect(p, drawn, own, tau)?;
            let part = [(x - l) / (r - l), (y - t0) / (b - t0)];
            if !part.iter().all(|v| (0.0..1.0).contains(v)) {
                return None;
            }
            let from = crate::objects::layer(drawn, self.at.layer, other)?;
            let seconds = source_seconds(from, t);
            crate::objects::click(ctx, p, from, seconds, &set, part);
            Some(())
        };
        // Beside the layer there is nothing to choose.
        let _ = look();
    }

    pub fn click(mut self, ctx: &Context, at: [i64; 2]) {
        self.clicked = Some(at);
        set(ctx, self);
    }

    /// The colour under the click, as a screen shows it.
    pub fn give(self, ctx: &Context, color: [f64; 3]) {
        cancel(ctx);
        ctx.data_mut(|d| d.insert_temp(found(), Some((self.owner, color))));
        ctx.request_repaint();
    }
}

/// The button beside the colour at `path`: a click waits for one in the picture, or no longer.
/// Gives the colour that was taken.
pub fn button(ui: &mut Ui, owner: egui::Id, at: LayerRef, path: &[String]) -> Option<[f64; 3]> {
    waits(ui, owner, at, path, false);
    let ctx = ui.ctx().clone();
    let (to, color) = ctx.data(|d| d.get_temp::<Option<Found>>(found()))??;
    if to != owner {
        return None;
    }
    ctx.data_mut(|d| d.insert_temp(found(), None::<Found>));
    Some(color)
}

/// The button beside the names of objects. Gives the one that was clicked.
pub fn objects_button(
    ui: &mut Ui,
    owner: egui::Id,
    at: LayerRef,
    path: &[String],
) -> Option<String> {
    let waits = waits(ui, owner, at, path, true);
    crate::objects::clicked(ui.ctx()).filter(|_| waits)
}

/// The button itself. True while it is the one that waits.
fn waits(ui: &mut Ui, owner: egui::Id, at: LayerRef, path: &[String], objects: bool) -> bool {
    let ctx = ui.ctx().clone();
    let own = now(&ctx).filter(|p| p.owner == owner);
    let seen = ctx.cumulative_pass_nr();
    let name = tr(if objects {
        "pick-objects"
    } else {
        "pick-color"
    });
    let resp = widgets::icon_button_lit(ui, Icon::Pipette, own.is_some(), name);
    match (resp.clicked(), own) {
        (true, Some(_)) => cancel(&ctx),
        (true, None) => {
            let effect = match path {
                [group, id, _] if group == "effects" => id.parse().ok().map(Id),
                _ => None,
            };
            let clicked = None;
            set(
                &ctx,
                Pick {
                    owner,
                    at,
                    effect,
                    objects,
                    clicked,
                    seen,
                },
            );
        }
        (false, Some(p)) => set(&ctx, Pick { seen, ..p }),
        (false, None) => {}
    }
    own.is_some()
}
