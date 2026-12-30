// SPDX-License-Identifier: GPL-3.0-only
// Red, green and blue as three other numbers from 0 to 1, in the same places, and back.

fn told(rgb: vec3<f32>) -> vec3<f32> {
    if (param.space == 2u) {
        let y = lightness(rgb);
        return vec3<f32>(y, (rgb.b - y) / 1.8556 + 0.5, (rgb.r - y) / 1.5748 + 0.5);
    }
    // Hue and strength are of colours that a screen has.
    let v = clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0));
    let high = max(v.r, max(v.g, v.b));
    let low = min(v.r, min(v.g, v.b));
    let span = high - low;
    // A grey has no hue, and red is at the beginning, not sometimes at the end.
    var hue = 0.0;
    if (span > 1e-4) {
        hue = hue_of(v, high, span) / 6.0;
        hue = select(hue, 0.0, hue > 0.9999);
    }
    if (param.space == 1u) {
        return vec3<f32>(hue, span / max(high, 1e-6), high);
    }
    let room = 1.0 - abs(high + low - 1.0);
    return vec3<f32>(hue, min(span / max(room, 1e-6), 1.0), (high + low) / 2.0);
}

fn told_back(v: vec3<f32>) -> vec3<f32> {
    if (param.space == 2u) {
        let b = v.x + (v.y - 0.5) * 1.8556;
        let r = v.x + (v.z - 0.5) * 1.5748;
        return vec3<f32>(r, (v.x - 0.2126 * r - 0.0722 * b) / 0.7152, b);
    }
    let pure = pure_hue(fract(v.x) * 6.0);
    let strong = clamp(v.y, 0.0, 1.0);
    let light = clamp(v.z, 0.0, 1.0);
    if (param.space == 1u) {
        return light * (1.0 - strong * (1.0 - pure));
    }
    return light + (pure - 0.5) * strong * (1.0 - abs(2.0 * light - 1.0));
}

@fragment
fn fs_channel_space(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let c = at0(place(pos));
    if (c.a <= 0.0) {
        return finished(c);
    }
    let v = to_screen(straight(c));
    if (param.back == 1u) {
        return covering(from_screen(told_back(v)), c.a);
    }
    return covering(from_screen(told(v)), c.a);
}
