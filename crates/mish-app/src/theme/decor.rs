// SPDX-License-Identifier: GPL-3.0-only
//! What the themes that are not neutral draw: one mark in the title bar, where nothing else is,
//! a band along its lower edge, and for those about an animal somebody in the corner of an empty
//! project. They are our own drawings, `assets/themes/*.svg`, rasterised at the pixels of the
//! screen like the icons.
//!
//! A mark is a line drawing as the icons are: white, on a grid of 24 with a line of 1.5, and it
//! takes the accent of its theme when it is painted, so it cannot leave the palette. An ornament
//! and whoever stands in a corner do the same. Only the stripes of a flag have colours of their
//! own: they lie one over the other or stand side by side, as on the flag. The loud themes have a
//! row of figures and a band in colours of their own.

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
    /// The stripes of a flag that lie one over the other, in its colours and their order.
    Flag(&'static str),
    /// The stripes of a flag that stand side by side, from the pole on: each has its share of
    /// the bar. The drawing is one unit for each stripe.
    Across(&'static str),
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

/// A mark over a rule, over the stripes of a flag, which lie or stand, or over an ornament, and
/// with somebody in the corner.
macro_rules! mark {
    ($file:literal) => {
        mark!($file, Band::Rule, None)
    };
    ($file:literal, flag) => {
        mark!($file, Band::Flag(drawing!($file, "-band")), None)
    };
    ($file:literal, across) => {
        mark!($file, Band::Across(drawing!($file, "-band")), None)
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
            Theme::France => mark!("france", across),
            Theme::Italy => mark!("italy", across),
            Theme::Brazil => mark!("brazil", ornament),
            Theme::China => mark!("china", ornament),
            Theme::Japan => mark!("japan", ornament),
            Theme::Korea => mark!("korea"),
            Theme::Russia => mark!("russia", flag),
            Theme::UkraineSteppe => mark!("ukraine-steppe", flag),
            Theme::Usa => mark!("usa"),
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
    let how = match wrap {
        true => TextureOptions::LINEAR_REPEAT,
        false => TextureOptions::LINEAR,
    };
    let texture = texture_of(p, svg, px, how)?;
    let [w, h] = texture.resolution().map(|v| v as f32);
    Some((texture, height * w / h))
}

/// A drawing `px` pixels high, stretched as `how` says.
fn texture_of(
    p: &Painter,
    svg: &'static str,
    px: u32,
    how: TextureOptions,
) -> Option<TextureHandle> {
    let slot = egui::Id::unique("mish-theme-decor");
    let ctx = p.ctx();
    let known = ctx.data_mut(|d| {
        let all = d.get_temp_mut_or_default::<Cache>(slot);
        all.0.get(&(svg, px)).cloned()
    });
    // Not inside `data_mut`: loading a texture locks the context again.
    if known.is_some() {
        return known;
    }
    let t = ctx.load_texture("decor", rasterize(svg, px)?, how);
    let kept = t.clone();
    ctx.data_mut(|d| {
        let all = d.get_temp_mut_or_default::<Cache>(slot);
        all.0.insert((svg, px), kept);
    });
    Some(t)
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
            Band::Across(flag) => {
                // A pixel for each stripe, stretched over the bar with nothing between two.
                if let Some(t) = texture_of(p, flag, 1, TextureOptions::NEAREST) {
                    p.image(t.id(), place, WHOLE, Color32::WHITE);
                }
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
            Band::Flag(_) | Band::Across(_) | Band::Own(_) => 4.0,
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
            Band::Flag(_) | Band::Across(_) => FLAG,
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

#[cfg(test)]
mod tests {
    use super::*;

    /// The flags that bands show: their stripes from the top, or from the pole where they stand
    /// side by side, which nothing here may change.
    const FLAGS: [(Theme, &[u32]); 17] = [
        (
            Theme::Pride,
            &[0xE40303, 0xFF8C00, 0xFFED00, 0x0A9A3A, 0x2C6BFF, 0x8A3BB0],
        ),
        (
            Theme::Lesbian,
            &[0xD52D00, 0xFF9A56, 0xFFFFFF, 0xD362A4, 0xA30262],
        ),
        (
            Theme::Gay,
            &[
                0x078D70, 0x26CEAA, 0x98E8C1, 0xFFFFFF, 0x7BADE2, 0x5049CC, 0x3D1A78,
            ],
        ),
        (Theme::Bisexual, &[0xE8178A, 0x9B4F96, 0x2F62E6]),
        (
            Theme::Transgender,
            &[0x5BCEFA, 0xF5A9B8, 0xFFFFFF, 0xF5A9B8, 0x5BCEFA],
        ),
        (Theme::Pansexual, &[0xFF218C, 0xFFD800, 0x21B1FF]),
        (Theme::Nonbinary, &[0xFCF434, 0xFFFFFF, 0x9C59D1, 0x2C2C2C]),
        (Theme::Asexual, &[0x000000, 0xA3A3A3, 0xFFFFFF, 0x8E1A94]),
        (Theme::Feminism, &[0x6B2FA0, 0xFFFFFF, 0x1E8E4E]),
        (Theme::Germany, &[0x2A2A2A, 0xDD2A1E, 0xFFCE3A]),
        (Theme::Spain, &[0xC8142A, 0xFFC53A, 0xC8142A]),
        (Theme::France, &[0x1F3F94, 0xFFFFFF, 0xE0303E]),
        (Theme::Italy, &[0x1F8A4A, 0xFFFFFF, 0xD8302E]),
        (Theme::Russia, &[0xFFFFFF, 0x2F5FC0, 0xD8303E]),
        (Theme::UkraineSteppe, &[0x2F6FD0, 0xFFD500]),
        (Theme::AfricanDiaspora, &[0xC8302A, 0xFFC93A, 0x2F9A4A]),
        (Theme::Roma, &[0x3F7FC8, 0xC8242E, 0x3F9A4A]),
    ];

    fn with_drawings() -> impl Iterator<Item = (Theme, Decor)> {
        Theme::all().filter_map(|t| Some((t, t.decor()?)))
    }

    /// How many pixels of a picture can be seen.
    fn ink(picture: &ColorImage) -> usize {
        picture.pixels().iter().filter(|c| c.a() > 100).count()
    }

    /// Every drawing can be read, is as large as it is painted, and has enough in it to be seen.
    #[test]
    fn every_theme_with_drawings_has_them_whole() {
        let mut count = 0;
        for (t, d) in with_drawings() {
            count += 1;
            match d.drawn {
                Drawn::Mark(mark) => {
                    // As on a screen with two pixels to a point.
                    let all = rasterize(mark, 48).unwrap_or_else(|| panic!("{t:?}"));
                    assert_eq!(all.resolution(), [48, 48], "{t:?}");
                    assert!(ink(&all) > 200, "{t:?}: {}", ink(&all));
                    // Nothing of it is cut by the edge of its place.
                    let edge = |i: usize| [all[(i, 0)], all[(i, 47)], all[(0, i)], all[(47, i)]];
                    let cut = (0..48).flat_map(edge).any(|c| c.a() > 100);
                    assert!(!cut, "{t:?}");
                }
                Drawn::Row(row) => {
                    let all = rasterize(row, 32).unwrap_or_else(|| panic!("{t:?}"));
                    assert_eq!(all.resolution(), [240, 32], "{t:?}");
                    for place in 0..6 {
                        let ink =
                            (0..32 * 40).filter(|i| all[(place * 40 + i % 40, i / 40)].a() > 60);
                        assert!(ink.count() > 40, "{t:?}, place {place}");
                    }
                }
            }
            if let Some(person) = d.person {
                let all = rasterize(person, 120).unwrap_or_else(|| panic!("{t:?}"));
                assert_eq!(all.resolution(), [120, 120], "{t:?}");
                // They stand on the lower edge, and there is enough of them to be seen.
                assert!((0..120).any(|x| all[(x, 119)].a() > 200), "{t:?}");
                assert!(ink(&all) > 1000, "{t:?}: {}", ink(&all));
            }
            match d.band {
                Band::Rule => {}
                Band::Flag(flag) => {
                    let all = rasterize(flag, 6).unwrap_or_else(|| panic!("{t:?}"));
                    assert_eq!(all.resolution()[1], 6, "{t:?}");
                    // A flag covers the bar: where two stripes meet inside a pixel a little is
                    // seen through, never half.
                    let least = all.pixels().iter().map(|c| c.a()).min();
                    assert!(least > Some(127), "{t:?}: {least:?}");
                }
                Band::Across(flag) => {
                    // A pixel for each stripe, and nothing is seen through any.
                    let all = rasterize(flag, 1).unwrap_or_else(|| panic!("{t:?}"));
                    assert!(all.resolution()[0] > 1, "{t:?}");
                    assert_eq!(all.resolution()[1], 1, "{t:?}");
                    assert!(all.pixels().iter().all(|c| c.a() == 255), "{t:?}");
                    // Two stripes that are next to each other differ.
                    assert!(all.pixels().windows(2).all(|two| two[0] != two[1]), "{t:?}");
                }
                Band::Ornament(drawn) => {
                    let all = rasterize(drawn, 8).unwrap_or_else(|| panic!("{t:?}"));
                    assert_eq!(all.resolution()[1], 8, "{t:?}");
                    assert!(ink(&all) > 8, "{t:?}");
                    // Something of the title bar is seen through it.
                    assert!(all.pixels().iter().any(|c| c.a() == 0), "{t:?}");
                }
                Band::Own(drawn) => {
                    let all = rasterize(drawn, 6).unwrap_or_else(|| panic!("{t:?}"));
                    assert_eq!(all.resolution()[1], 6, "{t:?}");
                    assert!(all.pixels().iter().any(|c| c.a() > 200), "{t:?}");
                }
            }
        }
        let plain = Theme::OWN.len() + Theme::KNOWN.len();
        assert_eq!(count, Theme::all().count() - plain);
    }

    /// A mark, an ornament and whoever stands in a corner are white and nothing else: they are
    /// painted in a colour of the palette of their theme. The stripes of a flag are the colours
    /// of that flag, in its order. Only the loud themes draw in colours of their own.
    #[test]
    fn drawings_have_the_colours_of_their_theme_or_of_its_flag() {
        // White comes out of the rasteriser as the same number four times.
        let white = |svg: &str, height: u32, what: &str| {
            let all = rasterize(svg, height).unwrap_or_else(|| panic!("{what}"));
            let other = all.pixels().iter().find(|c| {
                let [r, g, b, a] = c.to_array();
                r != a || g != a || b != a
            });
            assert_eq!(other, None, "{what}");
        };
        let mut flags = 0;
        for (t, d) in with_drawings() {
            match d.drawn {
                Drawn::Mark(mark) => white(mark, 96, &format!("the mark of {t:?}")),
                Drawn::Row(_) => assert!(t.is_loud(), "{t:?}"),
            }
            if let Some(person) = d.person {
                white(person, 240, &format!("whoever comes with {t:?}"));
            }
            match d.band {
                Band::Rule => {}
                Band::Ornament(drawn) => white(drawn, 32, &format!("the ornament of {t:?}")),
                Band::Own(_) => assert!(t.is_loud(), "{t:?}"),
                Band::Flag(flag) | Band::Across(flag) => {
                    flags += 1;
                    let known = FLAGS.iter().find(|(of, _)| *of == t);
                    let (_, stripes) = known.unwrap_or_else(|| panic!("the flag of {t:?}"));
                    let drawn = flag.split("fill=\"#").skip(1).map(|rest| {
                        let hex = rest.split('"').next().unwrap_or_default();
                        u32::from_str_radix(hex, 16).unwrap_or_else(|_| panic!("{t:?}: {hex}"))
                    });
                    assert_eq!(drawn.collect::<Vec<_>>(), *stripes, "{t:?}");
                }
            }
        }
        assert_eq!(flags, FLAGS.len());
    }
}
