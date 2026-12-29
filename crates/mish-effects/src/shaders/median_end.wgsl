// SPDX-License-Identifier: GPL-3.0-only
// After `median.wgsl`.

@fragment
fn fs_median(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let own = at0(p);
    let found = at1(p);
    return covering(found.rgb, select(own.a, clamp(found.a, 0.0, 1.0), param.alpha == 1u));
}
