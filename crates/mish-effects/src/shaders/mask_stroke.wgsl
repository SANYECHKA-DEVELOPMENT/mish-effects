// SPDX-License-Identifier: GPL-3.0-only

@fragment
fn fs_mask_stroke(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let part = soft1(p).x;
    // The layer itself, only where the brush has been.
    if (param.blend == 3u) {
        return finished(at0(p) * clamp(part, 0.0, 1.0) * param.amount);
    }
    return drawn(p, param.color.rgb, part);
}
