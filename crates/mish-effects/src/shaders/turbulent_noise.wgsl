// SPDX-License-Identifier: GPL-3.0-only
// After `smooth_noise.wgsl` and `laid.wgsl`.

@fragment
fn fs_turbulent_noise(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let own = at0(p);
    if (own.a <= 0.0) {
        return finished(own);
    }
    let scale = max(fx.scale, vec2<f32>(1e-6));
    let fine = min(scale.x, scale.y);
    let cycle = i32(round(param.cycle));
    var q = (p - param.offset) / scale / param.size;
    var cell = param.size * fine;
    var sum = 0.0;
    var all = 0.0;
    var weight = 1.0;
    let layers = i32(ceil(param.complexity));
    for (var i = 0; i < layers; i = i + 1) {
        // The last one comes in slowly. What is finer than the pixels is left out.
        let part = weight * min(param.complexity - f32(i), 1.0);
        let seen = clamp(cell - 1.0, 0.0, 1.0);
        all = all + part;
        if (seen > 0.0) {
            let seed = u32(param.seed) * 16u + u32(i);
            let v = sloping_noise(vec3<f32>(q + 0.37 * f32(i), param.evolution), seed, cycle);
            sum = sum + part * seen * v.x;
            // Along the slope and not down it: nothing gathers.
            q = q + vec2<f32>(v.z, -v.y) * (0.15 * param.swirl * seen);
        }
        weight = weight * param.influence;
        q = q / param.detail;
        cell = cell * param.detail;
    }
    var v = 0.5 + 0.7 * sum / max(all, 1e-6);
    v = clamp((v - 0.5) * param.contrast + 0.5 + param.brightness, 0.0, 1.0);
    if (param.invert == 1u) {
        v = 1.0 - v;
    }
    return laid(u32(fx.numbers.x), own, from_screen(vec3<f32>(v)), param.amount);
}
