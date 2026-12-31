// SPDX-License-Identifier: GPL-3.0-only
// After `places.wgsl` and an effect that says with `source(p)` which place of the picture is seen
// at `p`. As `fs_warp`, but `source` takes long: it is worked out once, and what is around it is told
// by the pixels beside.

@fragment
fn fs_pulled(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let there = source(place(pos));
    let across = dpdxFine(there);
    let down = dpdyFine(there);
    let wide = vec2<f32>(length(across), length(down));
    let n = places(wide, 5.0);
    var sum = vec4<f32>(0.0);
    for (var y = 0; y < n.y; y = y + 1) {
        for (var x = 0; x < n.x; x = x + 1) {
            let at = one_of(x, y, n, wide);
            sum = sum + at0(there + across * at.x + down * at.y);
        }
    }
    return finished(sum / f32(n.x * n.y));
}
