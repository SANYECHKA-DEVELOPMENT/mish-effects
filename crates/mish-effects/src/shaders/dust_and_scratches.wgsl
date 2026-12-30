// SPDX-License-Identifier: GPL-3.0-only
// After `median.wgsl`.

@fragment
fn fs_dust_and_scratches(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let own = at0(p);
    if (own.a <= 0.0) {
        return finished(own);
    }
    let v = at1(p).rgb;
    let c = straight(own);
    let d = abs(to_screen(v) - to_screen(c));
    let far = max(d.r, max(d.g, d.b));
    // A little more than a step, so that a speck has no hard edge.
    let change = smoothstep(param.threshold, param.threshold * 1.25 + 0.002, far);
    return covering(mix(c, v, change), own.a);
}
