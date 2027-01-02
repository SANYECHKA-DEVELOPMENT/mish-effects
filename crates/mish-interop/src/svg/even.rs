// SPDX-License-Identifier: GPL-3.0-only
//! Masks that are the same everywhere. cairo writes the opacity of a group as one: a rectangle
//! larger than the picture, half transparent, with a filter that makes it white.

use super::{graph, paint};
use mish_vector::kurbo::{Affine, Rect, Shape};

/// How much a mask lets through in all of `area`, from 0 to 1. None if that is not one number.
pub(super) fn mask(m: &usvg::Mask, area: Rect) -> Option<f64> {
    if area.x1 <= area.x0
        || area.y1 <= area.y0
        || !paint::holds(paint::rect(m.rect().to_rect()), area)
    {
        return None;
    }
    let inner = m.mask().map_or(Some(1.0), |m| mask(m, area))?;
    let [r, g, b, alpha] = group(m.root(), Affine::IDENTITY, area)?;
    let light = match m.kind() {
        usvg::MaskType::Alpha => 1.0,
        // Light is counted otherwise there, which makes no difference to black and white.
        usvg::MaskType::Luminance
            if m.color_interpolation() == usvg::ColorInterpolation::LinearRGB =>
        {
            let same = |v: f64| [r, g, b].iter().all(|c| (c - v).abs() < 1e-3);
            match (same(0.0), same(1.0)) {
                (true, _) => 0.0,
                (_, true) => 1.0,
                _ => return None,
            }
        }
        usvg::MaskType::Luminance => 0.2125 * r + 0.7154 * g + 0.0721 * b,
    };
    Some((inner * alpha * light).clamp(0.0, 1.0))
}

/// The colour that a group has in all of `area`, straight and with its alpha. `by` leads from
/// where the group is to where the area is.
fn group(g: &usvg::Group, by: Affine, area: Rect) -> Option<[f64; 4]> {
    let by = by * paint::affine(g.transform());
    let same = g.blend_mode() == usvg::BlendMode::Normal;
    if !same || g.clip_path().is_some() || g.mask().is_some() || !paint::turns_back(by) {
        return None;
    }
    let mut all = [0.0; 4];
    for node in g.children() {
        let next = match node {
            usvg::Node::Group(c) => group(c, by, area)?,
            usvg::Node::Path(p) => path(p, by, area)?,
            usvg::Node::Image(_) | usvg::Node::Text(_) => return None,
        };
        all = paint::above(next, all);
    }
    let own = by.inverse().transform_rect_bbox(area);
    for f in g.filters() {
        all = graph::evenly(f, all, own)?;
    }
    all[3] *= paint::part(g.opacity());
    Some(all)
}

/// The colour of a rectangle that covers the area.
fn path(p: &usvg::Path, by: Affine, area: Rect) -> Option<[f64; 4]> {
    if !p.is_visible() {
        return Some([0.0; 4]);
    }
    let fill = p.fill()?;
    if p.stroke().is_some() {
        return None;
    }
    let usvg::Paint::Color(c) = fill.paint() else {
        return None;
    };
    let [a, b, d, e, ..] = by.as_coeffs();
    let level = (b == 0.0 && d == 0.0) || (a == 0.0 && e == 0.0);
    let outline = paint::path(p.data());
    let frame = outline.bounding_box();
    let near = 1e-4 * frame.area();
    let whole = (outline.area().abs() - frame.area()).abs() <= near && p.data().len() <= 7;
    if !level || !whole || !paint::holds(by.transform_rect_bbox(frame), area) {
        return None;
    }
    let part = |v: u8| f64::from(v) / 255.0;
    let alpha = paint::part(fill.opacity());
    Some([part(c.red), part(c.green), part(c.blue), alpha])
}
