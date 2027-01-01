// SPDX-License-Identifier: GPL-3.0-only
// A colour is a grey, a part of one of red, green and blue, and a part of what lies between two of
// them. Each of the last two gives as much light as its slider says.

@fragment
fn fs_black_white(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let c = at0(place(pos));
    if (c.a <= 0.0) {
        return finished(c);
    }
    let v = to_screen(straight(c));
    let high = max(v.r, max(v.g, v.b));
    let low = min(v.r, min(v.g, v.b));
    let middle = v.r + v.g + v.b - high - low;
    let first = select(select(param.blues, param.greens, high == v.g), param.reds, high == v.r);
    let second = select(select(param.yellows, param.magentas, low == v.g), param.cyans, low == v.r);
    let grey = low + (high - middle) * first + (middle - low) * second;
    var out = vec3<f32>(grey);
    if (param.toned != 0u) {
        // As light as it was: from black over the tone to white.
        let tone = to_screen(param.tone.rgb);
        let own = clamp(lightness(tone), 1e-3, 1.0 - 1e-3);
        let over = (grey - own) / (1.0 - own);
        out = select(tone * grey / own, tone + (1.0 - tone) * over, grey > own);
    }
    return covering(from_screen(out), c.a);
}
