// SPDX-License-Identifier: GPL-3.0-only
//! Effects that go by the masks of the layer as lines: one outline becomes another, and a part of
//! the picture is pulled along a line. The shader gets each mask as [`OUTLINE`] points.

use crate::motion::around;
use crate::{
    Area, Category, Description, Input, OUTLINE, Param, ParamKind, Pass, Picture, Unit, Values,
    grown, union,
};

const fn outline(id: &'static str) -> Param {
    Param::new(id, ParamKind::Outline { like: None })
}

/// Points of the second line between which one of the first may go, for each of its own.
const FINER: usize = 2;
const MANY: usize = FINER * OUTLINE;

/// A line from which its place and its size are taken away: only the form is left.
struct Form {
    at: Vec<[f64; 2]>,
    /// The way from each point to the next.
    way: Vec<[f64; 2]>,
}

fn less(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] - b[0], a[1] - b[1]]
}

fn square(a: [f64; 2]) -> f64 {
    a[0] * a[0] + a[1] * a[1]
}

impl Form {
    fn of(line: &[[f64; 2]], closed: bool) -> Form {
        let n = line.len();
        let middle = [0, 1].map(|i| line.iter().map(|p| p[i]).sum::<f64>() / n as f64);
        let size = line.iter().map(|p| square(less(*p, middle))).sum::<f64>() / n as f64;
        let size = size.sqrt().max(1e-9);
        let at: Vec<[f64; 2]> = line
            .iter()
            .map(|p| less(*p, middle).map(|v| v / size))
            .collect();
        let way = |i: usize| {
            let i = if closed { i } else { i.min(n - 2) };
            let d = less(at[(i + 1) % n], at[i]);
            let long = square(d).sqrt().max(1e-12);
            d.map(|v| v / long)
        };
        let way = (0..n).map(way).collect();
        Form { at, way }
    }

    /// How sharp the corner at a point is, from 0 to 4.
    fn corner(&self, i: usize) -> f64 {
        let n = self.way.len();
        square(less(self.way[i], self.way[(i + n - 1) % n]))
    }

    /// How much two places are unlike each other.
    fn off(&self, i: usize, other: &Form, k: usize) -> f64 {
        square(less(self.at[i], other.at[k])) + square(less(self.way[i], other.way[k]))
    }
}

/// The place at `at` points along a line.
fn between(line: &[[f64; 2]], at: f64, closed: bool) -> [f64; 2] {
    let n = line.len();
    let (k, part) = if closed {
        let at = at.rem_euclid(n as f64);
        (at.floor() as usize % n, at.fract())
    } else {
        let at = at.clamp(0.0, n as f64 - 1.0);
        let k = (at.floor() as usize).min(n - 2);
        (k, at - k as f64)
    };
    let (a, b) = (line[k], line[(k + 1) % n]);
    [0, 1].map(|i| a[i] + (b[i] - a[i]) * part)
}

