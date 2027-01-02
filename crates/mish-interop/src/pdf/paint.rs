// SPDX-License-Identifier: GPL-3.0-only
//! Colours, gradients, patterns and pictures of a page.

use super::page::{Ink, Page, matrix};
use crate::svg::What;
use hayro_interpret::encode::EncodedShadingType;
use hayro_interpret::gradient::{SvgGradient, SvgGradientKind, SvgGradientStop};
use hayro_interpret::pattern::{Pattern, ShadingPattern, TilingPattern};
use hayro_interpret::{CacheKey, FillRule, Image, ImageData, LumaData, Paint};
use image::{DynamicImage, ImageFormat, imageops};
use mish_vector::kurbo::{Affine, Point, Rect};
use std::fmt::Write;
use std::io::Cursor;
use std::sync::Arc;

/// How far the colours of a gradient may be from those of the file, from 0 to 1.
const CLOSE: f32 = 0.004;
/// How many tiles of a pattern may lie over each other, to each side.
const MAX_OVER: i32 = 3;
/// A gradient that becomes a picture has this many pixels for one of the page, and is not
/// larger than that.
const FINE: f64 = 2.0;
const MAX_SIDE: f64 = 4096.0;
/// The pixels of all pictures of a page together.
const MAX_PIXELS: u64 = 1 << 28;

/// A paint as SVG names it, and how opaque it is.
pub type Painted = (String, f32);

/// A picture stretched by more than this, or that much more one way than the other, is made
/// larger before. Else its edge would fade into what is beside it over as much of the page as
/// one of its pixels covers, and there are gradients that are one pixel high.
const STRETCHED: f64 = 1.5;

fn png(picture: &DynamicImage) -> Option<Arc<Vec<u8>>> {
    let mut out = Cursor::new(Vec::new());
    picture.write_to(&mut out, ImageFormat::Png).ok()?;
    Some(Arc::new(out.into_inner()))
}

/// Colours and their transparency as one picture. That with fewer pixels is made larger.
fn rgba(colours: ImageData, alpha: LumaData) -> Option<DynamicImage> {
    let rgb = plain(colours)?;
    let mut a = image::GrayImage::from_raw(alpha.width, alpha.height, alpha.data)?;
    let (width, height) = (rgb.width().max(a.width()), rgb.height().max(a.height()));
    let way = imageops::FilterType::Triangle;
    let rgb = match (rgb.width(), rgb.height()) == (width, height) {
        true => rgb,
        false => rgb.resize_exact(width, height, way),
    };
    if a.dimensions() != (width, height) {
        a = imageops::resize(&a, width, height, way);
    }
    let mut both = rgb.into_rgba8();
    for (p, a) in both.pixels_mut().zip(a.pixels()) {
        p[3] = a[0];
    }
    Some(both.into())
}

fn plain(colours: ImageData) -> Option<DynamicImage> {
    Some(match colours {
        ImageData::Rgb(d) => image::RgbImage::from_raw(d.width, d.height, d.data)?.into(),
        ImageData::Luma(d) => image::GrayImage::from_raw(d.width, d.height, d.data)?.into(),
    })
}

impl Ink {
    fn of(self, [r, g, b]: [u8; 3]) -> [u8; 3] {
        match self {
            Ink::Own => [r, g, b],
            Ink::Turned => [255 - r, 255 - g, 255 - b],
            Ink::Black => [0; 3],
        }
    }

    fn picture(self, p: DynamicImage) -> DynamicImage {
        if self == Ink::Own {
            return p;
        }
        let mut p = p.into_rgba8();
        for p in p.pixels_mut() {
            let [r, g, b, a] = p.0;
            let [r, g, b] = self.of([r, g, b]);
            p.0 = [r, g, b, a];
        }
        p.into()
    }
}

impl Page {
    /// A paint for something in `space`, which covers `bounds` of the page. None if nothing
    /// is left to paint: it has no colour, or became a picture that `clip` cuts.
    pub(super) fn paint(
        &mut self,
        paint: &Paint<'_>,
        space: Affine,
        bounds: Rect,
        wrap: &str,
        clip: impl FnOnce(&mut Self) -> Option<String>,
    ) -> Option<Painted> {
        match paint {
            Paint::Color(c) => {
                let [r, g, b, _] = c.to_rgba().to_rgba8();
                let [r, g, b] = self.ink.of([r, g, b]);
                let a = c.to_rgba().components()[3];
                (a > 0.0).then(|| (format!("#{r:02x}{g:02x}{b:02x}"), a.min(1.0)))
            }
            Paint::Pattern(p) => match &**p {
                Pattern::Tiling(t) => self.tiled(t, space),
                Pattern::Shading(s) => self.shaded(s, space, bounds, wrap, clip),
            },
        }
    }

