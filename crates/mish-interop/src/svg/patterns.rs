// SPDX-License-Identifier: GPL-3.0-only
//! Patterns: what a fill or a line is made of when it is neither a colour nor a gradient.
//!
//! A tile of shapes that keeps inside its frame is copied as shapes, and stays sharp at any
//! size. Any other tile is a sheet, and the Motion Tile effect repeats it.

use super::draft::{Body, Carry, Draft, Made, Part, Reader, Run, Step};
use super::{What, group, paint};
use mish_core::drawing::ShapeKind;
use mish_core::layer::props;
use mish_core::project::MAX_COMP_SIDE;
use mish_core::value::Value;
use mish_vector::kurbo::{Affine, Rect, Vec2};

/// The effect repeats a layer at most 30 times each way. This many is odd, so that the layer
/// itself is in the middle.
const MOST: i64 = 29;
/// How many copies of shapes are worth it.
const MAX_COPIES: f64 = 10_000.0;

impl Reader<'_> {
    /// The fill of a figure, or its line, painted with `tiles`.
    pub fn tiled(
        &mut self,
        p: &usvg::Path,
        tiles: &usvg::Pattern,
        opacity: f64,
        line: bool,
        carry: Carry,
        name: &str,
    ) -> Vec<Part> {
        let tile = paint::rect(tiles.rect().to_rect());
        // What is in a tile counts from the corner of the first one.
        let own = paint::affine(tiles.transform()) * Affine::translate((tile.x0, tile.y0));
        let tile = tile.with_origin((0.0, 0.0));
        let by = carry.by * own;
        let whole = carry.place * by;
        if !paint::turns_back(by) || !paint::turns_back(whole) || !tiles.root().has_children() {
            return Vec::new();
        }
        let area = match line {
            true => p.stroke_bounding_box(),
            false => p.bounding_box(),
        };
        let Some(area) = area else {
            return Vec::new();
        };
        let area = own.inverse().transform_rect_bbox(paint::rect(area));
        let seen = whole.inverse().transform_rect_bbox(self.canvas);
        let area = area.intersect(seen);
        if area.x1 <= area.x0 || area.y1 <= area.y0 {
            return Vec::new();
        }
        let count = |from: f64, to: f64, start: f64, step: f64| {
            let first = ((from - start) / step + 1e-4).floor();
            let last = ((to - start) / step - 1e-4).ceil().max(first + 1.0);
            (first, last - first)
        };
        let (left, across) = count(area.x0, area.x1, tile.x0, tile.width());
        let (top, down) = count(area.y0, area.y1, tile.y0, tile.height());
        let copies = across * down;
        let most = f64::from(MAX_COMP_SIDE);
        if !copies.is_finite() || copies > 1e8 || self.own_left < 3 {
            self.note(What::Pattern, name);
            return Vec::new();
        }
        // As large as it is seen, in whole pixels so that the tiles meet.
        let [a, b, c, d, ..] = whole.as_coeffs();
        let pixels = |size: f64, by: f64| (size * by - 1e-3).ceil().clamp(1.0, most);
        let size = Vec2::new(
            pixels(tile.width(), a.hypot(b)),
            pixels(tile.height(), c.hypot(d)),
        );
        let to = Affine::scale_non_uniform(size.x / tile.width(), size.y / tile.height());
        let frame = Rect::new(0.0, 0.0, size.x, size.y);
        let inner = Carry {
            by: Affine::IDENTITY,
            opacity: 1.0,
            place: to,
        };
        let points = group::weight(tiles.root());
        if !self.spend(points) {
            self.note(What::Pattern, name);
            return Vec::new();
        }
        let canvas = std::mem::replace(&mut self.canvas, frame);
        let mut parts = self.group(tiles.root(), inner, 0, "");
        self.canvas = canvas;
        let near = 1e-3 * (tile.width() + tile.height());
        let fits = tiles.root().stroke_bounding_box().is_some_and(|b| {
            let b = paint::rect(b);
            b.x0 >= tile.x0 - near
                && b.y0 >= tile.y0 - near
                && b.x1 <= tile.x1 + near
                && b.y1 <= tile.y1 + near
        });
        let first = Affine::translate((left * tile.width(), top * tile.height()));
        let few = copies <= MAX_COPIES && self.spend((copies as usize).saturating_mul(points));
        let mut draft = match parts.as_mut_slice() {
            [] => return Vec::new(),
            [Part::Run(run)] if fits && few => {
                let mut run = std::mem::take(run);
                self.copied(&mut run, across, [tile.width(), 0.0], first);
                self.copied(&mut run, down, [0.0, tile.height()], Affine::IDENTITY);
                self.own_left -= 1;
                Draft::of(run, name)
            }
            [Part::Own(draft)] if fits && copies == 1.0 => {
                let mut draft = (**draft).clone();
                self.moved(&mut draft, self.names.pattern, first, 1.0);
                draft
            }
            _ => {
                if !self.room(&parts) {
                    self.note(What::Pattern, name);
                    return Vec::new();
                }
                let title = format!("{name} – {}", self.names.pattern);
                let sheet = self.nest(parts, to, frame, &title);
                let (left, top) = (left as i64, top as i64);
                let Some(draft) = self.repeated(
                    sheet,
                    size,
                    [left, top],
                    [across as i64, down as i64],
                    &title,
                ) else {
                    self.note(What::Pattern, name);
                    return Vec::new();
                };
                draft
            }
        };
        draft.name = name.to_owned();
        self.moved(&mut draft, self.names.pattern, by, 1.0);
        let mut cut = self.within(draft, p, line, carry, name);
        if opacity * carry.opacity < 1.0
            && let Some(draft) = self.one(&mut cut, Step::Opacity, carry.place, name)
        {
            draft.opacity *= opacity * carry.opacity;
        }
        cut
    }

    /// `n` copies of a run, the first of them at `first` and the next ones `step` further.
    fn copied(&mut self, run: &mut Run, n: f64, step: [f64; 2], first: Affine) {
        if n > 1.0 {
            let values = [
                (props::COPIES, Value::Scalar(n)),
                (props::POSITION, Value::Vec2(step)),
            ];
            let kind = ShapeKind::Repeat { above: false };
            let repeat = self.shape(run, self.names.pattern, kind, &values);
            // It copies what is above it.
            run.shapes.insert(0, repeat);
        }
        if n > 1.0 || first != Affine::IDENTITY {
            self.wrap(run, self.names.pattern, first, 1.0);
        }
    }

    /// A sheet of `size` pixels again and again: `n` times each way, from the tile `from` on.
    /// Its own place is that of the tile zero. None if there is no room for that many.
    fn repeated(
        &mut self,
        mut sheet: Draft,
        mut size: Vec2,
        mut from: [i64; 2],
        mut n: [i64; 2],
        name: &str,
    ) -> Option<Draft> {
        const HALF: i64 = MOST / 2;
        let most = f64::from(MAX_COMP_SIDE);
        // More than the effect makes: first a sheet of many, which is then repeated.
        while n.iter().any(|n| *n > MOST - 1) {
            let times = [0, 1].map(|i| if n[i] > MOST - 1 { MOST } else { 1 });
            let large = Vec2::new(size.x * times[0] as f64, size.y * times[1] as f64);
            if large.x > most || large.y > most || !self.room(&[]) {
                return None;
            }
            let place = sheet.place;
            sheet.place = Affine::IDENTITY;
            sheet.effects = vec![tile(size, times)];
            let shift = times.map(|t| (t / 2) as f64);
            sheet.place = Affine::translate((shift[0] * size.x, shift[1] * size.y));
            let parts = vec![Part::Own(Box::new(sheet))];
            let frame = Rect::new(0.0, 0.0, large.x, large.y);
            sheet = self.nest(parts, Affine::IDENTITY, frame, name);
            sheet.place = place;
            for i in 0..2 {
                let end = (from[i] + n[i] + times[i] - 1).div_euclid(times[i]);
                from[i] = from[i].div_euclid(times[i]);
                n[i] = end - from[i];
            }
            size = large;
        }
        let middle = [0, 1].map(|i| from[i] + n[i] / 2);
        let times = n.map(|n| (2 * (n / 2) + 1).min(2 * HALF + 1));
        let shift = Affine::translate((middle[0] as f64 * size.x, middle[1] as f64 * size.y));
        sheet.place *= shift;
        if times != [1, 1] {
            debug_assert!(matches!(sheet.body, Body::Sheet(_)));
            sheet.effects = vec![tile(size, times)];
        }
        Some(sheet)
    }
}

/// The Motion Tile effect on a layer of this size.
fn tile(size: Vec2, times: [i64; 2]) -> Made {
    let percent = |n: i64| Value::Scalar(n as f64 * 100.0);
    Made {
        kind: "motion_tile",
        values: vec![
            ("center", Value::Vec2([size.x / 2.0, size.y / 2.0])),
            ("tile_width", Value::Scalar(100.0)),
            ("tile_height", Value::Scalar(100.0)),
            ("output_width", percent(times[0])),
            ("output_height", percent(times[1])),
            ("mirror", Value::Enum(0)),
            ("phase", Value::Scalar(0.0)),
            ("rows", Value::Enum(0)),
        ],
    }
}
