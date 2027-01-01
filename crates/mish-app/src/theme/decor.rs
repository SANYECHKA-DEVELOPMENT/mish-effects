// SPDX-License-Identifier: GPL-3.0-only
//! What the themes that are not neutral draw: one mark in the title bar, where nothing else is,
//! a band along its lower edge, and for those about an animal somebody in the corner of an empty
//! project. They are our own drawings, `assets/themes/*.svg`, rasterised at the pixels of the
//! screen like the icons.
//!
//! A mark is a line drawing as the icons are: white, on a grid of 24 with a line of 1.5, and it
//! takes the accent of its theme when it is painted, so it cannot leave the palette. An ornament
//! and whoever stands in a corner do the same. Only the stripes of a flag have colours of their
//! own. The loud themes have a row of figures and a band in colours of their own.

use super::{Palette, Theme};
use egui::{Color32, ColorImage, Painter, Rect, TextureHandle, TextureOptions, Vec2, pos2};
use std::collections::HashMap;

/// A mark is this high and as wide, and this much further from the buttons than they are from
/// each other: it is not one of them.
const MARK: f32 = 24.0;
const MARK_GAP: f32 = 8.0;
/// A mark stands this much higher over a band that takes room from the bar.
const LIFT: f32 = 2.0;
/// How high the stripes of a flag and an ornament are. A rule is one point.
const FLAG: f32 = 6.0;
const ORNAMENT: f32 = 8.0;
/// How large somebody in a corner can be. Two sizes only, as each is a texture, and in both the
/// line is about that of the icons.
const PERSON: [f32; 2] = [124.0, 100.0];
/// The figures of a row are drawn in places of this many points, the ones that say most at the
/// right: with less room there are fewer of them, and none is cut.
const PLACE: f32 = 40.0;
/// How many places there are, and how high they are.
const PLACES: f32 = 6.0;
const HIGH: f32 = 32.0;
/// The height of the band under a row.
const BAND: f32 = 6.0;

/// The drawings of one theme.
#[derive(Clone, Copy, Debug)]
pub struct Decor {
    drawn: Drawn,
    band: Band,
    /// Somebody who looks into the window from the corner of an empty project, drawn with the
    /// line of the marks.
    person: Option<&'static str>,
}

