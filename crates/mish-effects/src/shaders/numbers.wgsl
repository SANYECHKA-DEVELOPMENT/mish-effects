// SPDX-License-Identifier: GPL-3.0-only

@fragment
fn fs_numbers(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    return drawn(p, param.color.rgb, at1(p).x);
}
