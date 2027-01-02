// SPDX-License-Identifier: GPL-3.0-only

@fragment
fn fs_vibrance(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let c = at0(place(pos));
    if (c.a <= 0.0) {
        return finished(c);
    }
    let v = to_screen(straight(c));
    let high = max(v.r, max(v.g, v.b));
    let low = min(v.r, min(v.g, v.b));
    let strong = clamp((high - low) / max(high, 1e-4), 0.0, 1.0);
    var by = param.vibrance * (1.0 - strong);
    if (by > 0.0) {
        // Skin lies between red and yellow.
        let turn = fract((hue_of(v, high, high - low) - 0.4) / 6.0 + 0.5) * 6.0 - 3.0;
        by = by * (1.0 - 0.5 * clamp(1.5 - 2.0 * abs(turn), 0.0, 1.0));
    }
    let grey = lightness(v);
    return covering(from_screen(grey + (v - grey) * (1.0 + by) * (1.0 + param.saturation)), c.a);
}
