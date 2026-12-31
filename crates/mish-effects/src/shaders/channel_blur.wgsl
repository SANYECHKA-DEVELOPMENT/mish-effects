// SPDX-License-Identifier: GPL-3.0-only
// The first four inputs are the picture blurred as far as red, green, blue and alpha are to be.

@fragment
fn fs_channel_blur(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let r = soft0(p);
    let g = soft1(p);
    let b = soft2(p);
    let a = soft3(p);
    let there = vec3<f32>(r.a, g.a, b.a);
    let own = vec3<f32>(r.r, g.g, b.b) / max(there, vec3<f32>(1e-5));
    // Where the outline goes farther than a colour does, that colour comes with the outline.
    let beside = a.rgb / max(a.a, 1e-5);
    let c = mix(beside, own, smoothstep(vec3<f32>(0.0), vec3<f32>(0.01), there));
    return covering(c, a.a);
}
