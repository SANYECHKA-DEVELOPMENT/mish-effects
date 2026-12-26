// SPDX-License-Identifier: GPL-3.0-only
// After `smooth_noise.wgsl`.

@fragment
fn fs_fractal_noise(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let own = at0(p);
    if (own.a <= 0.0) {
        return finished(own);
    }
    let scale = max(fx.scale, vec2<f32>(1e-6));
    let away = (p - param.offset) / scale;
    let s = sin(param.rotation);
    let c = cos(param.rotation);
    let turned = vec2<f32>(c * away.x + s * away.y, c * away.y - s * away.x);
    var q = turned / (param.size * vec2<f32>(param.stretch, 1.0));
    let evolution = param.evolution / 360.0;
    let cycle = i32(round(param.cycle));
    // Of the cells of this layer in pixels of the picture.
    var cell = param.size * min(param.stretch, 1.0) * min(scale.x, scale.y);
    var sum = 0.0;
    var all = 0.0;
    var weight = 1.0;
    let layers = i32(ceil(param.complexity));
    for (var i = 0; i < layers; i = i + 1) {
        // The last one comes in slowly. What is finer than the pixels is left out.
        let part = weight * min(param.complexity - f32(i), 1.0);
        let seen = clamp(cell - 1.0, 0.0, 1.0);
        all = all + part;
        var v = 0.0;
        if (seen > 0.0) {
            let seed = u32(param.seed) * 16u + u32(i);
            // Each lies somewhere else, or all would be nothing in the same places.
            v = smooth_noise(vec3<f32>(q + 0.37 * f32(i), evolution), seed, cycle);
        }
        if (param.kind == 0u) {
            sum = sum + part * seen * v;
        } else {
            // Folded at nothing. Far away it is as bright as it is on average.
            sum = sum + part * mix(0.25, abs(v), seen);
        }
        weight = weight * param.influence;
        q = q / param.detail;
        cell = cell * param.detail;
    }
    sum = sum / max(all, 1e-6);
    var v = 0.5 + 0.5 * sum;
    if (param.kind == 1u) {
        v = sum;
    }
    if (param.kind == 2u) {
        v = 1.0 - sum;
    }
    v = clamp((v - 0.5) * param.contrast + 0.5 + param.brightness, 0.0, 1.0);
    if (param.invert == 1u) {
        v = 1.0 - v;
    }
    let grey = from_screen(vec3<f32>(v)) * own.a;
    return finished(vec4<f32>(mix(own.rgb, grey, param.amount), own.a));
}
