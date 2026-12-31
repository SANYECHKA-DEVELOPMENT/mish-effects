// SPDX-License-Identifier: GPL-3.0-only
//! The letters of a text as masks: of a layer in its place that is filled with its colour.

use crate::i18n::{tr, trf};
use crate::items::FILL;
use mish_anim::time::layer_time;
use mish_core::drawing::{Mask, MaskMode, Shape, ShapeKind};
use mish_core::layer::{Switch, props};
use mish_core::property::{PropGroup, PropNode, Property};
use mish_core::value::Value;
use mish_core::{Command, Id, Layer, LayerKind, LayerRef, Project};
use mish_render::vector::{LetterShape, letter_shapes};
use mish_vector::geometry::{bezier, to_beziers};
use mish_vector::kurbo::{
    BezPath, ParamCurve, ParamCurveArclen, ParamCurveDeriv, Rect, Shape as _,
};

/// Commands that make a layer in the place of a text, filled with the colour of its first letter,
/// with a mask for every contour of its letters, as they are in frame `frame` of the
/// composition, and hide the text. Lines along the letters are left out. Transform, effects
/// and times are those of the text: the new layer has the same space, with a rectangle around
/// the letters in it. None if there are no letters. Also the new layer, and whether all of the
/// text's look went into it. `drawn` is as for
/// [`super::text_shapes::to_shapes`].
pub fn to_masks(
    p: &Project,
    at: LayerRef,
    frame: i64,
    drawn: Option<&Layer>,
) -> Option<(Vec<Command>, Id, bool)> {
    let c = p.comp(at.comp)?;
    let l = c.layers.get(&at.layer)?;
    let LayerKind::Text { text, .. } = &drawn.unwrap_or(l).kind else {
        return None;
    };
    let tau = layer_time(l, c.settings.frame_rate.frame_to_time(frame));
    let letters = letter_shapes(drawn.unwrap_or(l), text, tau);
    let first = letters.first()?;
    let around = letters.iter().map(|l| l.path.bounding_box());
    let around = around.reduce(|a, b| a.union(b))?;
    let id = p.peek_id();
    let mut next = id.0 + 1;
    let mut new = Layer {
        name: trf("text-masks-name", &[("name", l.name.as_str().into())]),
        kind: LayerKind::Shape,
        text_path: None,
        trackers: Default::default(),
        ..l.clone()
    };
    new.animators.clear();
    for name in [props::TEXT, props::ANIMATORS] {
        new.props.0.remove(name);
    }
    let [r, g, b, _] = first.fill;
    fill(&mut new, around, [r, g, b, 1.0], &mut next);
    // What the text was cut with cuts the letters.
    let own = std::mem::take(&mut new.masks);
    let mut all = match new.props.0.remove(props::MASKS) {
        Some(PropNode::Group(g)) => g,
        _ => PropGroup::default(),
    };
    for (n, letter) in letters.iter().enumerate() {
        let end = mish_text::Step::Letter.next(text, letter.byte);
        for (path, mode) in contours(letter) {
            let mut mask = Mask::new(Id(next), &text[letter.byte..end]);
            next += 1;
            mask.mode = mode;
            mask.label = (n % 8) as u8 + 1;
            let mut group = Mask::props(path);
            if mode == MaskMode::Add {
                let faded = Property::new(Value::Scalar(letter.fill[3] * 100.0));
                group.insert(&[props::OPACITY.to_owned()], faded);
            }
            all.0.insert(mask.id.0.to_string(), PropNode::Group(group));
            new.masks.push_back(mask);
        }
    }
    let lined = |l: &LetterShape| l.width > 0.0 && l.stroke[3] > 0.0;
    let same = |l: &LetterShape| l.fill[..3] == first.fill[..3];
    let mut whole = letters.iter().all(|l| !lined(l) && same(l));
    let mut cuts = own.clone();
    if within(cuts.iter_mut()) {
        new.masks.append(cuts);
    } else {
        whole = false;
        for m in &own {
            all.0.remove(&m.id.0.to_string());
        }
    }
    new.props
        .0
        .insert(props::MASKS.to_owned(), PropNode::Group(all));
    let index = c.order.iter().position(|o| *o == at.layer)?;
    let add = Command::AddLayer {
        comp: at.comp,
        id,
        index,
        layer: Box::new(new),
    };
    let hide = Command::SetSwitch {
        at,
        switch: Switch::Visible,
        on: false,
    };
    Some((vec![add, hide], id, whole))
}

