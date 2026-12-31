// SPDX-License-Identifier: GPL-3.0-only
//! How often each brightness is there in the picture of a layer, drawn above the values that go
//! by it.
//!
//! The panel says which pictures it wants: a layer by itself, before one of its effects or after
//! it. The viewer has them drawn while nothing else is to do, small, and counts their pixels.

use crate::i18n::tr;
use crate::widgets;
use egui::{Color32, Context, CornerRadius, Mesh, Rect, Sense, Stroke, Ui, Vec2, pos2};
use mish_core::layer::Switch;
use mish_core::project::Project;
use mish_core::{Command, Id, LayerRef};
use std::collections::HashMap;
use std::sync::Arc;

const STEPS: usize = 256;
/// Columns that are drawn.
const COLUMNS: usize = 128;
pub const HEIGHT: f32 = 64.0;
/// Pixels of the longer side of a picture that is counted, at most.
const LARGE: u32 = 640;

/// A picture whose pixels are counted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Wanted {
    pub at: LayerRef,
    pub effect: Id,
    /// As the effect gives it, not as it gets it.
    pub after: bool,
}

/// What is counted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    /// Red, green and blue, one over the other.
    Colors,
    Red,
    Green,
    Blue,
    Lightness,
    Alpha,
    Hue,
}

/// How much of the picture has each value, from 0 to 1 in even steps.
#[derive(Debug, PartialEq)]
pub struct Counts {
    of: [[f32; STEPS]; 6],
}

fn step(v: f32) -> usize {
    ((v * STEPS as f32) as usize).min(STEPS - 1)
}

impl Counts {
    /// Of premultiplied pixels as a screen gets them, four bytes each.
    pub fn new<'a>(pixels: impl Iterator<Item = &'a [u8]>) -> Counts {
        let mut of = [[0.0; STEPS]; 6];
        for px in pixels {
            let &[r, g, b, a] = px else { continue };
            let part = f32::from(a) / 255.0;
            if a > 0 {
                let rgb = [r, g, b].map(|v| (f32::from(v) / f32::from(a)).min(1.0));
                for (i, v) in rgb.iter().enumerate() {
                    of[i][step(*v)] += part;
                }
                let light = rgb[0] * 0.2126 + rgb[1] * 0.7152 + rgb[2] * 0.0722;
                of[3][step(light)] += part;
                let [h, s, v] = egui::ecolor::hsv_from_rgb(rgb).into();
                // A grey has no hue, and what is nearly black hardly any.
                of[5][step(h)] += part * s * v;
            }
            of[4][usize::from(a)] += 1.0;
        }
        Counts { of }
    }

    /// Whether all of the picture has nearly the same green.
    #[cfg(test)]
    pub fn is_one_tone(&self) -> bool {
        let all = &self.of[1];
        let most = all.iter().copied().fold(0.0, f32::max);
        most > 100.0 && most > 0.95 * all.iter().sum::<f32>()
    }

    /// The columns of one of them, from 0 to 1 high. What lies at both ends may be most of the
    /// picture and must not press the rest down.
    fn columns(&self, i: usize, highest: f32) -> impl Iterator<Item = f32> + '_ {
        let each = STEPS / COLUMNS;
        let own = self.of[i].chunks(each).map(|c| c.iter().sum::<f32>());
        own.map(move |v| (v / highest.max(1e-6)).min(1.0).sqrt())
    }

    fn highest(&self, which: &[usize]) -> f32 {
        let each = STEPS / COLUMNS;
        let sums = |i: &usize| {
            let own = self.of[*i].chunks(each).map(|c| c.iter().sum::<f32>());
            own.collect::<Vec<_>>()
        };
        let all: Vec<_> = which.iter().map(sums).collect();
        let most = |from: usize, to: usize| {
            let own = all.iter().flat_map(|c| &c[from..to]);
            own.copied().fold(0.0, f32::max)
        };
        match most(1, COLUMNS - 1) {
            // There is nothing but black and white.
            0.0 => most(0, COLUMNS),
            v => v,
        }
    }
}

