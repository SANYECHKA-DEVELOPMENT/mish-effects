// SPDX-License-Identifier: GPL-3.0-only
//! What a filter of an SVG file comes to.
//!
//! A filter is a graph of steps. Most of those that programs write come to a few pictures on
//! top of each other, each of them the source blurred, moved and in another colour: that is
//! what is worked out here, step by step, as a list of [`Plate`]s.

use super::paint;
use mish_core::layer::BlendMode;
use mish_vector::kurbo::Rect;
use usvg::filtra_types as f;

/// A filter that comes to more plates than this is not kept.
const MAX_PLATES: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum From {
    Source,
    /// A rectangle full of colour.
    Region(f::Rect),
    /// What the step of this number shows, a picture or a part of the file.
    Drawn(usize),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Ink {
    Own,
    Flat([f64; 3]),
    /// Red, green and blue, each from red, green and blue and a number.
    Mixed([[f64; 4]; 3]),
}

/// One picture of those that a filter puts on top of each other.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Plate {
    pub from: From,
    pub ink: Ink,
    pub alpha: f64,
    /// Deviations across and down.
    pub blur: [f64; 2],
    pub shift: [f64; 2],
    pub mode: BlendMode,
    /// It is seen only where this one is not.
    pub out: Option<Box<Plate>>,
}

impl Plate {
    fn new(from: From, ink: Ink) -> Plate {
        Plate {
            from,
            ink,
            alpha: 1.0,
            blur: [0.0; 2],
            shift: [0.0; 2],
            mode: BlendMode::Normal,
            out: None,
        }
    }

    /// The source as it is.
    pub fn plain(&self) -> bool {
        *self == Plate::new(From::Source, Ink::Own)
    }

    pub fn is_sharp(&self) -> bool {
        self.blur == [0.0; 2] && self.shift == [0.0; 2]
    }
}

/// From the bottom.
pub(super) type Stack = Vec<Plate>;

/// What a filter comes to.
pub(super) struct Worked {
    pub stack: Stack,
    /// Colours are mixed as light somewhere.
    pub light: bool,
}

fn encoded(v: f64) -> f64 {
    let v = v.clamp(0.0, 1.0);
    match v <= 0.003_130_8 {
        true => v * 12.92,
        false => 1.055 * v.powf(1.0 / 2.4) - 0.055,
    }
}

