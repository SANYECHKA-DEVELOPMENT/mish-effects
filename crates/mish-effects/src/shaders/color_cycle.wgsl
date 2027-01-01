// SPDX-License-Identifier: GPL-3.0-only
// The last colour goes over into the first, so the circle has no seam.

fn on_circle(x: f32) -> vec3<f32> {
    var colors = array<vec3<f32>, 6>(
        param.color_1.rgb,
        param.color_2.rgb,
        param.color_3.rgb,
        param.color_4.rgb,
        param.color_5.rgb,
        param.color_6.rgb,
    );
    let count = i32(round(clamp(param.count, 2.0, 6.0)));
    let at = fract(x) * f32(count);
    let i = min(i32(at), count - 1);
    // As far as it is not smooth, the nearest colour goes on to the middle between two.
    let t = clamp((at - f32(i) - 0.5) / max(param.smoothness, 1e-3) + 0.5, 0.0, 1.0);
    return mix(to_screen(colors[i]), to_screen(colors[(i + 1) % count]), t);
}

fn tone(v: vec3<f32>, a: f32) -> f32 {
    let high = max(v.r, max(v.g, v.b));
    let low = min(v.r, min(v.g, v.b));
    switch param.tones {
        case 1u: { return v.r; }
        case 2u: { return v.g; }
        case 3u: { return v.b; }
        case 4u: { return hue_of(v, high, high - low) / 6.0; }
        case 5u: { return clamp((high - low) / max(high, 1e-4), 0.0, 1.0); }
        case 6u: { return a; }
        default: { return lightness(v); }
    }
}

@fragment
fn fs_color_cycle(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let c = at0(place(pos));
    if (c.a <= 0.0) {
        return finished(c);
    }
    let v = to_screen(straight(c));
    let x = tone(v, c.a) * param.repeats + param.turn;
    return covering(from_screen(mix(v, on_circle(x), param.amount)), c.a);
}