#[derive(Clone, Default)]
struct State {
    /// When it was last asked for, and what was found.
    all: HashMap<Wanted, (u64, Option<Arc<Counts>>)>,
    /// For the window in which a curve is bent.
    behind: Option<Arc<Counts>>,
}

fn change<R>(ctx: &Context, f: impl FnOnce(&mut State) -> R) -> R {
    let id = egui::Id::unique("mish-histograms");
    ctx.data_mut(|d| f(d.get_temp_mut_or_default(id)))
}

/// What was counted last. As long as it is asked for, it is kept up to date.
pub fn want(ctx: &Context, w: Wanted) -> Option<Arc<Counts>> {
    let now = ctx.cumulative_pass_nr();
    change(ctx, |s| {
        let own = s.all.entry(w).or_default();
        own.0 = now;
        own.1.clone()
    })
}

/// All that was asked for just now. The others are forgotten.
pub fn wanted(ctx: &Context) -> Vec<Wanted> {
    let now = ctx.cumulative_pass_nr();
    change(ctx, |s| {
        s.all.retain(|_, (seen, _)| now <= *seen + 2);
        s.all.keys().copied().collect()
    })
}

pub fn found(ctx: &Context, w: Wanted, counts: Counts) {
    change(ctx, |s| {
        if let Some(own) = s.all.get_mut(&w) {
            own.1 = Some(Arc::new(counts));
        }
    });
    ctx.request_repaint();
}

/// What the curves that are drawn from now on have behind them.
pub fn set_behind(ctx: &Context, counts: Option<Arc<Counts>>) {
    change(ctx, |s| s.behind = counts);
}

pub fn behind(ctx: &Context) -> Option<Arc<Counts>> {
    change(ctx, |s| s.behind.clone())
}

impl Wanted {
    /// The project in which the picture is this one alone.
    pub fn project(&self, p: &Project) -> Project {
        let mut p = p.clone();
        let Some(c) = p.comp(self.at.comp) else {
            return p;
        };
        let Some(own) = c.layers.get(&self.at.layer) else {
            return p;
        };
        let place = own.effects.iter().position(|e| e.id == self.effect);
        let from = place.map_or(usize::MAX, |i| i + usize::from(self.after));
        let mut all = Vec::new();
        for e in own.effects.iter().skip(from) {
            let mut effect = e.clone();
            effect.enabled = false;
            all.push(Command::SetEffect {
                at: self.at,
                effect,
            });
        }
        let mut set = |layer: Id, switch, on| {
            let at = LayerRef {
                comp: self.at.comp,
                layer,
            };
            all.push(Command::SetSwitch { at, switch, on });
        };
        if own.switches.adjustment {
            // It has the picture of what is below, so only what is above goes away.
            for (id, _) in c.layers_in_order() {
                if id == self.at.layer {
                    break;
                }
                set(id, Switch::Visible, false);
            }
        } else {
            for (id, l) in c.layers_in_order() {
                if l.switches.solo != (id == self.at.layer) {
                    set(id, Switch::Solo, id == self.at.layer);
                }
            }
        }
        for c in all {
            // Of what is there this cannot fail.
            let _ = c.apply(&mut p);
        }
        p
    }
}

/// How much smaller a composition is drawn to be counted.
pub fn downsample(size: [u32; 2]) -> u32 {
    let mut d = 1;
    while size[0].max(size[1]).div_ceil(d) > LARGE {
        d *= 2;
    }
    d
}

/// The colours of the channels, also for their curves.
pub const RED: Color32 = Color32::from_rgb(0xe0, 0x6c, 0x60);
pub const GREEN: Color32 = Color32::from_rgb(0x6d, 0xb8, 0x6b);
pub const BLUE: Color32 = Color32::from_rgb(0x6c, 0x9b, 0xe8);