/// None if the filter does something that no effect here does.
pub(super) fn worked(filter: &usvg::filter::Filter) -> Option<Worked> {
    let areas = filter.subregions();
    let mut done: Vec<Stack> = Vec::new();
    let mut light = false;
    for (i, node) in filter.nodes().iter().enumerate() {
        let linear = node.color_interpolation != f::ColorInterpolation::Srgb;
        let input = |n: usize| -> Option<Stack> {
            Some(match node.inputs.get(n)? {
                f::Input::SourceGraphic => vec![Plate::new(From::Source, Ink::Own)],
                f::Input::SourceAlpha => vec![Plate::new(From::Source, Ink::Flat([0.0; 3]))],
                f::Input::Result(n) => done.get(*n)?.clone(),
            })
        };
        let single = |n: usize| -> Option<Option<Plate>> {
            let mut stack = input(n)?;
            (stack.len() <= 1).then(|| stack.pop())
        };
        // A step that looks at a part of the picture only.
        let whole = |a: &f::Rect, r: &f::Rect| {
            let near = 1e-3 * (r.width + r.height);
            a.x <= r.x + near
                && a.y <= r.y + near
                && a.x + a.width >= r.x + r.width - near
                && a.y + a.height >= r.y + r.height - near
        };
        let free = matches!(
            node.primitive,
            f::Primitive::Flood(_) | f::Primitive::Image(_)
        );
        if !free && !whole(&areas[i], &filter.region) {
            return None;
        }
        let stack = match &node.primitive {
            f::Primitive::GaussianBlur(b) => {
                if b.edge_mode != f::EdgeMode::None {
                    return None;
                }
                let mut stack = input(0)?;
                let by = [b.std_dev_x, b.std_dev_y].map(paint::wide);
                if by != [0.0; 2] {
                    if stack.len() > 1 {
                        return None;
                    }
                    for p in &mut stack {
                        if p.out.is_some() || p.mode != BlendMode::Normal {
                            return None;
                        }
                        light |= linear && !matches!(p.ink, Ink::Flat(_));
                        for (own, by) in p.blur.iter_mut().zip(by) {
                            *own = own.hypot(by);
                        }
                    }
                }
                stack
            }
            f::Primitive::Offset(o) => {
                let mut stack = input(0)?;
                let by = [o.dx, o.dy].map(paint::wide);
                for p in &mut stack {
                    let mut next = Some(p);
                    while let Some(p) = next {
                        p.shift = [p.shift[0] + by[0], p.shift[1] + by[1]];
                        next = p.out.as_deref_mut();
                    }
                }
                stack
            }
            f::Primitive::Flood(c) => flood(c.color, c.opacity, areas[i]),
            f::Primitive::Merge(_) => {
                let mut all = Vec::new();
                for n in 0..node.inputs.len() {
                    all.extend(input(n)?);
                }
                all
            }
            f::Primitive::Blend(b) => {
                let (top, bottom) = (input(0)?, input(1)?);
                let mode = blend(b.mode);
                if mode != BlendMode::Normal {
                    light |= linear;
                }
                over(top, bottom, mode)?
            }
            f::Primitive::Composite(c) => composite(c.operator, input(0)?, input(1)?)?,
            f::Primitive::ColorMatrix(m) => {
                let m = matrix(*m)?;
                match single(0)? {
                    Some(p) => colored(p, &m, linear, filter.region, &mut light)?,
                    None => colored_nothing(&m, linear, filter.region),
                }
            }
            f::Primitive::ComponentTransfer(t) => {
                let mut m = [0.0; 20];
                let channels = [&t.red, &t.green, &t.blue, &t.alpha];
                for (i, c) in channels.into_iter().enumerate() {
                    let [by, more] = match c {
                        f::TransferFunction::Identity => [1.0, 0.0],
                        f::TransferFunction::Linear { slope, intercept } => [*slope, *intercept],
                        f::TransferFunction::Table(t) => match t.as_slice() {
                            [] => [1.0, 0.0],
                            [all] => [0.0, *all],
                            [from, to] => [to - from, *from],
                            _ => return None,
                        },
                        _ => return None,
                    };
                    m[i * 5 + i] = paint::wide(by);
                    m[i * 5 + 4] = paint::wide(more);
                }
                match single(0)? {
                    Some(p) => colored(p, &m, linear, filter.region, &mut light)?,
                    None => colored_nothing(&m, linear, filter.region),
                }
            }
            f::Primitive::DropShadow(s) => {
                let Some(p) = single(0)? else {
                    done.push(Vec::new());
                    continue;
                };
                if p.out.is_some() {
                    return None;
                }
                let mut under = p.clone();
                let c = s.color;
                under.ink = Ink::Flat([c.r, c.g, c.b].map(paint::wide));
                under.alpha *= paint::wide(c.a * s.opacity);
                let by = [s.std_dev_x, s.std_dev_y].map(paint::wide);
                under.blur = [0, 1].map(|i| under.blur[i].hypot(by[i]));
                under.shift[0] += paint::wide(s.dx);
                under.shift[1] += paint::wide(s.dy);
                vec![under, p]
            }
            f::Primitive::Image(_) => vec![Plate::new(From::Drawn(i), Ink::Own)],
            _ => return None,
        };
        if stack.len() > MAX_PLATES {
            return None;
        }
        done.push(stack);
    }
    let stack = done.pop()?;
    Some(Worked { stack, light })
}

fn flood(c: f::Color, opacity: f32, area: f::Rect) -> Stack {
    let mut p = Plate::new(
        From::Region(area),
        Ink::Flat([c.r, c.g, c.b].map(paint::wide)),
    );
    p.alpha = paint::wide(c.a * opacity);
    if p.alpha <= 0.0 { Vec::new() } else { vec![p] }
}

fn over(top: Stack, mut bottom: Stack, mode: BlendMode) -> Option<Stack> {
    if mode == BlendMode::Normal || bottom.is_empty() {
        bottom.extend(top);
        return Some(bottom);
    }
    let mut top = top.into_iter();
    if let Some(mut p) = top.next() {
        if top.next().is_some() || p.mode != BlendMode::Normal {
            return None;
        }
        p.mode = mode;
        bottom.push(p);
    }
    Some(bottom)
}

/// `a` where `b` is.
fn inside(mut a: Stack, mut b: Stack) -> Option<Stack> {
    let (Some(p), Some(q)) = (a.pop(), b.pop()) else {
        return Some(Vec::new());
    };
    if !a.is_empty() || !b.is_empty() {
        return None;
    }
    let full = |p: &Plate| matches!(p.from, From::Region(_)) && p.out.is_none();
    if full(&p) {
        return Some(vec![Plate {
            ink: p.ink,
            alpha: p.alpha * q.alpha,
            ..q
        }]);
    }
    if full(&q) {
        return Some(vec![Plate {
            alpha: p.alpha * q.alpha,
            ..p
        }]);
    }
    // Both are the source where it is: only its edges would be thinner.
    let same = |p: &Plate| p.from == From::Source && p.is_sharp();
    (same(&p) && same(&q) && q.out.is_none()).then(|| {
        vec![Plate {
            alpha: p.alpha * q.alpha,
            ..p
        }]
    })
}

