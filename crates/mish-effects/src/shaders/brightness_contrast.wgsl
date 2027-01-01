// SPDX-License-Identifier: GPL-3.0-only
// Black and white stay where they are, and what is beyond them does too.

fn bent(v: vec3<f32>) -> vec3<f32> {
    let x = clamp(v, vec3<f32>(0.0), vec3<f32>(1.0));
    var out = power(x, exp2(-2.0 * param.brightness));
    if (param.contrast > 0.0) {
        let e = exp2(2.0 * param.contrast);
        let dark = 0.5 * power(2.0 * out, e);
        let light = 1.0 - 0.5 * power(2.0 - 2.0 * out, e);
        out = select(light, dark, out < vec3<f32>(0.5));
    } else {
        out = mix(out, vec3<f32>(0.5), -param.contrast);
    }
    return out + v - x;
}

fn plain(v: vec3<f32>) -> vec3<f32> {
    let steep = select(1.0 + param.contrast, 1.0 / max(1.0 - param.contrast, 0.01), param.contrast > 0.0);
    return (v + param.brightness - 0.5) * steep + 0.5;
}

@fragment
fn fs_brightness_contrast(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let c = at0(place(pos));
    if (c.a <= 0.0) {
        return finished(c);
    }
    let v = to_screen(straight(c));
    if (param.plain != 0u) {
        return covering(from_screen(plain(v)), c.a);
    }
    return covering(from_screen(bent(v)), c.a);
}
