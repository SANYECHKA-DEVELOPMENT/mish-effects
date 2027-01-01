// SPDX-License-Identifier: GPL-3.0-only

@fragment
fn fs_leave_color(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let c = at0(place(pos));
    if (c.a <= 0.0) {
        return finished(c);
    }
    let v = to_screen(straight(c));
    let grey = vec3<f32>(lightness(v));
    return covering(from_screen(mix(v, grey, (1.0 - near(v)) * param.amount)), c.a);
}
