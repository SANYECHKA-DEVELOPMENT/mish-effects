// SPDX-License-Identifier: GPL-3.0-only

// As opaque as the strongest channel is bright: less would need a colour brighter than white.
@fragment
fn fs_unmult(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let c = max(at0(place(pos)), vec4<f32>(0.0));
    let most = max(c.r, max(c.g, c.b));
    if (most <= 0.0) {
        return finished(vec4<f32>(0.0));
    }
    // What is as dark as this counts as black, too.
    let seen = to_screen(vec3<f32>(most)).x;
    let left = clamp((seen - param.black) / max(seen * (1.0 - param.black), 1e-6), 0.0, 1.0);
    return finished(vec4<f32>(c.rgb, min(most, 1.0)) * left);
}
