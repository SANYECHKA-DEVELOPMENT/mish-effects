// SPDX-License-Identifier: GPL-3.0-only

@fragment
fn fs_fill(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let c = at0(place(pos));
    return finished(vec4<f32>(mix(c.rgb, param.color.rgb * c.a, param.amount), c.a));
}

// How much of a pixel is in the mask, and that it is known.
@fragment
fn fs_fill_known(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    return finished(vec4<f32>(at1(place(pos)).x, 0.0, 0.0, 1.0));
}

@fragment
fn fs_fill_part(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let c = at0(p);
    let soft = soft1(p);
    var part = clamp(soft.x / max(soft.w, 1e-3), 0.0, 1.0);
    if (param.within == 2u) {
        part = 1.0 - part;
    }
    return finished(vec4<f32>(mix(c.rgb, param.color.rgb * c.a, param.amount * part), c.a));
}
