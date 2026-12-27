// SPDX-License-Identifier: GPL-3.0-only

@fragment
fn fs_color_key(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let c = at0(place(pos));
    if (c.a <= 0.0) {
        return finished(c);
    }
    let far = apart(to_screen(straight(c)), to_screen(param.color.rgb));
    let part = past(far, param.tolerance, param.softness);
    return kept(c, select(part, 1.0 - part, param.invert == 1u));
}
