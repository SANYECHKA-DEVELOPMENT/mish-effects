// SPDX-License-Identifier: GPL-3.0-only

@fragment
fn fs_range_key(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let c = at0(place(pos));
    if (c.a <= 0.0) {
        return finished(c);
    }
    let v = clamp(to_screen(straight(c)), vec3<f32>(0.0), vec3<f32>(1.0));
    let high = max(v.r, max(v.g, v.b));
    let span = high - min(v.r, min(v.g, v.b));
    let strong = span / max(high, 1e-6);
    // In turns, by the shorter way around.
    let turn = fract(hue_of(v, high, span) / 6.0 - param.hue / 6.283185307 + 1.0);
    let far = min(turn, 1.0 - turn);
    let soft = param.softness;
    // How far beyond each end it is.
    let hue = 1.0 - past(far, param.hue_width * 0.5, soft * 0.5);
    let grey = 1.0 - past(max(param.saturation_low - strong, strong - param.saturation_high), 0.0, soft);
    let dark = 1.0 - past(max(param.brightness_low - high, high - param.brightness_high), 0.0, soft);
    let part = min(hue, min(grey, dark));
    return kept(c, select(1.0 - part, part, param.invert == 1u));
}