/// A rectangle of this colour around the letters, with room for them to grow.
fn fill(l: &mut Layer, around: Rect, color: [f64; 4], next: &mut u64) {
    let room = around.height() / 2.0 + 10.0;
    let r = around.inflate(room, room);
    let mut shapes = PropGroup::default();
    let mut add = |name: &str, kind: ShapeKind, own: &[(&str, Value)]| {
        let shape = Shape::new(Id(*next), tr(name), kind);
        *next += 1;
        let mut group = shape.kind.props();
        for (n, v) in own {
            if let Some(p) = group.get_mut(&[(*n).to_owned()]) {
                p.value = v.clone();
            }
        }
        shapes
            .0
            .insert(shape.id.0.to_string(), PropNode::Group(group));
        l.shapes.push_back(shape);
    };
    let middle = r.center();
    let own = [
        (props::SIZE, Value::Vec2([r.width(), r.height()])),
        (props::POSITION, Value::Vec2([middle.x, middle.y])),
    ];
    add("shape-rectangle", ShapeKind::Rectangle, &own);
    add("shape-fill", FILL, &[(props::COLOR, Value::Color(color))]);
    let shapes = PropNode::Group(shapes);
    l.props.0.insert(props::SHAPES.to_owned(), shapes);
}

/// The contours of a letter, the largest one first, each with what it does: a hole takes away
/// what the one around it has put there.
fn contours(letter: &LetterShape) -> Vec<(mish_core::value::BezierPath, MaskMode)> {
    let mut all: Vec<_> = to_beziers(&letter.path)
        .into_iter()
        .map(|p| {
            let own = bezier(&p);
            let mode = match is_filled(&own, &letter.path) {
                true => MaskMode::Add,
                false => MaskMode::Subtract,
            };
            (own.area().abs(), p, mode)
        })
        .filter(|(area, _, _)| *area > 0.0)
        .collect();
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    all.into_iter().map(|(_, p, mode)| (p, mode)).collect()
}

/// Whether the letter is filled right inside of this contour of it. Asked along all of its
/// lines, for what is inside is not found everywhere: near the top of an arc it is lost.
fn is_filled(contour: &BezPath, letter: &BezPath) -> bool {
    let size = contour.bounding_box();
    let near = size.width().min(size.height()) * 5e-3;
    let mut filled = 0.0;
    for s in contour.segments() {
        let long = s.arclen(0.01);
        let s = s.to_cubic();
        for t in [0.2, 0.5, 0.8] {
            let (at, way) = (s.eval(t), s.deriv().eval(t).to_vec2());
            if way.hypot() <= 0.0 {
                continue;
            }
            let step = way.normalize().turn_90() * near;
            let mut sides = [at + step, at - step].into_iter();
            if let Some(q) = sides.find(|q| contour.winding(*q) != 0) {
                filled += if letter.winding(q) != 0 { long } else { -long };
            }
        }
    }
    filled >= 0.0
}

/// Change masks that begin with nothing so that they cut what others have made. False if that
/// is not the same: after the first, one that adds would add to the letters.
fn within<'a>(all: impl Iterator<Item = &'a mut Mask>) -> bool {
    let mut first = true;
    for m in all.filter(|m| m.mode != MaskMode::None) {
        match m.mode {
            MaskMode::Subtract | MaskMode::Intersect | MaskMode::Darken => {}
            MaskMode::Add | MaskMode::Lighten | MaskMode::Difference if first => {
                m.mode = MaskMode::Intersect;
            }
            _ => return false,
        }
        first = false;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::tests::text_doc;

    fn made(text: &str) -> Option<Layer> {
        let (mut doc, at) = text_doc(text);
        let (commands, id, whole) = to_masks(doc.project(), at, 0, None)?;
        assert!(whole);
        for c in commands {
            doc.apply(c).expect("applies");
        }
        let c = doc.project().comp(at.comp).expect("comp");
        assert!(!c.layers[&at.layer].switches.visible);
        Some(c.layers[&id].clone())
    }

    #[test]
    fn a_text_becomes_masks_with_its_holes() {
        use MaskMode::{Add, Subtract};
        let l = made("Oi 8").expect("letters");
        let all: Vec<(&str, MaskMode)> =
            l.masks.iter().map(|m| (m.name.as_str(), m.mode)).collect();
        let expected = [
            ("O", Add),
            ("O", Subtract),
            // The stem and its dot.
            ("i", Add),
            ("i", Add),
            ("8", Add),
            ("8", Subtract),
            ("8", Subtract),
        ];
        assert_eq!(all, expected);
        // A rectangle and what fills it.
        assert_eq!(l.shapes.len(), 2);
        assert!(made(" \n ").is_none());
    }

    #[test]
    fn masks_of_the_text_cut_the_letters() {
        let list = |modes: &[MaskMode]| -> Vec<Mask> {
            let one = |(i, m): (usize, &MaskMode)| Mask {
                mode: *m,
                ..Mask::new(Id(i as u64), "m")
            };
            modes.iter().enumerate().map(one).collect()
        };
        use MaskMode::{Add, Intersect, None, Subtract};
        let mut all = list(&[None, Add, Subtract]);
        assert!(within(all.iter_mut()));
        let modes: Vec<MaskMode> = all.iter().map(|m| m.mode).collect();
        assert_eq!(modes, [None, Intersect, Subtract]);
        assert!(!within(list(&[Add, Add]).iter_mut()));
        assert!(!within(list(&[Subtract, Add]).iter_mut()));
    }
}
