// SPDX-License-Identifier: GPL-3.0-only
//! Filters of an SVG file as effects. What a filter does is worked out in [`super::graph`] as a
//! list of plates. One plate is effects on the layer itself, a shadow under the source is the
//! Drop Shadow effect, and anything more is a sheet with a layer for each plate.

use super::draft::{Body, Carry, Draft, Made, Part, Reader, Step};
use super::graph::{From, Ink, Plate, Stack, Worked, worked};
use super::{What, group, paint};
use mish_core::layer::{BlendMode, MatteMode};
use mish_core::value::Value;
use mish_vector::kurbo::{Affine, Rect, Vec2};
use usvg::filtra_types as f;

/// The radius of a blur, where it ends, in deviations.
const RADIUS: f64 = 3.0;

/// Whether anything in a filter is made of what the filter is on.
fn takes_what_it_is_on(filter: &usvg::filter::Filter) -> bool {
    let own = |i: &f::Input| matches!(i, f::Input::SourceGraphic | f::Input::SourceAlpha);
    filter.nodes().iter().any(|n| n.inputs.iter().any(own))
}

/// Whether all that a group draws is opaque.
fn opaque(g: &usvg::Group) -> bool {
    let full = |o: usvg::Opacity| o.get() >= 1.0;
    let stops = |g: &usvg::BaseGradient| g.stops().iter().all(|s| full(s.opacity()));
    let painted = |p: &usvg::Paint| match p {
        usvg::Paint::Color(_) => true,
        usvg::Paint::LinearGradient(g) => stops(g),
        usvg::Paint::RadialGradient(g) => stops(g),
        usvg::Paint::Pattern(_) => false,
    };
    g.children().iter().all(|n| match n {
        usvg::Node::Group(c) => {
            full(c.opacity()) && c.mask().is_none() && c.filters().is_empty() && opaque(c)
        }
        usvg::Node::Path(p) => {
            p.fill()
                .is_none_or(|f| full(f.opacity()) && painted(f.paint()))
                && p.stroke()
                    .is_none_or(|s| full(s.opacity()) && painted(s.paint()))
        }
        usvg::Node::Image(_) => false,
        usvg::Node::Text(t) => opaque(t.flattened()),
    })
}

/// Whether a group has one colour only.
fn plain(g: &usvg::Group) -> bool {
    fn same(p: &usvg::Paint, found: &mut Option<usvg::Color>) -> bool {
        match p {
            usvg::Paint::Color(c) => *found.get_or_insert(*c) == *c,
            _ => false,
        }
    }
    fn go(g: &usvg::Group, found: &mut Option<usvg::Color>) -> bool {
        g.children().iter().all(|n| match n {
            usvg::Node::Group(c) => go(c, found),
            usvg::Node::Path(p) => {
                p.fill().is_none_or(|f| same(f.paint(), found))
                    && p.stroke().is_none_or(|s| same(s.paint(), found))
            }
            usvg::Node::Image(_) => false,
            usvg::Node::Text(t) => go(t.flattened(), found),
        })
    }
    go(g, &mut None)
}

/// Whether anything in a group has a filter and may so be larger than its figures.
fn filtered(g: &usvg::Group) -> bool {
    let of = |n: &usvg::Node| matches!(n, usvg::Node::Group(c) if !c.filters().is_empty() || filtered(c));
    g.children().iter().any(of)
}

/// The effect has one radius. Where there are two it is there twice, across and down, which
/// comes to the same.
fn blurred(radius: [f64; 2]) -> Vec<Made> {
    let one = |radius: f64, directions: u32| Made {
        kind: "gaussian_blur",
        values: vec![
            ("radius", Value::Scalar(radius)),
            ("directions", Value::Enum(directions)),
            ("keep_shape", Value::Enum(0)),
        ],
    };
    let [across, down] = radius;
    if (across - down).abs() <= 1e-3 * across.max(down) {
        return if across > 0.03 {
            vec![one(across, 0)]
        } else {
            Vec::new()
        };
    }
    let both = [(across, 1), (down, 2)].into_iter();
    both.filter(|(r, _)| *r > 0.03)
        .map(|(r, d)| one(r, d))
        .collect()
}

