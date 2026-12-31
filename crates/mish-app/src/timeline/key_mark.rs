// SPDX-License-Identifier: GPL-3.0-only
//! What a keyframe looks like on the timeline, and how far around it the pointer takes it.
//!
//! Its form says what it does, without its colour: the left side how the value comes to it, the
//! right side how it goes on. A point is even, a curve is eased, a wall stands still.

use crate::theme::Palette;
use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2, pos2};
use mish_core::property::{Interp, Keyframe};

/// Half as wide as a keyframe is where there is room.
const HALF: f32 = 6.5;
/// The same where there is a keyframe on every frame, or for one on the bar of a closed layer.
const LEAST: f32 = 2.5;
const SMALL: f32 = 4.5;
/// How wide the pointer takes one.
const REACH: f32 = 18.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Side {
    Point,
    Curve,
    Wall,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Kind {
    sides: [Side; 2],
    /// It has no time of its own, and is a small ring.
    roving: bool,
    /// It was found by following something: smaller and paler than one set by hand.
    found: bool,
}

impl Kind {
    pub fn of(k: &Keyframe) -> Kind {
        let side = |i: Interp| match i {
            Interp::Linear => Side::Point,
            Interp::Bezier => Side::Curve,
            Interp::Hold => Side::Wall,
        };
        Kind {
            sides: [side(k.in_interp), side(k.out_interp)],
            roving: k.roving,
            found: k.found,
        }
    }
}

/// How one is shown now.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Now {
    pub selected: bool,
    /// The pointer is over it or drags it.
    pub held: bool,
}

/// A keyframe at `at`. `gap` is how far away the next one is: close ones are smaller, so that they
/// can be told apart.
pub(super) fn paint(painter: &Painter, at: Pos2, kind: Kind, now: Now, gap: f32, p: &Palette) {
    let half = (gap * 0.5 + 0.5).clamp(LEAST, HALF);
    let room = half >= HALF;
    // Among close ones there is no room for an outline: one that stands out is larger.
    let more = match (room, now.selected || now.held) {
        (true, _) if now.held => 1.0,
        (false, true) => 1.5,
        _ => 0.0,
    };
    let half = half + more;
    let half = match kind {
        Kind { roving: true, .. } => half * 0.75,
        Kind { found: true, .. } => (half * 0.62).max(1.5),
        _ => half,
    };
    let fill = match (now.selected, kind.found) {
        (true, _) => p.accent,
        (_, true) => p.text_dim,
        _ => p.text,
    };
    let edge = Stroke::new(if room { 1.5 } else { 1.0 }, p.base);
    // A second outline around a selected one, and a thin one under the pointer: not only another
    // colour.
    if now.selected && room {
        painter.add(outline(at, half + 3.0, kind.sides, p.accent, edge));
        painter.add(outline(at, half + 0.5, kind.sides, fill, edge));
    } else if now.held && room {
        let around = Stroke::new(1.5, p.accent);
        painter.add(outline(at, half + 1.5, kind.sides, p.base, around));
        painter.add(outline(at, half - 1.0, kind.sides, fill, Stroke::NONE));
    } else {
        painter.add(outline(at, half, kind.sides, fill, edge));
    }
    if kind.roving && room {
        painter.circle_filled(at, half * 0.4, p.base);
    }
}

/// What the keyframes of something closed have in common in one frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Small {
    pub selected: bool,
    /// None of them was set by hand.
    pub found: bool,
}

/// One of a closed layer, mask or shape: it only says that there is something, that it is
/// selected, and that it was found.
pub(super) fn small(painter: &Painter, at: Pos2, fill: Color32, now: Small, p: &Palette) {
    let edge = Stroke::new(1.0, p.base);
    let (half, fill) = match now {
        Small { selected: true, .. } => (SMALL + 1.5, p.accent),
        Small { found: true, .. } => (SMALL * 0.6, fill.gamma_multiply(0.75)),
        _ => (SMALL, fill),
    };
    painter.add(outline(at, half, [Side::Point; 2], fill, edge));
}

/// Between two keyframes: thicker where the value changes on the way.
pub(super) fn way(
    painter: &Painter,
    x: [f32; 2],
    y: f32,
    from: &Keyframe,
    to: &Keyframe,
    p: &Palette,
) {
    let still = from.out_interp == Interp::Hold || from.value == to.value;
    let line = if still {
        Stroke::new(1.0, p.text_faint.gamma_multiply(0.6))
    } else {
        Stroke::new(2.0, p.text_dim.gamma_multiply(0.7))
    };
    painter.line_segment(x.map(|x| pos2(x, y)), line);
}

