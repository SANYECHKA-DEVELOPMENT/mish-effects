// SPDX-License-Identifier: GPL-3.0-only
// After `modes.wgsl`. A colour laid on what the layer has, which stays as transparent as it is.
fn laid(mode: u32, own: vec4<f32>, color: vec3<f32>, amount: f32) -> vec4<f32> {
    var made = color;
    if (mode != 0u) {
        made = max(both(mode, unpremult(own), color), vec3<f32>(0.0));
    }
    return finished(vec4<f32>(mix(own.rgb, made * own.a, amount), own.a));
}
