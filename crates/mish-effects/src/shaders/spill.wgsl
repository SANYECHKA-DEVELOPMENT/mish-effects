// SPDX-License-Identifier: GPL-3.0-only
// What stands out of the colour of the screen in the subject is light that fell on it from there.

@fragment
fn fs_spill(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let c = at0(place(pos));
    if (c.a <= 0.0) {
        return finished(c);
    }
    let k = strongest(to_light(param.color.rgb));
    let v = strongest_first(to_light(straight(c)), k);
    let less = max(excess(v, param.protect), 0.0) * param.amount;
    var out = back_in_order(vec3<f32>(v.x - less, v.yz), k);
    if (param.keep_light == 1u) {
        out = out + lightness(back_in_order(vec3<f32>(less, 0.0, 0.0), k)) * to_light(param.tint.rgb);
    }
    return covering(from_light(out), c.a);
}