/// Where on the second line each point of the first goes: corners to corners and sides to sides, as
/// far as there are such. `shift` takes them on along it, in parts of the whole.
pub(crate) fn matched(
    first: &[[f64; 2]; OUTLINE],
    second: &[[f64; 2]; OUTLINE],
    closed: bool,
    shift: f64,
) -> [[f64; 2]; OUTLINE] {
    let n = OUTLINE;
    let finer = |line: &[[f64; 2]], count: usize| -> Vec<[f64; 2]> {
        let step = if closed {
            n as f64 / count as f64
        } else {
            (n - 1) as f64 / (count - 1) as f64
        };
        (0..count)
            .map(|i| between(line, i as f64 * step, closed))
            .collect()
    };
    let area = |p: &[[f64; 2]]| -> f64 {
        let one = |i: usize| {
            let (a, b) = (less(p[i], p[0]), less(p[(i + 1) % n], p[0]));
            a[0] * b[1] - b[0] * a[1]
        };
        (0..n).map(one).sum()
    };
    let ends = |back: bool| {
        let last = |i: usize| if back { n - 1 - i } else { i };
        square(less(first[0], second[last(0)])) + square(less(first[n - 1], second[last(n - 1)]))
    };
    // The same way round, or from the nearer ends.
    let back = match closed {
        true => (area(first) < 0.0) != (area(second) < 0.0),
        false => ends(true) < ends(false),
    };
    let mut other = second.to_vec();
    if back {
        other.reverse();
    }
    let count = if closed { MANY } else { MANY - 1 };
    let fine = finer(&other, count);
    let (a, b) = (Form::of(first, closed), Form::of(&fine, closed));
    // From the sharpest corner on.
    let mut from = 0;
    if closed {
        for i in 1..n {
            if a.corner(i) > a.corner(from) + 1e-9 {
                from = i;
            }
        }
    }
    let mut start = 0;
    if closed {
        // Turned so that both lie on each other as well as they can, then to a corner nearby.
        let whole = |k: usize| -> f64 {
            let one = |i: usize| a.off((from + i) % n, &b, (k + i * FINER) % MANY);
            (0..n).map(one).sum()
        };
        let mut best = f64::INFINITY;
        for k in 0..MANY {
            let o = whole(k);
            // Of two that are as good the first is taken, whatever is lost in the digits.
            if o < best * (1.0 - 1e-9) - 1e-9 {
                (best, start) = (o, k);
            }
        }
        let sharp = a.corner(from);
        let near = |k: usize| {
            let before = less(a.way[(from + n - 1) % n], b.way[(k + MANY - 1) % MANY]);
            let far = {
                let d = (k + MANY - start) % MANY;
                d.min(MANY - d) as f64 / MANY as f64
            };
            a.off(from, &b, k) + square(before) + 4.0 * far
        };
        if sharp > 0.05 {
            let around = (0..=MANY / 4).flat_map(|d| [start + d, start + MANY - d]);
            let mut nearest = f64::INFINITY;
            let mut to = start;
            for k in around.map(|k| k % MANY) {
                if near(k) < nearest - 1e-9 {
                    (nearest, to) = (near(k), k);
                }
            }
            start = to;
        }
    }
    // The cheapest way along both at once. A step of the first is one to four of the second.
    let last = if closed { n } else { n - 1 };
    let goal = if closed { MANY } else { count - 1 };
    let mut cost = vec![vec![f64::INFINITY; goal + 1]; last + 1];
    let mut step = vec![vec![0usize; goal + 1]; last + 1];
    cost[0][0] = 0.0;
    for i in 1..=last {
        for k in i..=goal.min(i * 2 * FINER) {
            let own = a.off((from + i) % n, &b, (start + k) % b.at.len());
            for by in 1..=(2 * FINER).min(k) {
                let uneven = (by as f64 / FINER as f64).ln().powi(2) * 0.05;
                let sum = cost[i - 1][k - by] + own + uneven;
                if sum < cost[i][k] {
                    (cost[i][k], step[i][k]) = (sum, by);
                }
            }
        }
    }
    let mut to = vec![0.0f64; last + 1];
    let mut k = goal;
    for i in (0..=last).rev() {
        to[i] = k as f64;
        k -= step[i][k];
    }
    // A corner goes right to the sharpest one that is near enough, and nothing overtakes it.
    for (i, to) in to.iter_mut().enumerate().take(last).skip(1) {
        if a.corner((from + i) % n) < 0.05 {
            continue;
        }
        let sharp = |by: i64| {
            let k = (start as i64 + *to as i64 + by).rem_euclid(b.at.len() as i64);
            b.corner(k as usize)
        };
        let near = [0, 1, -1, 2, -2, 3, -3, 4, -4];
        let best = near.into_iter().fold(0, |best, by| {
            if sharp(by) > sharp(best) + 1e-9 {
                by
            } else {
                best
            }
        });
        if sharp(best) >= 0.05 {
            *to = (*to + best as f64).clamp(0.0, goal as f64);
        }
    }
    to.sort_by(f64::total_cmp);
    // Whole steps are rough: between corners they are evened out.
    for _ in 0..12 {
        let was = to.clone();
        for i in 1..last {
            if a.corner((from + i) % n) < 0.05 {
                to[i] = 0.25 * was[i - 1] + 0.5 * was[i] + 0.25 * was[i + 1];
            }
        }
    }
    let shift = if closed {
        shift * b.at.len() as f64
    } else {
        0.0
    };
    let mut out = [[0.0; 2]; OUTLINE];
    for (i, to) in to.iter().enumerate().take(n) {
        out[(from + i) % n] = between(&fine, start as f64 + to + shift, closed);
    }
    out
}

/// How far a place is moved at most: no farther than a point of the outline.
fn moved(v: &Values, area: Area) -> Area {
    let (Some((first, _)), Some((second, _))) = (v.outline("first"), v.outline("second")) else {
        return area;
    };
    let mut most = [2.0f64; 2];
    for (a, b) in first.iter().zip(second) {
        for i in 0..2 {
            most[i] = most[i].max((a[i] - b[i]).abs() * v.number("amount") + 2.0);
        }
    }
    grown(area, most)
}