/// `a` where `b` is not.
fn outside(mut a: Stack, mut b: Stack) -> Option<Stack> {
    let Some(mut p) = a.pop() else {
        return Some(Vec::new());
    };
    let Some(q) = b.pop() else {
        return Some(vec![p]);
    };
    if !a.is_empty() || !b.is_empty() || p.out.is_some() || q.out.is_some() {
        return None;
    }
    p.out = Some(Box::new(q));
    Some(vec![p])
}

fn composite(operator: f::CompositeOperator, a: Stack, b: Stack) -> Option<Stack> {
    use f::CompositeOperator as O;
    match operator {
        O::Over => over(a, b, BlendMode::Normal),
        O::In => inside(a, b),
        O::Out => outside(a, b),
        O::Atop => {
            let on = inside(a, b.clone())?;
            over(on, b, BlendMode::Normal)
        }
        O::Lighter => over(a, b, BlendMode::Add),
        O::Xor => None,
        O::Arithmetic { k1, k2, k3, k4 } => match [k1, k2, k3, k4] {
            [0.0, 1.0, 1.0, 0.0] => over(a, b, BlendMode::Add),
            [0.0, -1.0, 1.0, 0.0] => outside(b, a),
            [0.0, 1.0, -1.0, 0.0] => outside(a, b),
            [0.0, 1.0, 0.0, 0.0] => Some(a),
            [0.0, 0.0, 1.0, 0.0] => Some(b),
            [1.0, 0.0, 0.0, 0.0] => inside(a, b),
            _ => None,
        },
    }
}

fn blend(mode: f::BlendMode) -> BlendMode {
    use f::BlendMode as B;
    match mode {
        B::Normal => BlendMode::Normal,
        B::Multiply => BlendMode::Multiply,
        B::Screen => BlendMode::Screen,
        B::Overlay => BlendMode::Overlay,
        B::Darken => BlendMode::Darken,
        B::Lighten => BlendMode::Lighten,
        B::ColorDodge => BlendMode::ColorDodge,
        B::ColorBurn => BlendMode::ColorBurn,
        B::HardLight => BlendMode::HardLight,
        B::SoftLight => BlendMode::SoftLight,
        B::Difference => BlendMode::Difference,
        B::Exclusion => BlendMode::Exclusion,
        B::Hue => BlendMode::Hue,
        B::Saturation => BlendMode::Saturation,
        B::Color => BlendMode::Color,
        B::Luminosity => BlendMode::Luminosity,
    }
}

/// The numbers of a matrix of colours, as the recommendation has them.
fn matrix(m: f::ColorMatrix) -> Option<[f64; 20]> {
    const GREY: [f64; 3] = [0.213, 0.715, 0.072];
    let of = |rows: [[f64; 3]; 3]| {
        let mut out = [0.0; 20];
        for (i, row) in rows.iter().enumerate() {
            out[i * 5..i * 5 + 3].copy_from_slice(row);
        }
        out[18] = 1.0;
        out
    };
    let one = |i: usize, j: usize| f64::from(u8::from(i == j));
    Some(match m {
        f::ColorMatrix::Matrix(m) => m.map(paint::wide),
        f::ColorMatrix::Saturate(s) => {
            let s = paint::wide(s);
            of([0, 1, 2].map(|i| [0, 1, 2].map(|j| GREY[j] * (1.0 - s) + one(i, j) * s)))
        }
        f::ColorMatrix::HueRotate(angle) => {
            const SIN: [[f64; 3]; 3] = [
                [-0.213, -0.715, 0.928],
                [0.143, 0.140, -0.283],
                [-0.787, 0.715, 0.072],
            ];
            let (sin, cos) = paint::wide(angle).to_radians().sin_cos();
            of([0, 1, 2].map(|i| {
                [0, 1, 2].map(|j| GREY[j] + cos * (one(i, j) - GREY[j]) + sin * SIN[i][j])
            }))
        }
        f::ColorMatrix::LuminanceToAlpha => return None,
    })
}

/// The colour that a matrix gives where there is nothing.
fn colored_nothing(m: &[f64; 20], linear: bool, region: f::Rect) -> Stack {
    let alpha = m[19].clamp(0.0, 1.0);
    if alpha <= 0.0 {
        return Vec::new();
    }
    let ink = Ink::Flat(constant(m, linear));
    vec![Plate {
        alpha,
        ..Plate::new(From::Region(region), ink)
    }]
}

