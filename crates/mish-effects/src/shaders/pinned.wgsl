// SPDX-License-Identifier: GPL-3.0-only

// How much of a movement is left at a place: at an edge that is held none, and all of it from
// `reach` pixels on. Right beside the edge it hardly moves, or that would get soft. `kind` is the place in `HELD`.
fn pinned(p: vec2<f32>, kind: u32, reach: vec2<f32>) -> f32 {
    if (kind == 0u) {
        return 1.0;
    }
    let q = on_layer(p);
    let long = vec2<f32>(length(fx.across), length(fx.down)) / max(reach, vec2<f32>(1e-3));
    let first = smoothstep(vec2<f32>(0.0), vec2<f32>(1.0), q * long);
    let last = smoothstep(vec2<f32>(0.0), vec2<f32>(1.0), (1.0 - q) * long);
    var left = 1.0;
    if (kind == 1u || kind == 2u || kind == 4u) {
        left = left * first.x;
    }
    if (kind == 1u || kind == 2u || kind == 6u) {
        left = left * last.x;
    }
    if (kind == 1u || kind == 3u || kind == 5u) {
        left = left * first.y;
    }
    if (kind == 1u || kind == 3u || kind == 7u) {
        left = left * last.y;
    }
    return left;
}
