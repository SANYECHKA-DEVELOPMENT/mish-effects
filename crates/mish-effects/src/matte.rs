// SPDX-License-Identifier: GPL-3.0-only
//! What is done to a matte once there is one: its edge is moved and made soft, its holes are filled
//! and specks taken away. The colours stay, and what becomes opaque gets those beside it.

use crate::key::VIEW;
use crate::{
    Area, Category, Description, Input, Param, ParamKind, Pass, Picture, Unit, Values, blur, grown,
    same,
};
use mish_core::Time;

/// Up to this radius all pixels of a disc are looked at, the shader counts on it.
const DISC: f64 = 3.0;

/// The passes that move the edge of `from` by `by` pixels, outwards above zero. A disc of three times
/// the radius is what a small one covers whose middle goes around a circle, so a few passes get
/// anywhere.
fn moving(all: &mut Vec<Pass>, from: Input, by: [f64; 2]) -> Input {
    let out = by[0] > 0.0;
    let by = by.map(f64::abs);
    let most = by[0].max(by[1]);
    if most < 0.01 {
        return from;
    }
    let mut part = 1.0;
    while most * part > DISC {
        part /= 3.0;
    }
    let mut last = from;
    let mut pass = |entry, r: f64| {
        all.push(Pass {
            inputs: vec![last],
            numbers: [
                (by[0] * r) as f32,
                (by[1] * r) as f32,
                f32::from(u8::from(out)),
                0.0,
            ],
            work: 40.0,
            ..Pass::new(entry)
        });
        last = Input::Pass(all.len() - 1);
    };
    pass("fs_disc", part);
    while part < 0.9 {
        pass("fs_ring", 2.0 * part);
        part *= 3.0;
    }
    last
}

/// What an effect does to the edge of a matte, one after the other, in pixels of the picture: it is
/// moved, made soft, and moved again.
#[derive(Default)]
pub(crate) struct Edge {
    shift: [f64; 2],
    softness: [f64; 2],
    second: [f64; 2],
}

/// Somebody whom the side of the frame cuts has no edge there.
pub(crate) const SIDES: Param = Param::new("sides", ParamKind::Switch { default: true });

const fn shift(id: &'static str, default: f64) -> Param {
    Param::of(id, Unit::Pixels, default, [-100.0, 100.0], [-20.0, 20.0])
}

const fn softness(id: &'static str) -> Param {
    Param::of(id, Unit::Pixels, 0.0, [0.0, 100.0], [0.0, 20.0])
}

/// The same inside a key. Some of them have a softness of another kind.
pub(crate) const KEY_SHIFT: Param = shift("shift", 0.0);
pub(crate) const KEY_SOFTNESS: Param = softness("edge_softness");

impl Edge {
    /// That of a key.
    pub fn of_key(v: &Values) -> Edge {
        Edge {
            shift: v.pair(KEY_SHIFT.id),
            softness: v.pair(KEY_SOFTNESS.id),
            second: [0.0; 2],
        }
    }

    /// How far it gets at most.
    fn far(&self) -> [f64; 2] {
        [0, 1].map(|i| self.shift[i].abs() + self.softness[i] + self.second[i].abs())
    }

    fn stays(&self) -> bool {
        self.far().iter().all(|n| *n < 0.01)
    }

    /// The area it may cover, and how far around a pixel it is looked for.
    pub fn around(&self, area: Area) -> Area {
        if self.stays() {
            return area;
        }
        grown(area, self.far().map(|n| n + 8.0))
    }

    /// Does it to the last pass of a key, if there is anything to do. Until then the key gives the
    /// picture, whatever is to be seen: `numbers.w` says so.
    pub fn after_key(&self, mut all: Vec<Pass>) -> Vec<Pass> {
        if let (false, Some(last)) = (self.stays(), all.len().checked_sub(1)) {
            all[last].numbers[3] = 1.0;
            self.passes(&mut all, Input::Pass(last));
        }
        all
    }

    /// Does it to `from`.
    fn passes(&self, all: &mut Vec<Pass>, from: Input) {
        let mut last = moving(all, from, self.shift);
        for (dir, r) in [
            ([1.0, 0.0], self.softness[0]),
            ([0.0, 1.0], self.softness[1]),
        ] {
            if r < 0.01 {
                continue;
            }
            all.push(Pass {
                inputs: vec![last],
                numbers: [dir[0], dir[1], r as f32, 0.0],
                work: 60.0,
                ..Pass::new("fs_softer")
            });
            last = Input::Pass(all.len() - 1);
        }
        last = moving(all, last, self.second);
        let [x, y] = self.far();
        all.push(Pass {
            inputs: vec![from, last],
            numbers: [x as f32, y as f32, 0.0, 0.0],
            work: 2.0,
            ..Pass::new("fs_matte_edge")
        });
    }
}

fn edge(v: &Values) -> Edge {
    Edge {
        shift: v.pair("shift"),
        softness: v.pair("softness"),
        second: v.pair("second_shift"),
    }
}

/// How far around a pixel the edge is looked for.
fn edge_area(v: &Values, area: Area) -> Area {
    grown(area, edge(v).far().map(|n| n + 8.0))
}

/// Moves the edge of what is opaque, and makes it soft.
pub static MATTE_EDGE: Description = Description {
    id: "matte_edge",
    category: Category::Key,
    params: &[
        shift("shift", -1.0),
        softness("softness"),
        // Of the edge that is soft by now: out again as far as it went in, say.
        shift("second_shift", 0.0),
        SIDES,
        VIEW,
    ],
    shader: include_str!("shaders/matte_edge.wgsl"),
    covers: edge_area,
    reads: edge_area,
    passes: |v, _| {
        let edge = edge(v);
        let mut all = Vec::new();
        if !edge.stays() || v.choice("view") == 1 {
            edge.passes(&mut all, Input::Source);
        }
        all
    },
};