    fn tiled(&mut self, t: &TilingPattern<'_>, space: Affine) -> Option<Painted> {
        let to = matrix("patternTransform", space.inverse() * t.matrix);
        let key = (t.cache_key(), format!("{:?}{to}", self.ink));
        let opacity = t.opacity.clamp(0.0, 1.0);
        if let Some(known) = self.known.get(&key) {
            return known.clone().map(|css| (css, opacity));
        }
        // One that is painted with itself ends here.
        self.known.insert(key.clone(), None);
        let tile = t.bbox;
        let (across, down) = (f64::from(t.x_step).abs(), f64::from(t.y_step).abs());
        if !(tile.is_finite() && across.is_finite() && down.is_finite()) {
            return None;
        }
        // A tile larger than the steps lies over the next ones.
        let over = |size: f64, step: f64| ((size / step - 1.001).ceil().max(0.0)) as i32;
        let (i, j) = (over(tile.width(), across), over(tile.height(), down));
        if i > MAX_OVER || j > MAX_OVER {
            self.note(What::Pattern, "");
            return None;
        }
        let step = Rect::new(tile.x0, tile.y0, tile.x0 + across, tile.y0 + down);
        // The clip around a tile is that of the pattern, unless the steps are larger.
        let canvas = if i == 0 && j == 0 { step } else { tile };
        let once = self.apart(canvas, |page| {
            t.interpret(page, Affine::IDENTITY);
        });
        let mut all = String::new();
        for (x, y) in (-j..=j).flat_map(|y| (-i..=i).map(move |x| (x, y))) {
            if (x, y) == (0, 0) {
                all.push_str(&once);
                continue;
            }
            let by = Affine::translate((f64::from(x) * across, f64::from(y) * down));
            let _ = writeln!(all, "<g{}>{once}</g>", matrix("transform", by));
        }
        if once.is_empty() {
            return None;
        }
        let id = format!("mish:p{}", self.next());
        self.define(&format!(
            "<pattern id=\"{id}\" patternUnits=\"userSpaceOnUse\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"{to}>\n{all}</pattern>\n",
            step.x0 as f32, step.y0 as f32, across as f32, down as f32
        ));
        let css = format!("url(#{id})");
        self.known.insert(key, Some(css.clone()));
        Some((css, opacity))
    }

    fn shaded(
        &mut self,
        s: &ShadingPattern,
        space: Affine,
        bounds: Rect,
        wrap: &str,
        clip: impl FnOnce(&mut Self) -> Option<String>,
    ) -> Option<Painted> {
        let encoded = s.encode();
        if s.shading.clip_path.is_none()
            && let EncodedShadingType::RadialAxial(g) = &encoded.shading_type
            && let Some(g) = g.as_svg_gradient(&encoded, CLOSE)
            && let Some(text) = gradient(g, space.inverse(), self.ink)
        {
            let key = (0, text);
            if let Some(Some(css)) = self.known.get(&key) {
                return Some((css.clone(), 1.0));
            }
            let id = format!("mish:g{}", self.next());
            self.define(&key.1.replace("mish:g", &id));
            let css = format!("url(#{id})");
            self.known.insert(key, Some(css.clone()));
            return Some((css, 1.0));
        }
        // A mesh of colours, or one of a formula: no gradient here is like that.
        let seen = bounds.intersect(self.tree.region()).intersect(self.canvas);
        if seen.width() <= 0.0 || seen.height() <= 0.0 {
            return None;
        }
        let fine = FINE.min(MAX_SIDE / seen.width().max(seen.height()));
        let t = encoded.render_texture(seen, fine as f32);
        self.pixels += u64::from(t.width) * u64::from(t.height);
        if self.pixels > MAX_PIXELS {
            self.note(What::Shading, "");
            return None;
        }
        let clip = clip(self)?;
        let edge = match &s.shading.clip_path {
            Some(path) => self.clip(path, FillRule::NonZero)?,
            None => String::new(),
        };
        let picture = image::RgbaImage::from_raw(t.width, t.height, t.data)?;
        let png = png(&self.ink.picture(picture.into()))?;
        self.note(What::Shading, "");
        self.flush();
        let image = self.image(png, t.width, t.height, t.transform);
        self.leaf(
            format!("<g{wrap}><g{clip}><g{edge}>{image}</g></g></g>\n"),
            seen,
        );
        None
    }

