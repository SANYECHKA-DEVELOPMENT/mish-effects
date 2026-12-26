// SPDX-License-Identifier: GPL-3.0-only
// After `draw.wgsl`.

// The drawing with what the layer has, by the place in `BLEND`: over it, only where it is, or
// without it. `part` is how much of the pixel is drawn on.
fn drawn(p: vec2<f32>, color: vec3<f32>, part: f32) -> vec4<f32> {
    let own = at0(p);
    let a = clamp(part, 0.0, 1.0) * param.amount;
    if (param.blend == 1u) {
        return finished(vec4<f32>(mix(own.rgb, color * own.a, a), own.a));
    }
    let below = select(own, vec4<f32>(0.0), param.blend == 2u);
    let there = a * on_it(p);
    return finished(below * (1.0 - there) + vec4<f32>(color * there, there));
}
