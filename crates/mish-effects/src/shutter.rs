// SPDX-License-Identifier: GPL-3.0-only
//! Film from a camera that takes a picture row by row: what moves meanwhile leans over, and what
//! shakes wobbles. Each row goes back to where it was when the middle one was taken.

use crate::flow::{ways, ways_back};
use crate::grain::whole_and;
use crate::{Category, Description, Input, Param, ParamKind, Pass, same};
use mish_core::Time;

/// How far a way may be from that of the camera, in pixels of a picture of this size, and still
/// count as one of its own: less each time it is asked again.
const NEAR: [f32; 6] = [0.0, 12.0, 6.0, 3.0, 1.5, 1.0];
const SIZE: f32 = 1000.0;

pub static ROLLING_SHUTTER: Description = Description {
    id: "rolling_shutter",
    category: Category::Distort,
    params: &[
        // How long it takes from the first row to the last one, in parts of a frame.
        Param::percent("rate", 50.0),
        // Where the last row is.
        Param::new(
            "scan",
            ParamKind::Menu {
                default: 0,
                items: &["down", "up", "right", "left"],
            },
        ),
        Param::new(
            "method",
            ParamKind::Menu {
                default: 0,
                items: &["camera", "pixels"],
            },
        ),
        // What was not taken at the edges is like the edge.
        Param::new("fill", ParamKind::Switch { default: true }),
    ],
    shader: concat!(
        include_str!("shaders/flow.wgsl"),
        include_str!("shaders/rolling_shutter.wgsl")
    ),
    covers: same,
    // How the camera moved is seen in all of it.
    reads: |v, area| whole_and(v, area, 0.0),
    passes: |v, picture| {
        let clock = v.clock();
        if v.number("rate") <= 0.0 {
            return Vec::new();
        }
        let step = clock.frame.0.max(1);
        let beside = [step, -step].map(|by| Time(clock.now.0.saturating_add(by)));
        let there = beside.map(|t| clock.span[0] <= t && t < clock.span[1]);
        if there == [false; 2] {
            return Vec::new();
        }
        let of_camera = v.choice("method") == 0;
        // Small enough that it takes no time, and with a few pixels each way.
        let [w, h] = picture.size;
        let mut shrink = 64;
        while shrink > 1 && w.min(h) / shrink < 4 {
            shrink /= 2;
        }
        let mut out = Vec::new();
        let [next, last] = beside.map(Input::Moment);
        let ahead = there[0].then(|| ways(&mut out, next, 0.0, picture));
        let back = there[1].then(|| match &ahead {
            Some(on) => ways_back(&mut out, last, on, picture),
            None => ways(&mut out, last, 0.0, picture),
        });
        // What is not there is not looked at.
        let [ahead, back] =
            [ahead, back].map(|w| w.map_or([Input::Source; 2], |w| [w.found, w.cut]));
        let mut found = [ahead[0], back[0]];
        if of_camera {
            for (i, near) in NEAR.into_iter().enumerate() {
                let mut inputs = found.to_vec();
                inputs.extend((i > 0).then(|| Input::Pass(out.len() - 1)));
                out.push(Pass {
                    inputs,
                    shrink,
                    numbers: [0.0, i as f32, near * (w.max(h) as f32 / SIZE).max(1.0), 0.0],
                    work: 90.0,
                    ..Pass::new("fs_camera")
                });
            }
            found = [Input::Pass(out.len() - 1); 2];
        }
        let inputs = vec![Input::Source, found[0], ahead[1], found[1], back[1]];
        let there = there.map(|t| f32::from(u8::from(t)));
        let wide = if of_camera { shrink as f32 } else { 0.0 };
        out.push(Pass {
            inputs,
            numbers: [there[0], there[1], wide, 0.0],
            work: 60.0,
            ..Pass::new("fs_rolling_shutter")
        });
        out
    },
};
