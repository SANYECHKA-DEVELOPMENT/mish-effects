// SPDX-License-Identifier: GPL-3.0-only

@fragment
fn fs_difference_key(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let c = at0(p);
    if (c.a <= 0.0) {
        return finished(c);
    }
    let other = map1(p);
    // Where the other layer has nothing, all is different.
    var far = 1.0;
    if (other.a > 0.0) {
        far = mix(1.0, apart(to_screen(straight(c)), to_screen(straight(other))), min(other.a, 1.0));
    }
    let part = past(far, param.tolerance, param.softness);
    return kept(c, select(part, 1.0 - part, param.invert == 1u));
}

// Without another layer.
@fragment
fn fs_difference_key_alone(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    return kept(at0(place(pos)), select(1.0, 0.0, param.invert == 1u));
}