impl Plate {
    /// The effects that make it of the source, where the source is `scale` larger.
    fn effects(&self, scale: [f64; 2]) -> Vec<Made> {
        let mut out = Vec::new();
        match self.ink {
            Ink::Own => {}
            Ink::Flat([r, g, b]) => out.push(Made {
                kind: "fill",
                values: vec![
                    ("color", Value::Color([r, g, b, 1.0])),
                    ("amount", Value::Scalar(100.0)),
                    ("within", Value::Enum(0)),
                    ("mask", Value::Mask(None)),
                    ("feather", Value::Scalar(0.0)),
                ],
            }),
            Ink::Mixed(rows) => {
                const NAMES: [[&str; 4]; 3] = [
                    ["red_red", "red_green", "red_blue", "red_more"],
                    ["green_red", "green_green", "green_blue", "green_more"],
                    ["blue_red", "blue_green", "blue_blue", "blue_more"],
                ];
                let all = NAMES.iter().flatten().zip(rows.iter().flatten());
                let mut values: Vec<_> = all
                    .map(|(n, v)| (*n, Value::Scalar(paint::tidy(v * 100.0))))
                    .collect();
                values.push(("one", Value::Enum(0)));
                out.push(Made {
                    kind: "channel_mixer",
                    values,
                });
            }
        }
        let radius = [0, 1].map(|i| paint::tidy(self.blur[i] * RADIUS * scale[i]));
        out.extend(blurred(radius));
        out
    }
}

