// SPDX-License-Identifier: GPL-3.0-only
// After `places.wgsl` and an effect that says with `source(p)` which place of the picture is seen
// at `p`.

@fragment
fn fs_warp(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let h = vec2<f32>(0.5, 0.0);
    let right = source(p + h.xy) - source(p - h.xy);
    let below = source(p + h.yx) - source(p - h.yx);
    let wide = vec2<f32>(length(right), length(below));
    let n = places(wide, 5.0);
    var sum = vec4<f32>(0.0);
    for (var y = 0; y < n.y; y = y + 1) {
        for (var x = 0; x < n.x; x = x + 1) {
            let at = one_of(x, y, n, wide);
            sum = sum + at0(source(p + at));
        }
    }
    return finished(sum / f32(n.x * n.y));
}
