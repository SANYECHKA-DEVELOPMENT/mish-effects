// SPDX-License-Identifier: GPL-3.0-only
// For the keys.

// The pixel with only this part of it kept, or that part itself as a grey. Not yet the grey if the
// edge is still to be worked on: `numbers.w`.
fn kept(c: vec4<f32>, part: f32) -> vec4<f32> {
    if (param.view == 1u && fx.numbers.w == 0.0) {
        return covering(from_screen(vec3<f32>(part)), c.a);
    }
    return finished(c * part);
}

// From 0 to 1 where `v` goes past `edge`, over this width.
fn past(v: f32, edge: f32, width: f32) -> f32 {
    return clamp((v - edge) / max(width, 1e-4), 0.0, 1.0);
}

// How far apart two colours are as a screen shows them: black and white are 1 apart.
fn apart(a: vec3<f32>, b: vec3<f32>) -> f32 {
    return min(length(a - b) * 0.57735027, 1.0);
}
