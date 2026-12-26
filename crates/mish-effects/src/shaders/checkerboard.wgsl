// SPDX-License-Identifier: GPL-3.0-only

// One in even cells and minus one in odd ones, its mean from `a` to `b`.
fn turn_about(a: vec2<f32>, b: vec2<f32>) -> vec2<f32> {
    let up = 1.0 - abs(a - 2.0 * floor(a * 0.5) - 1.0);
    let to = 1.0 - abs(b - 2.0 * floor(b * 0.5) - 1.0);
    return (to - up) / max(b - a, vec2<f32>(1e-6));
}

@fragment
fn fs_checkerboard(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let size = max(vec2<f32>(param.width, param.height), vec2<f32>(1e-3));
    let at = from_there(p, param.anchor) / size;
    let half = 0.5 * pixel() / size;
    let both = turn_about(at - half, at + half);
    return drawn(p, param.color.rgb, 0.5 + 0.5 * both.x * both.y);
}
