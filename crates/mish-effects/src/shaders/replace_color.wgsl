// SPDX-License-Identifier: GPL-3.0-only
// Hue, how strong a colour is for its lightness, and its lightness, each goes the way that takes
// the one colour to the other.

fn apart(v: vec3<f32>) -> vec3<f32> {
    let high = max(v.r, max(v.g, v.b));
    let low = min(v.r, min(v.g, v.b));
    let middle = (high + low) / 2.0;
    let room = 1.0 - abs(2.0 * middle - 1.0);
    return vec3<f32>(hue_of(v, high, high - low), clamp((high - low) / max(room, 1e-4), 0.0, 1.0), middle);
}

// 0 and 1 stay, and `a` becomes `b`.
fn moved(x: f32, a: f32, b: f32) -> f32 {
    if (b > a) {
        return 1.0 - (1.0 - x) * (1.0 - b) / max(1.0 - a, 1e-4);
    }
    return x * b / max(a, 1e-4);
}

@fragment
fn fs_replace_color(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let c = at0(place(pos));
    if (c.a <= 0.0) {
        return finished(c);
    }
    let v = to_screen(straight(c));
    let part = near(v);
    if (param.show != 0u) {
        return covering(from_screen(vec3<f32>(part)), c.a);
    }
    if (part <= 0.0) {
        return finished(c);
    }
    // What is brighter than white goes the same way as the brightest that is not.
    let bright = max(max(v.r, max(v.g, v.b)), 1.0);
    let own = apart(max(v, vec3<f32>(0.0)) / bright);
    let a = apart(clamp(to_screen(param.color.rgb), vec3<f32>(0.0), vec3<f32>(1.0)));
    let b = apart(clamp(to_screen(param.into.rgb), vec3<f32>(0.0), vec3<f32>(1.0)));
    // Between greys there is no turn: what comes has the new hue, or keeps its own.
    var hue = own.x + b.x - a.x;
    hue = select(hue, b.x, a.y < 1.0 / 64.0);
    hue = select(hue, own.x, b.y < 1.0 / 64.0);
    let strong = select(own.y, moved(own.y, a.y, b.y), param.what == 0u || param.what == 2u);
    let light = select(own.z, moved(own.z, a.z, b.z), param.what == 0u || param.what == 3u);
    let room = 1.0 - abs(2.0 * light - 1.0);
    let out = (light + (pure_hue(hue) - 0.5) * strong * room) * bright;
    return covering(from_screen(mix(v, out, part)), c.a);
}
