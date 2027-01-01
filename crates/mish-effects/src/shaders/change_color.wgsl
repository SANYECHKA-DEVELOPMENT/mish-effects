// SPDX-License-Identifier: GPL-3.0-only

@fragment
fn fs_change_color(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let c = at0(place(pos));
    if (c.a <= 0.0) {
        return finished(c);
    }
    let v = to_screen(straight(c));
    var part = near(v);
    if (param.others != 0u) {
        part = 1.0 - part;
    }
    if (param.show != 0u) {
        return covering(from_screen(vec3<f32>(part)), c.a);
    }
    let high = max(v.r, max(v.g, v.b));
    let low = min(v.r, min(v.g, v.b));
    let strong = (high - low) * (1.0 + param.saturation * part);
    let hue = own_hue(v) + param.hue / 1.0471975512 * part;
    var out = (high + low) / 2.0 + (pure_hue(hue) - 0.5) * strong;
    let lighter = param.lightness * part;
    if (lighter > 0.0) {
        out = out + max(1.0 - out, vec3<f32>(0.0)) * lighter;
    } else {
        out = out * (1.0 + lighter);
    }
    return covering(from_screen(out), c.a);
}