impl Reader<'_> {
    /// Put a filter of the group `g` on `parts`. `full` leads from the space of the filter to
    /// that of the parts, and `place` from there to the picture.
    pub fn filter(
        &mut self,
        parts: &mut Vec<Part>,
        g: &usvg::Group,
        filter: &usvg::filter::Filter,
        full: Affine,
        place: Affine,
        name: &str,
    ) {
        if parts.is_empty() {
            return;
        }
        let Some(Worked { mut stack, light }) = worked(filter) else {
            self.note(What::Filter, name);
            // Some filters do not look at what they are on: they put something else in its
            // place. Without them there would be a box where nobody has ever seen one.
            if !takes_what_it_is_on(filter) {
                parts.clear();
            }
            return;
        };
        if stack.is_empty() {
            return parts.clear();
        }
        if light && !plain(g) {
            self.note(What::Light, name);
        }
        stack[0].mode = BlendMode::Normal;
        // A shadow that is left out under what casts it cannot be told from one that is not,
        // if nothing of it can be seen there.
        if let Some(top) = stack.last()
            && top.plain()
            && opaque(g)
        {
            for p in &mut stack {
                if p.out
                    .as_ref()
                    .is_some_and(|q| q.from == From::Source && q.is_sharp())
                {
                    p.out = None;
                }
            }
        }
        // Blurs go along the axes of a layer. If those of the filter lie otherwise on the
        // picture, the filter gets a sheet that lies as it does.
        let whole = place * full;
        let [a, b, c, d, ..] = whole.as_coeffs();
        let (wide, high) = (a.hypot(b), c.hypot(d));
        let even =
            (wide - high).abs() <= 1e-4 * wide && (a * c + b * d).abs() <= 1e-4 * wide * high;
        let level = b.abs() <= 1e-4 * wide && c.abs() <= 1e-4 * high;
        fn all(p: &Plate, f: &dyn Fn(&Plate) -> bool) -> bool {
            f(p) && p.out.as_ref().is_none_or(|q| all(q, f))
        }
        let round = stack.iter().all(|p| all(p, &|p| p.blur[0] == p.blur[1]));
        let sharp = stack.iter().all(|p| all(p, &|p| p.blur == [0.0; 2]));
        let (to, scale) = if sharp || level || (even && round) {
            (place, [wide, high])
        } else {
            let to = Affine::scale_non_uniform(wide, high) * full.inverse();
            (to, [wide, high])
        };
        let source = g.stroke_bounding_box().map(paint::rect);
        let source = source.unwrap_or(Rect::ZERO);
        let region = paint::rect(filter.rect().to_rect());
        let within = |a: Rect, b: Rect| paint::holds(b, a);
        if !filtered(g) && !within(source, region) && stack.iter().any(|p| !p.is_sharp()) {
            self.crop(parts, region, full, place, name);
        }
        // How far the plates go beyond the source.
        let mut reach = [0.0f64; 2];
        for p in &stack {
            let mut next = Some(p);
            while let Some(p) = next {
                let own = p.blur.iter().zip(p.shift);
                for (far, (blur, shift)) in reach.iter_mut().zip(own) {
                    *far = far.max(blur * RADIUS + shift.abs());
                }
                next = p.out.as_deref();
            }
        }
        let grown = source.inflate(reach[0], reach[1]);
        let cut = filtered(g) || !within(grown, region);
        // What of the source may be seen in the picture.
        let canvas = (to * place.inverse()).transform_rect_bbox(self.canvas);
        let canvas = canvas.inflate(reach[0] * scale[0] + 1.0, reach[1] * scale[1] + 1.0);
        let frame = if filtered(g) {
            canvas
        } else {
            let all = (to * full).transform_rect_bbox(source);
            canvas.intersect(all.inflate(1.0, 1.0))
        };
        if frame.x1 <= frame.x0 || frame.y1 <= frame.y0 {
            return parts.clear();
        }
        let done = self.simple(parts, &stack, to == place, scale, full, place, name)
            || self.plates(parts, filter, &stack, (to, frame, scale), full, place, name);
        if !done {
            self.note(What::Filter, name);
        } else if cut {
            self.crop(parts, region, full, place, name);
        }
    }

    /// A filter that is effects on the layer itself. False if it is not.
    #[allow(clippy::too_many_arguments)]
    fn simple(
        &mut self,
        parts: &mut Vec<Part>,
        stack: &Stack,
        straight: bool,
        scale: [f64; 2],
        full: Affine,
        place: Affine,
        name: &str,
    ) -> bool {
        let source = |p: &Plate| p.from == From::Source && p.out.is_none();
        let fits = match stack.as_slice() {
            [p] => source(p) && p.shift == [0.0; 2],
            [under, top] => {
                let [x, y] = [0, 1].map(|i| under.blur[i] * scale[i]);
                top.plain()
                    && source(under)
                    && matches!(under.ink, Ink::Flat(_))
                    && (x - y).abs() <= 1e-3 * x.max(y)
            }
            _ => false,
        };
        if !fits || !straight || self.own_left == 0 {
            return false;
        }
        // The pixels of its layer have to be those of the picture: of shapes they are.
        let [Part::Run(_) | Part::Own(_)] = parts.as_slice() else {
            return false;
        };
        if let [Part::Own(d)] = parts.as_slice() {
            let [a, b, c, e, ..] = (place * d.place).as_coeffs();
            let same = [a - 1.0, b, c, e - 1.0].iter().all(|v| v.abs() < 1e-6);
            let shapes = matches!(d.body, Body::Shapes(_));
            if !shapes && !(same && matches!(d.body, Body::Sheet(_))) {
                return false;
            }
            if !d.effects.is_empty() || d.matte.is_some() || d.opacity < 1.0 {
                return false;
            }
        }
        let Some(draft) = self.one(parts, Step::Filter, place, name) else {
            return false;
        };
        match stack.as_slice() {
            [p] => {
                draft.effects = p.effects(scale);
                draft.opacity *= p.alpha;
            }
            [under, _] => {
                let Ink::Flat([r, g, b]) = under.ink else {
                    return false;
                };
                let [a, c, d, e, ..] = (place * full).as_coeffs();
                let [x, y] = under.shift;
                let (x, y) = (a * x + d * y, c * x + e * y);
                let turn = paint::tidy(x.atan2(-y).to_degrees().rem_euclid(360.0));
                let far = paint::tidy(x.hypot(y));
                let soft = paint::tidy(under.blur[0] * RADIUS * scale[0]);
                draft.effects = vec![Made {
                    kind: "drop_shadow",
                    values: vec![
                        ("color", Value::Color([r, g, b, 1.0])),
                        ("opacity", Value::Scalar(paint::tidy(under.alpha * 100.0))),
                        ("direction", Value::Scalar(turn)),
                        ("distance", Value::Scalar(far)),
                        ("softness", Value::Scalar(soft)),
                        ("only", Value::Enum(0)),
                    ],
                }];
            }
            _ => return false,
        }
        true
    }

    /// A filter as a sheet with a layer for each plate. False if there is no room for it.
    #[allow(clippy::too_many_arguments)]
    fn plates(
        &mut self,
        parts: &mut Vec<Part>,
        filter: &usvg::filter::Filter,
        stack: &Stack,
        (to, frame, scale): (Affine, Rect, [f64; 2]),
        full: Affine,
        place: Affine,
        name: &str,
    ) -> bool {
        if self.own_left < stack.len() * 2 + 2 || !self.room(parts) {
            return false;
        }
        let uses = |p: &Plate| {
            p.from == From::Source || p.out.as_ref().is_some_and(|q| q.from == From::Source)
        };
        let source = stack.iter().any(uses).then(|| {
            let all = std::mem::take(parts);
            self.nest(all, to, frame, name)
        });
        let mut out = Vec::new();
        for p in stack {
            let Some(mut draft) = self.sheet_of(p, filter, source.as_ref(), to, scale, full, place)
            else {
                continue;
            };
            draft.opacity *= p.alpha;
            draft.blend = p.mode;
            if stack.len() == 1 {
                draft.name = name.to_owned();
            } else if !p.plain() && !name.is_empty() {
                draft.name = format!("{name} – {}", self.names.shadow);
            }
            if let Some(q) = &p.out
                && let Some(mut hole) =
                    self.sheet_of(q, filter, source.as_ref(), to, scale, full, place)
            {
                hole.opacity *= q.alpha;
                hole.name = String::new();
                draft.matte = Some(Box::new((hole, MatteMode::AlphaInverted)));
            }
            self.own_left = self.own_left.saturating_sub(1);
            out.push(Part::Own(Box::new(draft)));
        }
        if out.is_empty() {
            parts.clear();
            return true;
        }
        // One layer with nothing that has to stay among others needs no sheet.
        if out.len() > 1 {
            let canvas = self.canvas;
            let sheet = self.nest(out, place, canvas, name);
            out = vec![Part::Own(Box::new(sheet))];
        }
        *parts = out;
        true
    }

    /// The layer of one plate, without its opacity and what is cut out of it.
    #[allow(clippy::too_many_arguments)]
    fn sheet_of(
        &mut self,
        p: &Plate,
        filter: &usvg::filter::Filter,
        source: Option<&Draft>,
        to: Affine,
        scale: [f64; 2],
        full: Affine,
        place: Affine,
    ) -> Option<Draft> {
        let mut draft = match p.from {
            From::Source => source?.clone(),
            From::Region(r) => {
                let [x, y, w, h] = [r.x, r.y, r.width, r.height].map(paint::wide);
                let Ink::Flat(color) = p.ink else { return None };
                let area = Rect::new(x, y, x + w, y + h);
                let run = self.plate(area, color, full, self.names.fill);
                return Some(Draft::of(run, ""));
            }
            From::Drawn(i) => {
                let f::Primitive::Image(root) = &filter.nodes().get(i)?.primitive else {
                    return None;
                };
                if !self.spend(group::weight(root)) {
                    return None;
                }
                let inner = Carry {
                    by: full,
                    opacity: 1.0,
                    place,
                };
                let all = self.group(root, inner, 0, "");
                if all.is_empty() || !self.room(&all) {
                    return None;
                }
                let canvas = (to * place.inverse()).transform_rect_bbox(self.canvas);
                let reach = [0, 1].map(|i| p.blur[i] * RADIUS * scale[i] + 1.0);
                self.nest(all, to, canvas.inflate(reach[0], reach[1]), "")
            }
        };
        draft.effects = p.effects(scale);
        let [a, b, c, d, ..] = full.as_coeffs();
        let [x, y] = p.shift;
        let shift = Vec2::new(a * x + c * y, b * x + d * y);
        draft.place = Affine::translate(shift) * draft.place;
        Some(draft)
    }
}
