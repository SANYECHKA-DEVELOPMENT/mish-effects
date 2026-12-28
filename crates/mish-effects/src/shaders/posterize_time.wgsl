// SPDX-License-Identifier: GPL-3.0-only

// The picture of another moment as it is.
@fragment
fn fs_posterize_time(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    return finished(at0(place(pos)));
}