/// The picture is pulled so that what was along one outline is along another. In between and
/// around, every place goes as the points of the outline do, the nearer ones more.
pub static RESHAPE: Description = Description {
    id: "reshape",
    category: Category::Distort,
    params: &[
        outline("first"),
        Param::new(
            "second",
            ParamKind::Outline {
                like: Some(("first", "shift")),
            },
        ),
        // Nothing outside it moves.
        outline("limit"),
        Param::percent("amount", 100.0),
        // Which places of the second outline those of the first go to, in parts of it.
        Param::signed("shift"),
    ],
    shader: concat!(
        include_str!("shaders/turns.wgsl"),
        include_str!("shaders/places.wgsl"),
        include_str!("shaders/reshape.wgsl"),
        include_str!("shaders/pulled.wgsl")
    ),
    covers: moved,
    reads: moved,
    passes: |v, _: &Picture| {
        let both = ["first", "second"].map(|id| v.outline(id));
        let [Some((_, one)), Some((_, two))] = both else {
            return Vec::new();
        };
        if v.number("amount") <= 0.0 {
            return Vec::new();
        }
        vec![
            Pass {
                numbers: [f32::from(u8::from(one && two)), 0.0, 0.0, 0.0],
                work: 60.0,
                ..Pass::new("fs_places")
            },
            pulled_by(0),
        ]
    },
};

/// Draws the picture by the places that pass `n` has found.
fn pulled_by(n: usize) -> Pass {
    Pass {
        inputs: vec![Input::Source, Input::Pass(n)],
        work: 5.0,
        ..Pass::new("fs_pulled")
    }
}

/// How many steps a part goes along its way in. `smear.wgsl` has the same number.
const STEPS: f64 = 32.0;

/// The place at a part of the way, as `smear.wgsl` finds it, counted from its beginning.
fn on_the_way(v: &Values, part: f64) -> [f64; 2] {
    let Some((way, closed)) = v.outline("way") else {
        return [0.0; 2];
    };
    let last = if closed { OUTLINE } else { OUTLINE - 1 };
    let at = part.clamp(0.0, 1.0) * last as f64;
    let k = (at.floor() as usize).min(last - 1);
    let (a, b) = (way[k], way[(k + 1) % OUTLINE]);
    [0, 1].map(|i| a[i] + (b[i] - a[i]) * (at - k as f64) - way[0][i])
}

/// The sides of the part that is pulled.
fn sides(v: &Values) -> Option<Area> {
    let (part, _) = v.outline("part")?;
    let one = part[0];
    let all = part.iter().map(|p| [p[0], p[1]]);
    Some(around(all, [one[0], one[1], one[0], one[1]]))
}

/// How far around the part is pulled along. Never less than two of the steps: what lies there would
/// be torn.
fn reach(v: &Values) -> [f64; 2] {
    let scale = v.scale();
    let amount = v.number("amount");
    let mut step = 0.0f64;
    for i in 0..STEPS as u32 {
        let [a, b] = [i, i + 1].map(|i| on_the_way(v, amount * f64::from(i) / STEPS));
        step = step.max(((b[0] - a[0]) / scale[0]).hypot((b[1] - a[1]) / scale[1]));
    }
    let own = v.pair("reach");
    [0, 1].map(|i| own[i].max(2.0 * step * scale[i]).max(scale[i]))
}

/// All that the part comes by.
fn swept(v: &Values) -> Option<Area> {
    let all = sides(v)?;
    let (amount, reach, scale) = (v.number("amount"), reach(v), v.scale());
    let grows = v.number("size").max(1.0);
    let turned = v.number("turn") != 0.0;
    let half = [0, 1].map(|i| ((all[i + 2] - all[i]) / 2.0 + reach[i]) / scale[i]);
    let far = half[0].hypot(half[1]);
    let half = [0, 1].map(|i| if turned { far } else { half[i] } * grows * scale[i] + 2.0);
    let middle = [0, 1].map(|i| (all[i] + all[i + 2]) / 2.0);
    let places = (0..=OUTLINE).map(|i| {
        let at = on_the_way(v, amount * i as f64 / OUTLINE as f64);
        [middle[0] + at[0], middle[1] + at[1]]
    });
    let way = around(places, [middle[0], middle[1], middle[0], middle[1]]);
    Some(grown(way, half))
}

fn pulled(v: &Values, area: Area) -> Area {
    let Some(way) = swept(v) else {
        return area;
    };
    let meets = area[0] < way[2] && way[0] < area[2] && area[1] < way[3] && way[1] < area[3];
    if meets { union(area, way) } else { area }
}

