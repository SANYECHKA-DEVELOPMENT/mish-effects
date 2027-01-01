// SPDX-License-Identifier: GPL-3.0-only
// How near a colour is to the chosen one. After hue.wgsl.

fn spread(v: vec3<f32>) -> f32 {
    return max(v.r, max(v.g, v.b)) - min(v.r, min(v.g, v.b));
}

fn own_hue(v: vec3<f32>) -> f32 {
    return hue_of(v, max(v.r, max(v.g, v.b)), spread(v));
}

// From 0, the same, to about 1.
fn far(v: vec3<f32>, wanted: vec3<f32>) -> f32 {
    if (param.by == 0u) {
        return length(v - wanted) / 1.7320508;
    }
    if (param.by == 2u) {
        return length((v - lightness(v)) - (wanted - lightness(wanted))) / 1.7320508;
    }
    let strong = spread(v);
    // A grey has no hue, and is near to greys.
    if (spread(wanted) < 1.0 / 64.0) {
        return clamp(strong, 0.0, 1.0);
    }
    // Half a turn is as far as it gets.
    let turn = abs(fract((own_hue(v) - own_hue(wanted)) / 6.0 + 0.5) - 0.5) * 2.0;
    return mix(1.0, turn, clamp(strong * 64.0, 0.0, 1.0));
}

// 1 for what is meant, 0 for all else.
fn near(v: vec3<f32>) -> f32 {
    let beyond = far(v, to_screen(param.color.rgb)) - param.tolerance;
    return 1.0 - clamp(beyond / max(param.softness, 1e-4), 0.0, 1.0);
}
