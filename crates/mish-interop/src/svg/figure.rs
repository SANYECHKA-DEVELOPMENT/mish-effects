// SPDX-License-Identifier: GPL-3.0-only
//! A figure of an SVG file as a group of shapes.

use super::draft::{Carry, Part, Reader, Run};
use super::paint;
use mish_core::drawing::{FillRule, PaintKind, Shape, ShapeKind};
use mish_core::layer::props;
use mish_core::value::{BezierPath, Value};
use mish_vector::geometry::to_beziers;
use mish_vector::kurbo::{Affine, Rect};

fn rule(p: &usvg::Path) -> FillRule {
    match p.fill().map(usvg::Fill::rule) {
        Some(usvg::FillRule::EvenOdd) => FillRule::EvenOdd,
        _ => FillRule::NonZero,
    }
}

impl Reader<'_> {
    /// A figure, its name given to it if it has none. What is painted with a pattern is a part
    /// of its own, under or over the rest.
    pub fn figure(&mut self, p: &usvg::Path, carry: Carry, name: &str) -> Vec<Part> {
        let nothing = p.fill().is_none() && p.stroke().is_none();
        if !p.is_visible() || nothing || p.data().len() < 2 {
            return Vec::new();
        }
        let name = if name.is_empty() {
            self.unnamed += 1;
            format!("{} {}", self.names.shape, self.unnamed)
        } else {
            name.to_owned()
        };
        let filled = p.fill().and_then(|f| match f.paint() {
            usvg::Paint::Pattern(t) => Some((t.clone(), paint::part(f.opacity()))),
            _ => None,
        });
        let lined = p.stroke().and_then(|s| match s.paint() {
            usvg::Paint::Pattern(t) => Some((t.clone(), paint::part(s.opacity()))),
            _ => None,
        });
        let plain = self.plain(p, carry, &name).map(Part::Run);
        if filled.is_none() && lined.is_none() {
            return plain.into_iter().collect();
        }
        let mut of = |tiles: Option<(std::sync::Arc<usvg::Pattern>, f64)>, line| match tiles {
            Some((tiles, opacity)) => self.tiled(p, &tiles, opacity, line, carry, &name),
            None => Vec::new(),
        };
        let fill = of(filled, false);
        let stroke = of(lined, true);
        let (first, last) = match p.paint_order() {
            usvg::PaintOrder::FillAndStroke => (fill, stroke),
            usvg::PaintOrder::StrokeAndFill => (stroke, fill),
        };
        first.into_iter().chain(plain).chain(last).collect()
    }

    /// The inside of a path, or the line along it, in one colour: to cut something else by.
    pub fn stamp(&mut self, p: &usvg::Path, line: bool, carry: Carry) -> Option<Run> {
        let white = Value::Color([1.0; 4]);
        let mut run = Run::default();
        let mut shapes = Vec::new();
        for c in to_beziers(&paint::path(p.data())) {
            let values = [(props::PATH, Value::Path(c))];
            shapes.push(self.shape(&mut run, self.names.path, ShapeKind::Path, &values));
        }
        if line {
            let lined = paint::line(self, p.stroke()?, p.id());
            for mut values in lined.strokes.iter().cloned() {
                values.push((props::COLOR, white.clone()));
                let kind = lined.kind(PaintKind::Color);
                shapes.push(self.shape(&mut run, self.names.stroke, kind, &values));
            }
        } else {
            let kind = ShapeKind::Fill {
                paint: PaintKind::Color,
                rule: rule(p),
            };
            let values = [(props::COLOR, white)];
            shapes.push(self.shape(&mut run, self.names.fill, kind, &values));
        }
        shapes.reverse();
        run.shapes = shapes;
        run.brushes = 1;
        self.wrap(&mut run, self.names.mask, carry.by, 1.0);
        Some(run)
    }

    /// A rectangle in one colour.
    pub fn plate(&mut self, r: Rect, color: [f64; 3], by: Affine, name: &str) -> Run {
        let mut run = Run::default();
        let outline = [(props::PATH, Value::Path(paint::boxed(r, by)))];
        let path = self.shape(&mut run, self.names.path, ShapeKind::Path, &outline);
        let kind = ShapeKind::Fill {
            paint: PaintKind::Color,
            rule: FillRule::NonZero,
        };
        let [r, g, b] = color;
        let values = [(props::COLOR, Value::Color([r, g, b, 1.0]))];
        let fill = self.shape(&mut run, self.names.fill, kind, &values);
        run.shapes = vec![fill, path];
        run.brushes = 1;
        self.wrap(&mut run, name, Affine::IDENTITY, 1.0);
        run
    }

    /// A figure as a group with its paths, its stroke and its fill.
    fn plain(&mut self, p: &usvg::Path, carry: Carry, name: &str) -> Option<Run> {
        let outlines = to_beziers(&paint::path(p.data()));
        if outlines.is_empty() {
            return None;
        }
        let fill = p.fill().and_then(|f| {
            let opacity = paint::part(f.opacity());
            paint::painted(self, f.paint(), opacity, p.id(), false)
        });
        let stroke = p.stroke().and_then(|s| {
            let opacity = paint::part(s.opacity());
            paint::painted(self, s.paint(), opacity, p.id(), true)
                .map(|painted| (painted, paint::line(self, s, p.id())))
        });
        if fill.is_none() && stroke.is_none() {
            return None;
        }
        let mut run = Run::default();
        let names = self.names;
        let paths = |r: &mut Reader<'_>, run: &mut Run, by: Option<Affine>| -> Vec<Shape> {
            let one = |c: &BezierPath| {
                let c = by.map_or_else(|| c.clone(), |by| paint::moved(c, by));
                [(props::PATH, Value::Path(c))]
            };
            let made = outlines
                .iter()
                .map(|c| r.shape(run, names.path, ShapeKind::Path, &one(c)));
            made.collect()
        };
        let brush = |r: &mut Reader<'_>, run: &mut Run, name: &str, kind, values: &[_]| {
            run.brushes += 1;
            r.shape(run, name, kind, values)
        };
        let fill_kind = |f: &paint::Painted| ShapeKind::Fill {
            paint: f.kind,
            rule: rule(p),
        };
        let fill_first = p.paint_order() == usvg::PaintOrder::FillAndStroke;
        let mut place = carry.by;
        // From the top: the paths, and below them what paints them.
        let mut items: Vec<Shape> = Vec::new();
        match (&fill, &stroke) {
            // A gradient that is round only in a space of its own: the paths go there with
            // it. A stroke would be pulled out of shape there, so it has the paths once more.
            (Some(f), Some((s, line))) if f.stretch.is_some() => {
                let by = f.stretch.unwrap_or_default();
                let mut inner = Run::default();
                let mut in_it = paths(self, &mut inner, Some(by.inverse()));
                in_it.push(brush(self, &mut inner, names.fill, fill_kind(f), &f.values));
                inner.shapes = in_it.into_iter().rev().collect();
                self.wrap(&mut inner, names.fill, by, 1.0);
                let mut outer = Run::default();
                let mut in_it = paths(self, &mut outer, None);
                let kind = line.kind(s.kind);
                for one in &line.strokes {
                    let values = [s.values.clone(), one.clone()].concat();
                    in_it.push(brush(self, &mut outer, names.stroke, kind.clone(), &values));
                }
                outer.shapes = in_it.into_iter().rev().collect();
                self.wrap(&mut outer, names.stroke, Affine::IDENTITY, 1.0);
                let (top, bottom) = if fill_first {
                    (outer, inner)
                } else {
                    (inner, outer)
                };
                for part in [top, bottom] {
                    items.extend(part.shapes.iter().cloned());
                    run.append(Run {
                        shapes: Vec::new(),
                        ..part
                    });
                }
            }
            _ => {
                let stretch = fill.as_ref().and_then(|f| f.stretch);
                if let Some(by) = stretch {
                    place = carry.by * by;
                }
                items = paths(self, &mut run, stretch.map(|by| by.inverse()));
                let fill = fill
                    .as_ref()
                    .map(|f| brush(self, &mut run, names.fill, fill_kind(f), &f.values));
                let mut strokes = Vec::new();
                if let Some((s, line)) = &stroke {
                    for one in &line.strokes {
                        let values = [s.values.clone(), one.clone()].concat();
                        let kind = line.kind(s.kind);
                        strokes.push(brush(self, &mut run, names.stroke, kind, &values));
                    }
                }
                let fill = Vec::from_iter(fill);
                // The one that is drawn last is the upper one.
                let (upper, lower) = if fill_first {
                    (strokes, fill)
                } else {
                    (fill, strokes)
                };
                items.extend(upper);
                items.extend(lower);
            }
        }
        // `wrap` takes the order of the file.
        items.reverse();
        run.shapes = items;
        self.wrap(&mut run, name, place, carry.opacity);
        Some(run)
    }
}
