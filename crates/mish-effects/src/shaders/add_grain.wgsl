// SPDX-License-Identifier: GPL-3.0-only

// Smooth random numbers with a deviation of 1 everywhere, `size` pixels of the layer from one to
// the next.
fn grains(p: vec2<f32>, size: f32, frame: i32, seed: u32) -> vec3<f32> {
    let q = cell_of(p) / size;
    let first = floor(q - 0.5);
    var sum = vec3<f32>(0.0);
    var all = 0.0;
    for (var i = 0; i < 16; i = i + 1) {
        let c = first + vec2<f32>(f32(i % 4 - 1), f32(i / 4 - 1));
        let d = q - 0.5 - c;
        let w = exp(-2.0 * dot(d, d));
        sum = sum + w * random3(scrambled(vec3<i32>(vec2<i32>(c), frame), seed));
        all = all + w * w;
    }
    return sum / sqrt(all);
}

@fragment
fn fs_grain(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let own = at0(p);
    let size = max(param.size, 0.1);
    let n = grains(p, size, i32(fx.numbers.x), u32(param.seed));
    let grey = vec3<f32>((n.r + n.g + n.b) * 0.57735027);
    let c = param.color;
    let mixed = mix(grey, n, c) / sqrt((1.0 - c) * (1.0 - c) + c * c + 1.1547005 * c * (1.0 - c));
    let y = brightness(vec4<f32>(straight(vec4<f32>(own.rgb, max(own.a, 1e-6))), 1.0));
    let tone = dot(tones(y), vec3<f32>(param.shadows, param.midtones, param.highlights));
    let wide = min(size * sqrt(fx.scale.x * fx.scale.y), 1.0);
    return with_grain(own, mixed * (param.amount * tone * wide));
}