/// A part of the picture is pulled along a line, as by a finger in wet paint. It arrives whole, and
/// what is around it goes along the less the farther it is.
pub static SMEAR: Description = Description {
    id: "smear",
    category: Category::Distort,
    params: &[
        outline("part"),
        outline("way"),
        Param::percent("amount", 100.0),
        Param::of("reach", Unit::Pixels, 60.0, [0.0, 10_000.0], [0.0, 500.0]),
        Param::of("turn", Unit::Turns, 0.0, [-3600.0, 3600.0], [-180.0, 180.0]),
        Param::of("size", Unit::Percent, 100.0, [1.0, 1000.0], [10.0, 300.0]),
    ],
    shader: concat!(
        include_str!("shaders/turns.wgsl"),
        include_str!("shaders/places.wgsl"),
        include_str!("shaders/smear.wgsl"),
        include_str!("shaders/pulled.wgsl")
    ),
    covers: pulled,
    reads: pulled,
    passes: |v, p: &Picture| {
        let Some(all) = sides(v) else {
            return Vec::new();
        };
        let still =
            v.outline("way").is_none() && v.number("turn") == 0.0 && v.number("size") == 1.0;
        if still || v.number("amount") <= 0.0 {
            return Vec::new();
        }
        let reach = reach(v);
        let sides = grown(all, reach).map(|v| v as f32);
        // How far each place goes along is drawn once, over the sides of the part and not over the
        // picture. It has no small parts to lose.
        let least = p.size[0].min(p.size[1]);
        let shrink = [4, 2, 1].into_iter().find(|s| least / s >= 128);
        vec![
            Pass {
                shrink: shrink.unwrap_or(1),
                numbers: [reach[0] as f32, reach[1] as f32, 0.0, 0.0],
                work: 20.0,
                ..Pass::new("fs_smear_part")
            },
            Pass {
                inputs: vec![Input::Source, Input::Pass(0)],
                numbers: sides,
                work: 60.0,
                ..Pass::new("fs_places")
            },
            pulled_by(1),
        ]
    },
};

#[cfg(test)]
mod tests {
    use super::*;

    /// A line through these corners, at even distances, with every corner on it.
    fn through(corners: &[[f64; 2]], closed: bool) -> [[f64; 2]; OUTLINE] {
        let sides = if closed {
            corners.len()
        } else {
            corners.len() - 1
        };
        let long = |i: usize| square(less(corners[(i + 1) % corners.len()], corners[i])).sqrt();
        let whole: f64 = (0..sides).map(long).sum();
        let last = if closed { OUTLINE } else { OUTLINE - 1 } as f64;
        let mut out = std::array::from_fn(|i| {
            let mut left = i as f64 / last * whole;
            let mut side = 0;
            while side + 1 < sides && left > long(side) {
                left -= long(side);
                side += 1;
            }
            let (a, b) = (corners[side], corners[(side + 1) % corners.len()]);
            [0, 1].map(|k| a[k] + (b[k] - a[k]) * (left / long(side)).min(1.0))
        });
        let mut at = 0.0;
        for (i, c) in corners.iter().enumerate() {
            out[((at / whole * last).round() as usize).min(OUTLINE - 1)] = *c;
            if i < sides {
                at += long(i);
            }
        }
        out
    }

    #[test]
    fn corners_go_to_corners() {
        let one = [[10.0, 10.0], [50.0, 10.0], [50.0, 90.0], [10.0, 90.0]];
        let other = [[30.0, 0.0], [90.0, 15.0], [80.0, 70.0], [15.0, 80.0]];
        let first = through(&one, true);
        // Wherever and whichever way round the other was drawn.
        for begin in 0..4 {
            for back in [false, true] {
                let mut line = other;
                line.rotate_left(begin);
                if back {
                    line.reverse();
                }
                let to = matched(&first, &through(&line, true), true, 0.0);
                for (a, b) in one.iter().zip(&other) {
                    let i = first.iter().position(|p| p == a).expect("a corner");
                    let off = square(less(to[i], *b)).sqrt();
                    assert!(off < 0.1, "{begin} {back}: {a:?} to {:?}, not {b:?}", to[i]);
                }
            }
        }
        // A line that is open keeps its ends.
        let (a, b) = (
            [[0.0, 0.0], [60.0, 0.0]],
            [[90.0, 40.0], [40.0, 60.0], [5.0, 30.0]],
        );
        let to = matched(&through(&a, false), &through(&b, false), false, 0.5);
        assert_eq!([to[0], to[OUTLINE - 1]], [[5.0, 30.0], [90.0, 40.0]]);
    }

    /// Masks can be anything: all points in one place, or far away.
    #[test]
    fn every_line_is_matched() {
        let point = [[7.0, 7.0]; OUTLINE];
        let far = std::array::from_fn(|i| [1e5 * (i % 2) as f64, -1e5 * (i % 3) as f64]);
        for closed in [false, true] {
            for (a, b) in [(point, far), (far, point), (point, point), (far, far)] {
                for p in matched(&a, &b, closed, -0.7) {
                    assert!(p.iter().all(|v| v.abs() <= 2e5), "{p:?}");
                }
            }
        }
    }
}
