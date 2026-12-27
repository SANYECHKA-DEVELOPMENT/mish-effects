// SPDX-License-Identifier: GPL-3.0-only
//! Taking a colour from the picture: a button beside a colour, and then a click in the viewer.
//!
//! A colour for an effect is taken from what the effect gets: until the click the picture is
//! shown without it and those after it. A green screen can be shown to a key that has already
//! taken it away.

use crate::i18n::tr;
use crate::icons::Icon;
use crate::widgets;
use egui::{Context, Ui};
use mish_core::project::Project;
use mish_core::{Command, Id, LayerRef};

/// What waits for a click in the picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pick {
    /// The button.
    owner: egui::Id,
    at: LayerRef,
    effect: Option<Id>,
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
        for mut effect in all.into_iter().skip(from.unwrap_or(usize::MAX)) {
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
    let ctx = ui.ctx().clone();
    let own = now(&ctx).filter(|p| p.owner == owner);
    let seen = ctx.cumulative_pass_nr();
    let resp = widgets::icon_button_lit(ui, Icon::Pipette, own.is_some(), tr("pick-color"));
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
                    clicked,
                    seen,
                },
            );
        }
        (false, Some(p)) => set(&ctx, Pick { seen, ..p }),
        (false, None) => {}
    }
    let (to, color) = ctx.data(|d| d.get_temp::<Option<Found>>(found()))??;
    if to != owner {
        return None;
    }
    ctx.data_mut(|d| d.insert_temp(found(), None::<Found>));
    Some(color)
}
