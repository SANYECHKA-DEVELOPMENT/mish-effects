// SPDX-License-Identifier: GPL-3.0-only

@fragment
fn fs_luma_key(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let c = at0(place(pos));
    if (c.a <= 0.0) {
        return finished(c);
    }
    // Brighter than white counts as white.
    let v = clamp(to_screen(straight(c)), vec3<f32>(0.0), vec3<f32>(1.0));
    var x = lightness(v);
    switch (param.channel) {
        case 1u: { x = v.r; }
        case 2u: { x = v.g; }
        case 3u: { x = v.b; }
        case 4u: { x = c.a; }
        default: {}
    }
    // Outside of the two ends it goes to nothing.
    let below = 1.0 - past(param.low - x, 0.0, param.low_softness);
    let above = 1.0 - past(x - param.high, 0.0, param.high_softness);
    let part = min(below, above);
    return kept(c, select(part, 1.0 - part, param.invert == 1u));
}
