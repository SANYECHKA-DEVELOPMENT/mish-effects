// SPDX-License-Identifier: GPL-3.0-only
// After `drawn.wgsl`: what a brush has left, as strong as it was there.

@fragment
fn fs_marks(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let left = soft1(p);
    return drawn(p, param.color.rgb, left.x * left.y);
}