    /// A picture of ours with this many pixels, which `to` puts on the page.
    fn image(&mut self, data: Arc<Vec<u8>>, width: u32, height: u32, to: Affine) -> String {
        let n = self.pictures.len();
        self.pictures.push(data);
        placed(n, width, height, to)
    }

    pub(super) fn picture(&mut self, image: &Image<'_, '_>, to: Affine, wrap: &str) {
        let (width, height) = (image.width(), image.height());
        self.pixels += u64::from(width) * u64::from(height);
        if self.pixels > MAX_PIXELS || !to.is_finite() {
            self.note(What::Picture, "");
            return;
        }
        let colour = match image {
            Image::Raster(_) => [0; 4],
            Image::Stencil(s) => {
                let mut with = None;
                s.with_stencil(|_, paint| with = stencil(paint), None);
                match with {
                    Some(c) => c,
                    None => {
                        self.note(What::Picture, "");
                        return;
                    }
                }
            }
        };
        // How many pixels of the page each of its own is stretched over.
        let [a, b, c, d, _, _] = to.as_coeffs();
        let stretch = (a.hypot(b), c.hypot(d));
        let key = (
            image.cache_key(),
            format!("{:?} {colour:?} {stretch:?}", self.ink),
        );
        let text = match self.known.get(&key) {
            Some(known) => known.clone(),
            None => {
                let made = pixels(image, colour).and_then(|(mut picture, mut by)| {
                    let (w, h) = (picture.width(), picture.height());
                    // How many of its pixels there are to one of the page.
                    let (x, y) = (1.0 / (by.0 * stretch.0), 1.0 / (by.1 * stretch.1));
                    let dense = x.max(y).max(1.0);
                    let wide = larger(w, dense / x);
                    let high = larger(h, dense / y);
                    self.pixels += u64::from(wide) * u64::from(high);
                    if (wide, high) != (w, h) && self.pixels <= MAX_PIXELS {
                        // A stencil has sharp edges.
                        let way = match image {
                            Image::Stencil(_) => imageops::FilterType::Nearest,
                            Image::Raster(_) => imageops::FilterType::Triangle,
                        };
                        picture = picture.resize_exact(wide, high, way);
                        by.0 *= f64::from(w) / f64::from(wide);
                        by.1 *= f64::from(h) / f64::from(high);
                    }
                    let (w, h) = (picture.width(), picture.height());
                    let to = Affine::scale_non_uniform(by.0, by.1);
                    Some(self.image(png(&self.ink.picture(picture))?, w, h, to))
                });
                self.known.insert(key, made.clone());
                made
            }
        };
        let Some(text) = text else {
            self.note(What::Picture, "");
            return;
        };
        let frame = Rect::new(0.0, 0.0, f64::from(width), f64::from(height));
        let to_page = matrix("transform", to);
        self.leaf(
            format!("<g{wrap}><g{to_page}>{text}</g></g>\n"),
            to.transform_rect_bbox(frame),
        );
    }
}

/// The colour that a stencil is filled with. A pattern in one is not read.
fn stencil(paint: &Paint<'_>) -> Option<[u8; 4]> {
    match paint {
        Paint::Color(c) => Some(c.to_rgba().to_rgba8()),
        Paint::Pattern(_) => None,
    }
}

/// How many pixels a side of a picture gets that is to have `by` times as many.
fn larger(side: u32, by: f64) -> u32 {
    let most = (MAX_SIDE as u32).max(side);
    if by > STRETCHED {
        ((f64::from(side) * by).ceil() as u32).clamp(side, most)
    } else {
        side
    }
}

