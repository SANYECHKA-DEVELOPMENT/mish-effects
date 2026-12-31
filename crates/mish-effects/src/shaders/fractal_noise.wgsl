// SPDX-License-Identifier: GPL-3.0-only
// After `smooth_noise.wgsl`.

// One number for a whole cell, which goes over into the next one with the evolution.
fn block(p: vec3<f32>, seed: u32, cycle: i32) -> f32 {
    let k = vec3<i32>(floor(p));
    var next = k.z + 1;
    var now = k.z;
    if (cycle > 0) {
        now = ((now % cycle) + cycle) % cycle;
        next = ((next % cycle) + cycle) % cycle;
    }
    let a = f32(scrambled(vec3<i32>(k.xy, now), seed) >> 8u) / 16777216.0;
    let b = f32(scrambled(vec3<i32>(k.xy, next), seed) >> 8u) / 16777216.0;
    return mix(a, b, smoothstep(0.0, 1.0, p.z - floor(p.z))) * 2.0 - 1.0;
}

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
            let there = vec3<f32>(q + 0.37 * f32(i), evolution);
            if (param.kind == 3u) {
                v = block(there, seed, cycle);
            } else {
                v = smooth_noise(there, seed, cycle);
            }
        }
        if (param.kind == 0u || param.kind == 3u || param.kind == 5u) {
            sum = sum + part * seen * v;
        } else if (param.kind == 4u) {
            // Thin where it goes through nothing.
            let thin = 1.0 - min(abs(v) * 2.0, 1.0);
            sum = sum + part * mix(0.3, thin * thin * thin, seen);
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
    if (param.kind == 5u) {
        v = floor(clamp(v, 0.0, 0.9999) * 8.0) / 7.0;
    }
    if (param.kind == 1u || param.kind == 4u) {
        v = sum;
    }
    if (param.kind == 2u) {
        v = 1.0 - sum;
    }
    v = clamp((v - 0.5) * param.contrast + 0.5 + param.brightness, 0.0, 1.0);
    if (param.invert == 1u) {
        v = 1.0 - v;
    }
    let grey = from_screen(vec3<f32>(v));
    return laid(u32(fx.numbers.x), own, grey, param.amount);
}