fn constant(m: &[f64; 20], linear: bool) -> [f64; 3] {
    let end = |v: f64| {
        if linear {
            encoded(v)
        } else {
            v.clamp(0.0, 1.0)
        }
    };
    [m[4], m[9], m[14]].map(end)
}

/// A plate after a matrix of colours.
fn colored(
    mut p: Plate,
    m: &[f64; 20],
    linear: bool,
    region: f::Rect,
    light: &mut bool,
) -> Option<Stack> {
    let none = |v: &f64| v.abs() < 1e-6;
    if p.mode != BlendMode::Normal || !m[15..18].iter().all(none) {
        return None;
    }
    let rows = [0, 5, 10].map(|i| [m[i], m[i + 1], m[i + 2], m[i + 4]]);
    let flat = rows.iter().all(|r| r[..3].iter().all(none));
    // A colour that depends on how opaque something is.
    if ![m[3], m[8], m[13]].iter().all(none) {
        return None;
    }
    let identity = [0, 1, 2]
        .iter()
        .all(|i| (0..4).all(|j| none(&(rows[*i][j] - f64::from(u8::from(*i == j))))));
    if !identity {
        let times = |a: [[f64; 4]; 3], b: [[f64; 4]; 3]| {
            a.map(|r| {
                let of = |j: usize| (0..3).map(|k| r[k] * b[k][j]).sum::<f64>();
                [of(0), of(1), of(2), of(3) + r[3]]
            })
        };
        p.ink = match p.ink {
            _ if flat => Ink::Flat(constant(m, linear)),
            Ink::Flat(c) => {
                let c = if linear { c.map(decoded) } else { c };
                let of = |r: [f64; 4]| r[0] * c[0] + r[1] * c[1] + r[2] * c[2] + r[3];
                let c = rows.map(of);
                Ink::Flat(c.map(|v| {
                    if linear {
                        encoded(v)
                    } else {
                        v.clamp(0.0, 1.0)
                    }
                }))
            }
            Ink::Own => Ink::Mixed(rows),
            Ink::Mixed(own) => Ink::Mixed(times(rows, own)),
        };
        if let Ink::Mixed(rows) = p.ink {
            *light |= linear;
            // More than the effect does.
            if rows.iter().flatten().any(|v| v.abs() > 2.0) {
                return None;
            }
        }
    }
    let (by, more) = (m[18], m[19]);
    if none(&more) && by > 0.0 {
        // Many times as opaque: all of it is, but for the outermost edge.
        p.alpha = (p.alpha * by).min(1.0);
        return Some(vec![p]);
    }
    let Ink::Flat(_) = p.ink else { return None };
    let all = Plate::new(From::Region(region), p.ink);
    if none(&by) {
        let alpha = more.clamp(0.0, 1.0);
        return Some(if alpha > 0.0 {
            vec![Plate { alpha, ..all }]
        } else {
            Vec::new()
        });
    }
    if none(&(by + 1.0)) && none(&(more - 1.0)) && p.out.is_none() {
        return Some(vec![Plate {
            out: Some(Box::new(p)),
            ..all
        }]);
    }
    None
}

fn decoded(v: f64) -> f64 {
    match v <= 0.040_45 {
        true => v / 12.92,
        false => ((v + 0.055) / 1.055).powf(2.4),
    }
}

/// What a filter makes of an area that is full of `own`, straight red, green, blue and alpha.
/// None if the area is not one colour then.
pub(super) fn evenly(filter: &usvg::filter::Filter, own: [f64; 4], area: Rect) -> Option<[f64; 4]> {
    fn of(p: &Plate, own: [f64; 4], area: Rect) -> Option<[f64; 4]> {
        let full = match p.from {
            From::Source => true,
            From::Region(r) => {
                let [x, y, w, h] = [r.x, r.y, r.width, r.height].map(paint::wide);
                paint::holds(Rect::new(x, y, x + w, y + h), area)
            }
            From::Drawn(_) => false,
        };
        if !full || !p.is_sharp() || p.mode != BlendMode::Normal {
            return None;
        }
        let [r, g, b] = match p.ink {
            Ink::Own => [own[0], own[1], own[2]],
            Ink::Flat(c) => c,
            Ink::Mixed(_) => return None,
        };
        let mut alpha = p.alpha;
        if p.from == From::Source {
            alpha *= own[3];
        }
        if let Some(q) = &p.out {
            alpha *= 1.0 - of(q, own, area)?[3];
        }
        Some([r, g, b, alpha])
    }
    let region = paint::rect(filter.rect().to_rect());
    if !paint::holds(region, area) {
        return None;
    }
    let all = worked(filter)?.stack;
    all.iter().try_fold([0.0; 4], |under, p| {
        Some(paint::above(of(p, own, area)?, under))
    })
}
