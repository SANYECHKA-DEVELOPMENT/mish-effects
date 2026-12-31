// SPDX-License-Identifier: GPL-3.0-only

// How much of the pixel the chosen objects cover, or the colours of all.
@fragment
fn fs_cryptomatte(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let c = at0(p);
    let seen = map1(p);
    if (param.view == 2u) {
        return covering(seen.rgb, 1.0);
    }
    let part = clamp(seen.r, 0.0, 1.0);
    return kept(c, select(part, 1.0 - part, param.invert == 1u));
}
