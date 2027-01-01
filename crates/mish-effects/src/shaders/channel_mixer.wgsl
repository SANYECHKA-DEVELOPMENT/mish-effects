// SPDX-License-Identifier: GPL-3.0-only

@fragment
fn fs_channel_mixer(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let c = at0(place(pos));
    if (c.a <= 0.0) {
        return finished(c);
    }
    let v = to_screen(straight(c));
    let red = dot(v, vec3<f32>(param.red_red, param.red_green, param.red_blue)) + param.red_more;
    let green = dot(v, vec3<f32>(param.green_red, param.green_green, param.green_blue)) + param.green_more;
    let blue = dot(v, vec3<f32>(param.blue_red, param.blue_green, param.blue_blue)) + param.blue_more;
    let out = select(vec3<f32>(red, green, blue), vec3<f32>(red), param.one != 0u);
    return covering(from_screen(out), c.a);
}
