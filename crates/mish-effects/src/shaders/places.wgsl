// SPDX-License-Identifier: GPL-3.0-only
// Where the picture gets smaller, a few places in a pixel stand for all that come to it. `wide` is
// how many of its pixels those are, across and down.

fn places(wide: vec2<f32>, most: f32) -> vec2<i32> {
    return vec2<i32>(clamp(ceil(wide - 1e-3), vec2<f32>(1.0), vec2<f32>(most)));
}

// One of `n` places. They come out of the middle as the picture gets smaller, and lie a pixel of
// it apart when they stand for just as many: all at once the edges would get soft in a step.
fn one_of(x: i32, y: i32, n: vec2<i32>, wide: vec2<f32>) -> vec2<f32> {
    let last = vec2<f32>(n - 1);
    let gap = (1.0 - 1.0 / max(wide, vec2<f32>(1.0))) / max(last, vec2<f32>(1.0));
    return (vec2<f32>(f32(x), f32(y)) - 0.5 * last) * gap;
}
