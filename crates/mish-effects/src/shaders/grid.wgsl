// SPDX-License-Identifier: GPL-3.0-only

// How much of all lines lies between the first one and `u`.
fn lines_to(u: vec2<f32>, size: vec2<f32>, wide: vec2<f32>) -> vec2<f32> {
    let k = floor(u / size + 0.5);
    return k * wide + clamp(u - k * size, -0.5 * wide, 0.5 * wide);
}

@fragment
fn fs_grid(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let size = max(vec2<f32>(param.width, param.height), vec2<f32>(1e-3));
    let wide = min(vec2<f32>(param.border), size);
    let at = from_there(p, param.anchor);
    let half = 0.5 * pixel();
    let part = (lines_to(at + half, size, wide) - lines_to(at - half, size, wide)) / (2.0 * half);
    let free = clamp(1.0 - part, vec2<f32>(0.0), vec2<f32>(1.0));
    return drawn(p, param.color.rgb, 1.0 - free.x * free.y);
}
