// SPDX-License-Identifier: GPL-3.0-only

// What this pixel says, by the place in the menu. Colours as they look in front of black.
fn said(c: vec4<f32>) -> f32 {
    let v = parts(c);
    var out = v.a;
    if (param.channel == 1u) {
        out = lightness(clamp(v.rgb, vec3<f32>(0.0), vec3<f32>(1.0))) * v.a;
    } else if (param.channel > 1u) {
        out = v[param.channel - 2u] * v.a;
    }
    out = clamp(out, 0.0, 1.0);
    return select(out, 1.0 - out, param.invert == 1u);
}

fn with_matte(c: vec4<f32>, part: f32) -> vec4<f32> {
    if (param.keep_own == 1u || c.a <= 0.0) {
        // Where there is no colour, black is as good as any.
        return finished(select(vec4<f32>(0.0, 0.0, 0.0, part), c * part, param.keep_own == 1u));
    }
    return covering(straight(c), part);
}

@fragment
fn fs_matte_of(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    return with_matte(at0(p), said(map1(p) * reached(p)));
}

@fragment
fn fs_matte_of_itself(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let c = at0(place(pos));
    return with_matte(c, said(c));
}
