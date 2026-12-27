// SPDX-License-Identifier: GPL-3.0-only
//! What is done to a matte once there is one: its edge is moved and made soft, its holes are filled
//! and specks taken away. The colours stay, and what becomes opaque gets those beside it.

use crate::key::VIEW;
use crate::{
    Area, Category, Description, Input, Param, ParamKind, Pass, Unit, Values, blur, grown,
};

/// Up to this radius all pixels of a disc are looked at, the shader counts on it.
const DISC: f64 = 3.0;

/// How far the edge goes, and which way: outwards above zero.
fn moved(v: &Values) -> ([f64; 2], bool) {
    let by = v.pair("shift");
    (by.map(f64::abs), by[0] > 0.0)
}

/// The passes that move an edge by `by` pixels. A disc of three times the radius is what a small one
/// covers whose middle goes around a circle, so a few passes get anywhere.
fn moving(by: [f64; 2], out: bool) -> Vec<Pass> {
    let most = by[0].max(by[1]);
    if most < 0.01 {
        return Vec::new();
    }
    let mut part = 1.0;
    while most * part > DISC {
        part /= 3.0;
    }
    let pass = |entry, input, r: f64| Pass {
        inputs: vec![input],
        numbers: [
            (by[0] * r) as f32,
            (by[1] * r) as f32,
            f32::from(u8::from(out)),
            0.0,
        ],
        work: 40.0,
        ..Pass::new(entry)
    };
    let mut all = vec![pass("fs_disc", Input::Source, part)];
    while part < 0.9 {
        let input = Input::Pass(all.len() - 1);
        all.push(pass("fs_ring", input, 2.0 * part));
        part *= 3.0;
    }
    all
}

/// How far around a pixel the edge is looked for.
fn edge(v: &Values, area: Area) -> Area {
    let (by, soft) = (moved(v).0, v.pair("softness"));
    grown(area, [0, 1].map(|i| by[i] + soft[i] + 8.0))
}

/// Moves the edge of what is opaque, and makes it soft.
pub static MATTE_EDGE: Description = Description {
    id: "matte_edge",
    category: Category::Key,
    params: &[
        Param::of("shift", Unit::Pixels, -1.0, [-100.0, 100.0], [-20.0, 20.0]),
        Param::of("softness", Unit::Pixels, 0.0, [0.0, 100.0], [0.0, 20.0]),
        // Somebody whom the side of the frame cuts has no edge there.
        Param::new("sides", ParamKind::Switch { default: true }),
        VIEW,
    ],
    shader: include_str!("shaders/matte_edge.wgsl"),
    covers: edge,
    reads: edge,
    passes: |v, _| {
        let (by, out) = moved(v);
        let mut all = moving(by, out);
        let soft = v.pair("softness");
        for (dir, r) in [([1.0, 0.0], soft[0]), ([0.0, 1.0], soft[1])] {
            if r < 0.01 {
                continue;
            }
            all.push(Pass {
                inputs: vec![all.len().checked_sub(1).map_or(Input::Source, Input::Pass)],
                numbers: [dir[0], dir[1], r as f32, 0.0],
                work: 60.0,
                ..Pass::new("fs_softer")
            });
        }
        match all.len().checked_sub(1) {
            Some(last) => all.push(Pass {
                inputs: vec![Input::Source, Input::Pass(last)],
                work: 2.0,
                ..Pass::new("fs_matte_edge")
            }),
            None if v.choice("view") == 1 => all.push(Pass {
                inputs: vec![Input::Source, Input::Source],
                ..Pass::new("fs_matte_edge")
            }),
            None => {}
        }
        all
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
    covers: crate::same,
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
            let all = moving([by, by / 2.0], true);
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
        assert!(moving([0.0; 2], true).is_empty());
    }
}
