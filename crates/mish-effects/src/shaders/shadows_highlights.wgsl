// SPDX-License-Identifier: GPL-3.0-only
// How bright it is around a pixel, without a blur over the edges: a line `a * x + b` that fits
// what is near best. In a calm place it is the mean, at an edge the pixel itself.

fn seen(c: vec4<f32>) -> f32 {
    return clamp(lightness(to_screen(straight(c))), 0.0, 1.0);
}

@fragment
fn fs_seen(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let c = at0(place(pos));
    if (c.a <= 0.0) {
        return finished(vec4<f32>(0.0));
    }
    let x = seen(c);
    return finished(vec4<f32>(x, x * x, 0.0, 1.0) * c.a);
}

@fragment
fn fs_guide(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let c = at0(place(pos));
    if (c.a <= 1e-4) {
        return finished(vec4<f32>(0.0));
    }
    let mean = c.r / c.a;
    let spread = max(c.g / c.a - mean * mean, 0.0);
    // Up to a twentieth from black to white counts as fine.
    let a = spread / (spread + 0.0025);
    return finished(vec4<f32>(a, mean * (1.0 - a), 0.0, 1.0) * c.a);
}

@fragment
fn fs_open(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let c = at0(p);
    if (c.a <= 0.0) {
        return finished(c);
    }
    let v = to_screen(straight(c));
    let own = seen(c);
    let line = soft1(p);
    var around = own;
    if (line.a > 1e-4) {
        around = clamp((line.r * own + line.g) / line.a, 0.0, 1.0);
    }
    // Up to two stops of the screen at black. Neither ever turns two tones around.
    let dark = max(1.0 - around / max(param.shadow_tones, 0.01), 0.0);
    let more = exp2(2.0 * param.shadows * dark * dark);
    let opened = min(around * more, 1.0);
    let tones = max(param.highlight_tones, 0.01);
    let bright = max(1.0 - (1.0 - opened) / tones, 0.0);
    let less = 1.0 - 0.4 * param.highlights * tones * bright * bright / max(opened, 1e-4);
    let by = more * max(less, 0.0);
    let out = v * by;
    let light = lightness(out);
    let changed = min(abs(log2(max(by, 1e-4))), 1.0);
    let strong = 1.0 + param.color * changed;
    return covering(from_screen(light + (out - light) * strong), c.a);
}
