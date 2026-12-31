// SPDX-License-Identifier: GPL-3.0-only
// After `drawn.wgsl` and `modes.wgsl`: the same with a blending mode.
fn drawn_in(mode: u32, p: vec2<f32>, color: vec3<f32>, part: f32) -> vec4<f32> {
    if (mode == 0u || param.blend == 2u) {
        return drawn(p, color, part);
    }
    let own = at0(p);
    let made = max(both(mode, unpremult(own), color), vec3<f32>(0.0));
    var a = clamp(part, 0.0, 1.0) * param.amount;
    if (param.blend == 1u) {
        return finished(vec4<f32>(mix(own.rgb, made * own.a, a), own.a));
    }
    a = a * on_it(p);
    let rgb = own.rgb * (1.0 - a) + a * ((1.0 - own.a) * color + own.a * made);
    return finished(vec4<f32>(rgb, a + own.a - a * own.a));
}