/// A picture, and how much it is to be stretched to be as large as the page thinks it is.
fn pixels(image: &Image<'_, '_>, colour: [u8; 4]) -> Option<(DynamicImage, (f64, f64))> {
    let mut out = None;
    match image {
        Image::Raster(r) => r.with_rgba(
            |colours, alpha| {
                let size = (colours.width(), colours.height());
                let (x, y) = colours.scale_factors();
                let whole = match alpha {
                    Some(alpha) => rgba(colours, alpha),
                    None => plain(colours),
                };
                out = whole.map(|p| {
                    let by = |s: f32, had: u32, has: u32| {
                        f64::from(s) * f64::from(had) / f64::from(has.max(1))
                    };
                    let by = (by(x, size.0, p.width()), by(y, size.1, p.height()));
                    (p, by)
                });
            },
            None,
        ),
        Image::Stencil(s) => s.with_stencil(
            |luma, _| {
                let [r, g, b, a] = colour;
                let part = |v: u8| ((u16::from(v) * u16::from(a) + 127) / 255) as u8;
                let all = luma.data.iter().flat_map(|v| [r, g, b, part(*v)]);
                let picture = image::RgbaImage::from_raw(luma.width, luma.height, all.collect());
                let (x, y) = luma.scale_factors;
                out = picture.map(|p| (p.into(), (f64::from(x), f64::from(y))));
            },
            None,
        ),
    }
    out
}

fn placed(n: usize, width: u32, height: u32, to: Affine) -> String {
    format!(
        "<image width=\"{width}\" height=\"{height}\" preserveAspectRatio=\"none\" href=\"mish:{n}\"{}/>",
        matrix("transform", to)
    )
}

/// A gradient as SVG, called `mish:g`, for something in the space that `to` leads to from the
/// page. None if it has no size.
fn gradient(mut g: SvgGradient, to: Affine, ink: Ink) -> Option<String> {
    let by = to * g.transform;
    if !by.is_finite() || by.determinant() == 0.0 || g.stops.is_empty() {
        return None;
    }
    let at = |p: Point| (p.x as f32, p.y as f32);
    let (name, place) = match g.kind {
        SvgGradientKind::Linear { start, end } => {
            let ((x1, y1), (x2, y2)) = (at(start), at(end));
            let place = format!("x1=\"{x1}\" y1=\"{y1}\" x2=\"{x2}\" y2=\"{y2}\"");
            ("linearGradient", place)
        }
        SvgGradientKind::Radial {
            start_center,
            start_radius,
            end_center,
            end_radius,
        } => {
            let (mut inner, mut outer) = ((start_center, start_radius), (end_center, end_radius));
            if inner.1 > outer.1 {
                (inner, outer) = (outer, inner);
                g.stops.reverse();
                for s in &mut g.stops {
                    s.offset = 1.0 - s.offset;
                }
            }
            if outer.1 <= 0.0 || outer.1.is_nan() {
                return None;
            }
            let apart = inner.0.distance(outer.0);
            if apart <= 1e-4 * f64::from(outer.1) && inner.1 > 0.0 {
                // Around one middle it can begin there as well: the colours move outwards.
                let from = inner.1 / outer.1;
                for s in &mut g.stops {
                    s.offset = from + (1.0 - from) * s.offset;
                }
                inner = (outer.0, 0.0);
            }
            let ((fx, fy), (cx, cy)) = (at(inner.0), at(outer.0));
            let place = format!(
                "cx=\"{cx}\" cy=\"{cy}\" r=\"{}\" fx=\"{fx}\" fy=\"{fy}\" fr=\"{}\"",
                outer.1, inner.1
            );
            ("radialGradient", place)
        }
    };
    let mut out = format!(
        "<{name} id=\"mish:g\" gradientUnits=\"userSpaceOnUse\" {place}{}>",
        matrix("gradientTransform", by)
    );
    for SvgGradientStop { offset, color } in &g.stops {
        let [r, g, b, a] = color.map(|c| c.clamp(0.0, 1.0));
        let [r, g, b] = ink.of([r, g, b].map(|c| (c * 255.0).round() as u8));
        let _ = write!(
            out,
            "<stop offset=\"{}\" stop-color=\"#{r:02x}{g:02x}{b:02x}\" stop-opacity=\"{a}\"/>",
            offset.clamp(0.0, 1.0)
        );
    }
    let _ = writeln!(out, "</{name}>");
    Some(out)
}
