// SPDX-License-Identifier: GPL-3.0-only

@fragment
fn fs_invert(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let c = at0(place(pos));
    if (param.channel == 4u) {
        let a = mix(c.a, 1.0 - c.a, param.amount);
        if (c.a <= 0.0) {
            return finished(vec4<f32>(0.0, 0.0, 0.0, a));
        }
        return covering(straight(c), a);
    }
    if (c.a <= 0.0) {
        return finished(c);
    }
    let v = to_screen(straight(c));
    var out = 1.0 - v;
    if (param.channel == 5u) {
        // Light becomes dark, and the hue and how strong it is stay.
        let high = max(v.r, max(v.g, v.b));
        let low = min(v.r, min(v.g, v.b));
        out = v + (1.0 - high - low);
    } else if (param.channel > 0u) {
        let own = vec3<u32>(1u, 2u, 3u) == vec3<u32>(param.channel);
        out = select(v, out, own);
    }
    return covering(from_screen(mix(v, out, param.amount)), c.a);
}