/// Draws it into `r`.
pub fn paint(ui: &Ui, r: Rect, counts: &Counts, which: Which) {
    let grey = widgets::palette(ui).text_faint;
    let of: &[(usize, Color32)] = match which {
        Which::Colors => &[(0, RED), (1, GREEN), (2, BLUE)],
        Which::Red => &[(0, RED)],
        Which::Green => &[(1, GREEN)],
        Which::Blue => &[(2, BLUE)],
        Which::Lightness => &[(3, grey)],
        Which::Alpha => &[(4, grey)],
        Which::Hue => &[(5, grey)],
    };
    let places: Vec<usize> = of.iter().map(|(i, _)| *i).collect();
    let highest = counts.highest(&places);
    let wide = r.width() / COLUMNS as f32;
    for (i, color) in of {
        let mut mesh = Mesh::default();
        for (n, high) in counts.columns(*i, highest).enumerate() {
            let left = r.left() + wide * n as f32;
            let color = if which == Which::Hue {
                let h = (n as f32 + 0.5) / COLUMNS as f32;
                egui::ecolor::Hsva::new(h, 0.6, 0.7, 1.0).into()
            } else {
                color.gamma_multiply(if of.len() > 1 { 0.55 } else { 0.9 })
            };
            let top = r.bottom() - r.height() * high;
            let own = Rect::from_min_max(pos2(left, top), pos2(left + wide, r.bottom()));
            mesh.add_colored_rect(own, color);
        }
        ui.painter().add(mesh);
    }
}

/// The histogram as wide as there is room, with lines at these places from 0 to 1.
pub fn show(ui: &mut Ui, counts: Option<&Counts>, which: Which, marks: &[f64]) {
    let size = Vec2::new(ui.available_width(), HEIGHT);
    let (all, resp) = ui.allocate_exact_size(size, Sense::hover());
    let r = all.shrink2(Vec2::new(0.0, 3.0));
    let p = widgets::palette(ui);
    ui.painter().rect_filled(r, CornerRadius::same(2), p.base);
    if let Some(c) = counts {
        paint(ui, r.shrink(1.0), c, which);
    }
    for m in marks.iter().filter(|m| (0.0..=1.0).contains(*m)) {
        let x = r.left() + 1.0 + (r.width() - 2.0) * *m as f32;
        ui.painter()
            .vline(x, r.y_range(), Stroke::new(1.0, p.accent));
    }
    let inside = egui::StrokeKind::Inside;
    ui.painter()
        .rect_stroke(r, CornerRadius::same(2), Stroke::new(1.0, p.line), inside);
    let name = tr("effects-histogram");
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, name));
    resp.on_hover_text(name);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixels_are_counted_by_their_own_colour() {
        // Half transparent orange, black, and nothing.
        let px = [[128, 64, 0, 128], [0, 0, 0, 255], [0, 0, 0, 0]];
        let c = Counts::new(px.iter().map(|p| &p[..]));
        let half = 128.0 / 255.0;
        assert_eq!((c.of[0][255], c.of[0][0]), (half, 1.0));
        assert_eq!((c.of[1][128], c.of[2][0]), (half, 1.0 + half));
        assert_eq!((c.of[4][0], c.of[4][128], c.of[4][255]), (1.0, 1.0, 1.0));
        // Orange is a twelfth of the way round. Black has no hue.
        let hue: Vec<usize> = (0..STEPS).filter(|i| c.of[5][*i] > 0.0).collect();
        assert_eq!(hue, [256 / 12]);
        // What is at the ends does not count for the height.
        assert_eq!(c.highest(&[1]), half);
        assert_eq!(c.highest(&[2]), 1.0 + half);
    }

    #[test]
    fn large_pictures_are_counted_small() {
        assert_eq!(downsample([640, 100]), 1);
        assert_eq!(downsample([1920, 1080]), 4);
        assert_eq!(downsample([1080, 3840]), 8);
    }
}
