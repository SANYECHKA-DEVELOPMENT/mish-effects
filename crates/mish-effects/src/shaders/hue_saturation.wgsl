// SPDX-License-Identifier: GPL-3.0-only
// The largest and the smallest of the three channels say how light and how strong a colour is,
// what lies between them which hue it has. That also holds for colours brighter than white.

@fragment
fn fs_hue_saturation(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let c = at0(place(pos));
    if (c.a <= 0.0) {
        return finished(c);
    }
    let v = to_screen(straight(c));
    let high = max(v.r, max(v.g, v.b));
    let low = min(v.r, min(v.g, v.b));
    let middle = (high + low) / 2.0;
    let hue = hue_of(v, high, high - low);
    let turned = param.hue / 1.0471975512;
    var out: vec3<f32>;
    var part = 1.0;
    if (param.colorize != 0u) {
        // As strong as this lightness has room for.
        let room = max(1.0 - abs(2.0 * middle - 1.0), 0.0);
        let strong = room * clamp((param.saturation + 1.0) / 2.0, 0.0, 1.0);
        out = middle + (pure_hue(turned) - 0.5) * strong;
    } else {
        if (param.range != 0u) {
            // In turns, by the shorter way around.
            let turn = fract((hue - f32(param.range - 1u)) / 6.0 - param.range_shift / 6.283185307 + 2.0);
            let far = min(turn, 1.0 - turn);
            let beyond = far - param.range_width * 0.5;
            part = clamp(1.0 - beyond / max(param.range_softness, 1e-4), 0.0, 1.0);
            // A grey has no hue.
            part = part * clamp((high - low) * 64.0, 0.0, 1.0);
        }
        let strong = (high - low) * max(1.0 + param.saturation * part, 0.0);
        out = middle + (pure_hue(hue + turned * part) - 0.5) * strong;
    }
    let lighter = param.lightness * part;
    if (lighter > 0.0) {
        out = out + max(1.0 - out, vec3<f32>(0.0)) * lighter;
    } else {
        out = out * (1.0 + lighter);
    }
    return covering(from_screen(out), c.a);
}
