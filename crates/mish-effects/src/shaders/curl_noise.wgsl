// SPDX-License-Identifier: GPL-3.0-only
// After `smooth_noise.wgsl` and `laid.wgsl`.

@fragment
fn fs_curl_noise(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let own = at0(p);
    if (own.a <= 0.0) {
        return finished(own);
    }
    let scale = max(fx.scale, vec2<f32>(1e-6));
    let fine = min(scale.x, scale.y);
    let cycle = i32(round(param.cycle));
    let start = (p - param.offset) / scale;
    let seed = u32(param.seed) * 16u;
    // Thinner than a pixel nothing is seen but their mean.
    let thick = max(param.thickness, 1.0 / fine);
    let seen = clamp(param.thickness * fine, 0.0, 1.0);
    // To both sides along the flow, and all that is met brought together.
    let steps = i32(fx.numbers.y);
    let step_ = fx.numbers.z;
    var sum = 0.0;
    var squares = 0.0;
    for (var side = 0; side < 2; side = side + 1) {
        var at = start;
        for (var i = 0; i < steps; i = i + 1) {
            if (side == 0 || i > 0) {
                let weight = 1.0 - f32(i) / f32(steps);
                sum = sum + weight * smooth_noise(vec3<f32>(at / thick, 0.5), seed + 1u, 0);
                squares = squares + weight * weight;
            }
            let v = sloping_noise(vec3<f32>(at / param.size, param.evolution), seed, cycle);
            let way = vec2<f32>(v.z, -v.y);
            at = at + way * (step_ * select(1.0, -1.0, side == 1));
        }
    }
    // As strong as one alone, however many there were.
    var v = 0.5 + 0.8 * seen * sum / sqrt(max(squares, 1e-6));
    v = clamp((v - 0.5) * param.contrast + 0.5 + param.brightness, 0.0, 1.0);
    if (param.invert == 1u) {
        v = 1.0 - v;
    }
    return laid(u32(fx.numbers.x), own, from_screen(vec3<f32>(v)), param.amount);
}