/// Frames to each side, at most: with the one that is there as many as a pass reads.
const FRAMES: i64 = 3;

/// Quiets an edge that trembles from frame to frame. What a pixel has is put in order with what it
/// has in the frames beside this one, and the middle is taken: an edge that goes one way stays as
/// it is.
pub static MATTE_STEADY: Description = Description {
    id: "matte_steady",
    category: Category::Key,
    params: &[
        Param::number("frames", 1.0, [1.0, FRAMES as f64], [1.0, FRAMES as f64]),
        Param::percent("amount", 100.0),
        // What changes by more is taken to have moved.
        Param::percent("limit", 40.0),
        VIEW,
    ],
    shader: include_str!("shaders/matte_steady.wgsl"),
    covers: same,
    reads: same,
    passes: |v, _: &Picture| {
        let clock = v.clock();
        let n = v.number("frames").round() as i64;
        let mut inputs = vec![Input::Source];
        for i in 1..=n {
            for way in [-i, i] {
                let t = Time(
                    clock
                        .now
                        .0
                        .saturating_add(way.saturating_mul(clock.frame.0)),
                );
                // Before the beginning and after the end it is as it is now.
                let there = clock.frame.0 > 0 && clock.span[0] <= t && t < clock.span[1];
                inputs.push(if there {
                    Input::Moment(t)
                } else {
                    Input::Source
                });
            }
        }
        let nothing = v.number("amount") <= 0.0 || inputs.iter().all(|i| *i == Input::Source);
        if nothing && v.choice("view") == 0 {
            return Vec::new();
        }
        vec![Pass {
            numbers: [n as f32, 0.0, 0.0, 0.0],
            work: 2.0 + 2.0 * n as f64,
            inputs,
            ..Pass::new("fs_matte_steady")
        }]
    },
};

/// The passes that leave in the matte `from` only what is somewhere as long as `size`: a speck goes,
/// a hair stays. For holes it is done to what is transparent.
fn without_small(all: &mut Vec<Pass>, from: Input, size: [f64; 2], holes: bool) -> Input {
    if size[0].max(size[1]) < 0.01 {
        return from;
    }
    let first = all.len();
    let numbers = |k: f32| {
        [
            size[0] as f32,
            size[1] as f32,
            f32::from(u8::from(holes)),
            k,
        ]
    };
    for k in [0.0, 1.0] {
        all.push(Pass {
            inputs: vec![from],
            numbers: numbers(k),
            work: 30.0,
            ..Pass::new("fs_lines")
        });
    }
    all.push(Pass {
        inputs: vec![Input::Pass(first), Input::Pass(first + 1)],
        numbers: numbers(0.0),
        work: 15.0,
        ..Pass::new("fs_long")
    });
    all.push(Pass {
        inputs: vec![from, Input::Pass(first + 2)],
        numbers: numbers(0.0),
        work: 8.0,
        ..Pass::new("fs_without_small")
    });
    Input::Pass(first + 3)
}

/// Makes what is nearly transparent and nearly opaque wholly so, and takes away small things.
pub static MATTE_CLEAN: Description = Description {
    id: "matte_clean",
    category: Category::Key,
    params: &[
        Param::percent("clip_black", 5.0),
        Param::percent("clip_white", 95.0),
        Param::of("specks", Unit::Pixels, 4.0, [0.0, 100.0], [0.0, 30.0]),
        Param::of("holes", Unit::Pixels, 4.0, [0.0, 100.0], [0.0, 30.0]),
        VIEW,
    ],
    shader: include_str!("shaders/matte_clean.wgsl"),
    covers: same,
    reads: |v, a| {
        let (specks, holes) = (v.pair("specks"), v.pair("holes"));
        let lines = grown(a, [0, 1].map(|i| specks[i] + holes[i] + 12.0));
        crate::union(lines, blur::around(a, holes))
    },
    passes: |v, _| {
        let mut all = vec![Pass::new("fs_matte")];
        let holes = v.pair("holes");
        // The one after the other: a hole in a speck goes with it.
        let matte = without_small(&mut all, Input::Pass(0), holes, true);
        let matte = without_small(&mut all, matte, v.pair("specks"), false);
        let (more, near) = blur::passes(Input::Source, all.len(), holes);
        all.extend(more);
        all.push(Pass {
            inputs: vec![Input::Source, matte, near],
            work: 4.0,
            ..Pass::new("fs_matte_clean")
        });
        all
    },
};

#[cfg(test)]
mod tests {
    use super::*;

    /// The radii add up to what was asked for, and no pass looks farther than the one before covers.
    #[test]
    fn an_edge_gets_as_far_as_it_should() {
        for by in [0.02, 1.0, 3.0, 3.1, 9.5, 40.0, 200.0, 20_000.0] {
            let mut all = Vec::new();
            moving(&mut all, Input::Source, [by, by / 2.0]);
            let mut far = 0.0;
            for (i, p) in all.iter().enumerate() {
                let r = f64::from(p.numbers[0]);
                assert_eq!(p.entry == "fs_disc", i == 0);
                if i == 0 {
                    assert!(r <= DISC);
                } else {
                    assert!((r - 2.0 * far).abs() < 1e-3 * r, "{by}: {r} after {far}");
                }
                far += r;
            }
            assert!((far - by).abs() < 1e-3 * by, "{by}: {far}");
        }
        let mut all = Vec::new();
        assert_eq!(moving(&mut all, Input::Source, [0.0; 2]), Input::Source);
        assert!(all.is_empty());
    }
}