/// Where the pointer takes the keyframe `n` of those at `xs`: wider than it is, as high as the
/// row, and no farther than half of the way to the next one.
pub(super) fn reach(xs: &[f32], n: usize, row: Rect) -> Rect {
    let x = xs[n];
    let half = |other: Option<&f32>| other.map_or(REACH, |o| (o - x).abs()).min(REACH) / 2.0;
    let left = half(n.checked_sub(1).and_then(|i| xs.get(i)));
    let right = half(xs.get(n + 1));
    Rect::from_min_max(pos2(x - left, row.top()), pos2(x + right, row.bottom()))
}

/// How far the nearest one is.
pub(super) fn gap(xs: &[f32], n: usize) -> f32 {
    let far = |i: Option<usize>| {
        let x = i.and_then(|i| xs.get(i));
        x.map_or(f32::INFINITY, |x| (x - xs[n]).abs())
    };
    far(n.checked_sub(1)).min(far(n.checked_add(1)))
}

/// Clockwise from the top: down the right side, and up the left one.
fn outline(at: Pos2, half: f32, sides: [Side; 2], fill: Color32, edge: Stroke) -> Shape {
    let mut points = Vec::new();
    for (side, out) in [(sides[1], 1.0), (sides[0], -1.0)] {
        let to = |x: f32, y: f32| at + Vec2::new(x, y) * out * half;
        match side {
            Side::Point => points.extend([to(0.0, -1.0), to(1.0, 0.0), to(0.0, 1.0)]),
            // Its corners alone: the other side gives the top and the bottom.
            Side::Wall => points.extend([to(0.85, -0.85), to(0.85, 0.85)]),
            Side::Curve => points.extend((0..=12).map(|n| {
                let turn = std::f32::consts::PI * n as f32 / 12.0;
                to(turn.sin() * 0.95, -turn.cos())
            })),
        }
    }
    // Where the sides meet they are at the same place, which is one corner and not two.
    points.dedup_by(|a, b| a.distance(*b) < 0.01);
    if points.len() > 1 && points[0].distance(points[points.len() - 1]) < 0.01 {
        points.pop();
    }
    Shape::convex_polygon(points, fill, edge)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROW: Rect = Rect {
        min: Pos2 { x: 0.0, y: 100.0 },
        max: Pos2 { x: 500.0, y: 124.0 },
    };

    /// Every place belongs to one keyframe, the nearest, and one alone is easy to take.
    #[test]
    fn close_keyframes_share_the_way_between_them() {
        let xs = [10.0, 14.0, 18.0, 60.0];
        let all: Vec<Rect> = (0..xs.len()).map(|n| reach(&xs, n, ROW)).collect();
        for pair in all.windows(2) {
            assert!(pair[0].right() <= pair[1].left(), "{pair:?}");
        }
        assert_eq!((all[0].right(), all[1].left()), (12.0, 12.0));
        assert_eq!(all[3].width(), REACH);
        assert!(all.iter().all(|r| r.height() == ROW.height()));
        assert_eq!([0, 1, 3].map(|n| gap(&xs, n)), [4.0, 4.0, 42.0]);
        assert_eq!(gap(&xs[..1], 0), f32::INFINITY);
    }

    /// Any two sides make a form without dents, as the painter needs it, and no two pairs make the
    /// same one.
    #[test]
    fn every_pair_of_sides_has_a_form_of_its_own() {
        let sides = [Side::Point, Side::Curve, Side::Wall];
        let mut seen: Vec<Vec<Pos2>> = Vec::new();
        for a in sides {
            for b in sides {
                let fill = Color32::WHITE;
                let Shape::Path(path) = outline(Pos2::ZERO, HALF, [a, b], fill, Stroke::NONE)
                else {
                    panic!("no path");
                };
                let q = &path.points;
                for n in 0..q.len() {
                    let [p, c, e] = [0, 1, 2].map(|i| q[(n + i) % q.len()]);
                    let (u, v) = (c - p, e - c);
                    assert!(u.x * v.y - u.y * v.x >= -1e-3, "{a:?} {b:?} at {c}");
                }
                let bounds = Rect::from_points(q);
                assert!((10.0..=13.0).contains(&bounds.width()), "{a:?} {b:?}");
                assert!(!seen.contains(q), "{a:?} {b:?}");
                seen.push(q.clone());
            }
        }
    }
}