/// What is in the title bar.
#[derive(Clone, Copy, Debug)]
enum Drawn {
    /// One line drawing.
    Mark(&'static str),
    /// A row of figures in colours of their own.
    Row(&'static str),
}

/// What lies along the lower edge of the title bar. One piece of a drawing follows the other
/// without a seam.
#[derive(Clone, Copy, Debug)]
enum Band {
    /// A line in the accent of the theme.
    Rule,
    /// The stripes of a flag, in its colours and their order.
    Flag(&'static str),
    /// A pattern that the people of the theme know as theirs, in the accent.
    Ornament(&'static str),
    /// Drawn in colours of its own, under a row.
    Own(&'static str),
}

macro_rules! drawing {
    ($file:literal, $part:literal) => {
        include_str!(concat!("../../../../assets/themes/", $file, $part, ".svg"))
    };
}

/// A row of figures and a band, in colours of their own.
macro_rules! decor {
    ($file:literal) => {
        Some(Decor {
            drawn: Drawn::Row(drawing!($file, "")),
            band: Band::Own(drawing!($file, "-band")),
            person: None,
        })
    };
}

/// A mark over a rule, over the stripes of a flag or over an ornament, and with somebody in the
/// corner.
macro_rules! mark {
    ($file:literal) => {
        mark!($file, Band::Rule, None)
    };
    ($file:literal, flag) => {
        mark!($file, Band::Flag(drawing!($file, "-band")), None)
    };
    ($file:literal, ornament) => {
        mark!($file, Band::Ornament(drawing!($file, "-band")), None)
    };
    ($file:literal, person) => {
        mark!($file, Band::Rule, Some(drawing!($file, "-person")))
    };
    ($file:literal, $band:expr, $person:expr) => {
        Some(Decor {
            drawn: Drawn::Mark(drawing!($file, "")),
            band: $band,
            person: $person,
        })
    };
}

impl Theme {
    pub fn decor(self) -> Option<Decor> {
        match self {
            Theme::NewYear => mark!("new-year"),
            Theme::Valentine => mark!("valentine"),
            Theme::Mimosa => mark!("mimosa"),
            Theme::Halloween => mark!("halloween"),
            Theme::Serbia => mark!("serbia", ornament),
            Theme::Pakistan => mark!("pakistan"),
            Theme::India => mark!("india"),
            Theme::Ukraine => mark!("ukraine", ornament),
            Theme::Pride => mark!("pride", flag),
            Theme::Lesbian => mark!("lesbian", flag),
            Theme::Gay => mark!("gay", flag),
            Theme::Bisexual => mark!("bisexual", flag),
            Theme::Transgender => mark!("transgender", flag),
            Theme::Pansexual => mark!("pansexual", flag),
            Theme::Nonbinary => mark!("nonbinary", flag),
            Theme::Asexual => mark!("asexual", flag),
            Theme::Feminism => mark!("feminism", flag),
            Theme::LunarNewYear => mark!("lunar-new-year"),
            Theme::Kazakhstan => mark!("kazakhstan", ornament),
            Theme::Germany => mark!("germany", flag),
            Theme::Spain => mark!("spain", flag),
            Theme::France => mark!("france", flag),
            Theme::Italy => mark!("italy", flag),
            Theme::Brazil => mark!("brazil", ornament),
            Theme::China => mark!("china", ornament),
            Theme::Japan => mark!("japan", ornament),
            Theme::Korea => mark!("korea", flag),
            Theme::Russia => mark!("russia", flag),
            Theme::UkraineSteppe => mark!("ukraine-steppe", flag),
            Theme::Usa => mark!("usa", flag),
            Theme::AfricanDiaspora => mark!("african-diaspora", flag),
            Theme::LatinAmerica => mark!("latin-america"),
            Theme::Roma => mark!("roma", flag),
            Theme::Sami => mark!("sami"),
            Theme::AboriginalAustralia => mark!("aboriginal-australia"),
            Theme::Polynesia => mark!("polynesia", ornament),
            Theme::Christianity => mark!("christianity"),
            Theme::Islam => mark!("islam", ornament),
            Theme::Judaism => mark!("judaism", ornament),
            Theme::Hinduism => mark!("hinduism"),
            Theme::Buddhism => mark!("buddhism"),
            Theme::Sikhism => mark!("sikhism"),
            Theme::NoReligion => mark!("no-religion"),
            Theme::Liberalism => mark!("liberalism"),
            Theme::Conservatism => mark!("conservatism"),
            Theme::SocialDemocracy => mark!("social-democracy"),
            Theme::GreenPolitics => mark!("green-politics"),
            Theme::Libertarianism => mark!("libertarianism"),
            Theme::Anarchism => mark!("anarchism"),
            Theme::Centrism => mark!("centrism"),
            Theme::Fox => mark!("fox", person),
            Theme::Wolf => mark!("wolf", person),
            Theme::Cat => mark!("cat", person),
            Theme::Dragon => mark!("dragon", person),
            Theme::Zine => decor!("zine"),
            Theme::SafetyPin => decor!("safety-pin"),
            Theme::Acid => decor!("acid"),
            _ => None,
        }
    }
}

/// Textures by the drawing and its height in pixels.
#[derive(Clone, Default)]
struct Cache(HashMap<(&'static str, u32), TextureHandle>);

/// A drawing as high as `height` points, and how wide it is then.
fn texture(
    p: &Painter,
    svg: &'static str,
    height: f32,
    wrap: bool,
) -> Option<(TextureHandle, f32)> {
    let px = (height * p.pixels_per_point()).round().max(1.0) as u32;
    let slot = egui::Id::unique("mish-theme-decor");
    let ctx = p.ctx();
    let known = ctx.data_mut(|d| {
        let all = d.get_temp_mut_or_default::<Cache>(slot);
        all.0.get(&(svg, px)).cloned()
    });
    // Not inside `data_mut`: loading a texture locks the context again.
    let texture = match known {
        Some(t) => t,
        None => {
            let how = match wrap {
                true => TextureOptions::LINEAR_REPEAT,
                false => TextureOptions::LINEAR,
            };
            let t = ctx.load_texture("decor", rasterize(svg, px)?, how);
            let kept = t.clone();
            ctx.data_mut(|d| {
                let all = d.get_temp_mut_or_default::<Cache>(slot);
                all.0.insert((svg, px), kept);
            });
            t
        }
    };
    let [w, h] = texture.resolution().map(|v| v as f32);
    Some((texture, height * w / h))
}

fn rasterize(svg: &str, height: u32) -> Option<ColorImage> {
    use resvg::{tiny_skia, usvg};
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default(), &usvg::Resolvers::default());
    let tree = tree.ok()?;
    let scale = height as f32 / tree.size().height();
    // A piece of a band has to be whole pixels wide, or there would be seams.
    let width = (tree.size().width() * scale).round().max(1.0) as u32;
    let mut pixmap = tiny_skia::Pixmap::new(width, height)?;
    let across = width as f32 / tree.size().width();
    let to = tiny_skia::Transform::from_scale(across, scale);
    resvg::render(&tree, to, &mut pixmap.as_mut());
    let size = [width as usize, height as usize];
    Some(ColorImage::from_rgba_premultiplied(size, pixmap.data()))
}

const WHOLE: Rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));

impl Decor {
    /// The band along the lower edge of `bar`.
    pub fn band(&self, p: &Painter, bar: Rect, palette: &Palette) {
        self.band_as(p, bar, self.band.height(), palette);
    }

    /// The band, `height` high.
    fn band_as(&self, p: &Painter, bar: Rect, height: f32, palette: &Palette) {
        let place = bar.with_min_y(bar.bottom() - height);
        let (drawn, tint) = match self.band {
            Band::Rule => {
                p.rect_filled(place, 0.0, palette.accent);
                return;
            }
            Band::Flag(d) | Band::Own(d) => (d, Color32::WHITE),
            Band::Ornament(d) => (d, palette.accent),
        };
        let Some((t, wide)) = texture(p, drawn, height, true) else {
            return;
        };
        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(place.width() / wide, 1.0));
        p.image(t.id(), place, uv, tint);
    }

    /// The mark at the right end of `room`, if there is room for it. Of a row as many figures
    /// as there is room for, above the band.
    pub fn figures(&self, p: &Painter, room: Rect, palette: &Palette) {
        match self.drawn {
            Drawn::Mark(mark) => {
                let room = room.with_max_x(room.right() - MARK_GAP);
                if room.width() < MARK {
                    return;
                }
                // In line with the menus and the buttons, which are in the middle of the bar,
                // and a little higher over a band that takes room from it.
                let lift = match self.band {
                    Band::Rule => 0.0,
                    _ => LIFT,
                };
                let end = room.right_center() - Vec2::new(0.0, lift);
                one(p, mark, end, MARK, palette.accent);
            }
            Drawn::Row(_) => {
                let above = room.with_max_y(room.bottom() - BAND);
                let n = (room.width() / PLACE).floor().min(PLACES);
                self.last(p, above, n, 1.0);
            }
        }
    }

    /// The last `n` places of a row, drawn `scale` as large at the right end of `room`. One
    /// figure alone says nothing.
    fn last(&self, p: &Painter, room: Rect, n: f32, scale: f32) {
        let Drawn::Row(row) = self.drawn else {
            return;
        };
        if n < 2.0 {
            return;
        }
        let Some((t, _)) = texture(p, row, HIGH * scale, false) else {
            return;
        };
        let size = Vec2::new(n * PLACE, HIGH) * scale;
        let left = room.right() - size.x;
        let place = Rect::from_min_size(pos2(left, room.center().y - size.y / 2.0), size);
        let uv = Rect::from_min_max(pos2(1.0 - n / PLACES, 0.0), pos2(1.0, 1.0));
        p.image(t.id(), place, uv, Color32::WHITE);
    }

    /// Somebody in the lower right corner of `room`, which has nothing else in it, standing on
    /// its edge and whole, in the colour of what an empty place says. True if there was room
    /// for them. One is enough for a window: only the first place of a frame that has the room
    /// gets them.
    pub fn person(&self, p: &Painter, room: Rect, palette: &Palette) -> bool {
        let Some(svg) = self.person else {
            return false;
        };
        let slot = egui::Id::unique("mish-theme-person");
        let now = p.ctx().cumulative_pass_nr();
        if p.ctx().data(|d| d.get_temp(slot)) == Some(now) {
            return false;
        }
        let fits = |h: &f32| room.height() >= h + 12.0 && room.width() >= h + 24.0;
        let Some(high) = PERSON.into_iter().find(fits) else {
            return false;
        };
        let Some((t, wide)) = texture(p, svg, high, false) else {
            return false;
        };
        let size = Vec2::new(wide, high);
        let place = Rect::from_min_size(room.max - size - Vec2::new(12.0, 0.0), size);
        p.image(t.id(), place, WHOLE, palette.text_faint);
        p.ctx().data_mut(|d| d.insert_temp(slot, now));
        true
    }

    /// In the small picture of a theme.
    pub fn sample(&self, p: &Painter, panel: Rect, palette: &Palette) {
        let band = match self.band {
            Band::Rule => 1.0,
            Band::Flag(_) | Band::Own(_) => 4.0,
            Band::Ornament(_) => 6.0,
        };
        self.band_as(p, panel, band, palette);
        match self.drawn {
            Drawn::Mark(mark) => {
                let end = pos2(panel.right() - 4.0, panel.top() + 12.0);
                one(p, mark, end, 14.0, palette.accent);
            }
            Drawn::Row(_) => {
                let room = panel.with_max_y(panel.bottom() - band).shrink(1.0);
                self.last(p, room, 2.0, 0.75);
            }
        }
    }
}

impl Band {
    fn height(self) -> f32 {
        match self {
            Band::Rule => 1.0,
            Band::Flag(_) => FLAG,
            Band::Ornament(_) => ORNAMENT,
            Band::Own(_) => BAND,
        }
    }
}

/// A line drawing `high` and as wide, which ends at `end` and is level with it, in `tint`.
fn one(p: &Painter, svg: &'static str, end: egui::Pos2, high: f32, tint: Color32) {
    let Some((t, _)) = texture(p, svg, high, false) else {
        return;
    };
    let place = Rect::from_min_size(pos2(end.x - high, end.y - high / 2.0), Vec2::splat(high));
    p.image(t.id(), place, WHOLE, tint);
}
