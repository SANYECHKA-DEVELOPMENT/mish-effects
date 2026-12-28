// SPDX-License-Identifier: GPL-3.0-only

// How much of the pixel at `p` the other layer reaches: beside it there is nothing, where `map1`
// goes on with its edge.
fn reached(p: vec2<f32>) -> f32 {
    let q = vec2<f32>(dot(fx.map_x.xyz, vec3<f32>(p, 1.0)), dot(fx.map_y.xyz, vec3<f32>(p, 1.0)));
    let size = vec2<f32>(textureDimensions(input1));
    let in = clamp(min(q, size - q) + 0.5, vec2<f32>(0.0), vec2<f32>(1.0));
    return in.x * in.y;
}

// The colour as a screen shows it and alpha, not multiplied. Where there is nothing it is black.
fn parts(c: vec4<f32>) -> vec4<f32> {
    if (c.a <= 0.0) {
        return vec4<f32>(0.0);
    }
    return vec4<f32>(to_screen(straight(c)), c.a);
}
