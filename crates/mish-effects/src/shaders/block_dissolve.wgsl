// SPDX-License-Identifier: GPL-3.0-only
// After `smooth_noise.wgsl`.

// What is left of one block. Each has its own moment.
fn left_of(k: vec2<i32>) -> f32 {
    let own = f32(scrambled(vec3<i32>(k, 0), u32(param.seed)) >> 8u) / 16777216.0;
    if (param.softness <= 0.0) {
        return select(0.0, 1.0, own >= param.completion);
    }
    let soft = max(param.softness, 1e-3);
    let t = clamp((own - param.completion * (1.0 + soft)) / soft + 1.0, 0.0, 1.0);
    return t * t * (3.0 - 2.0 * t);
}

@fragment
fn fs_block_dissolve(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    if (param.completion >= 1.0) {
        return finished(vec4<f32>(0.0));
    }
    // In blocks, from the corner of the layer.
    let long = vec2<f32>(length(fx.across), length(fx.down));
    let size = max(vec2<f32>(param.width.x, param.height.y), vec2<f32>(1e-3));
    let at = on_layer(p) * long / size;
    // The mean over the width of an edge, a pixel at least.
    let wide = max(1.0 / size, vec2<f32>(param.feather));
    if (max(wide.x, wide.y) > 8.0) {
        // So many blocks in a pixel that only how many of them are left is to be seen.
        return finished(at0(p) * (1.0 - param.completion));
    }
    let first = at - 0.5 * wide;
    let last = at + 0.5 * wide;
    let k = vec2<i32>(floor(first));
    let n = vec2<i32>(floor(last)) - k;
    var sum = 0.0;
    for (var y = 0; y <= n.y; y = y + 1) {
        for (var x = 0; x <= n.x; x = x + 1) {
            let c = k + vec2<i32>(x, y);
            let corner = vec2<f32>(c);
            let part = max(min(last, corner + 1.0) - max(first, corner), vec2<f32>(0.0)) / wide;
            if (part.x * part.y > 0.0) {
                sum = sum + left_of(c) * part.x * part.y;
            }
        }
    }
    return finished(at0(p) * clamp(sum, 0.0, 1.0));
}
