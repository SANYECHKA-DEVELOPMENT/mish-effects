// SPDX-License-Identifier: GPL-3.0-only
// After `bands.wgsl`: grain with the same bands as that of another layer, seen where `place` says.

@fragment
fn fs_other(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    return finished(taken_apart(map0(p) * reached0(p)));
}

// 1 where the other layer is, 0 beside it.
fn reached0(p: vec2<f32>) -> f32 {
    let q = vec2<f32>(dot(fx.map_x.xyz, vec3<f32>(p, 1.0)), dot(fx.map_y.xyz, vec3<f32>(p, 1.0)));
    let size = vec2<f32>(textureDimensions(input0));
    return select(0.0, 1.0, all(q >= vec2<f32>(0.0)) && all(q <= size));
}

// The bands overlap: how much of the bands of new noise, two by two, is seen in each of them.
const SEEN_0: mat4x4<f32> = mat4x4<f32>(
    7.2112e-1, 2.9749e-2, 6.5565e-4, 1.7544e-5,
    2.9749e-2, 1.0279e-2, 5.2637e-4, 1.1332e-5,
    6.5565e-4, 5.2637e-4, 1.7916e-4, 8.7208e-6,
    1.7544e-5, 1.1332e-5, 8.7208e-6, 2.9082e-6,
);
const SEEN_1: mat4x4<f32> = mat4x4<f32>(
    1.0279e-2, 7.4544e-3, 9.1221e-4, 2.1955e-5,
    7.4544e-3, 8.2500e-3, 1.7970e-3, 5.7757e-5,
    9.1221e-4, 1.7970e-3, 1.0273e-3, 8.7806e-5,
    2.1955e-5, 5.7757e-5, 8.7806e-5, 3.4752e-5,
);
const SEEN_2: mat4x4<f32> = mat4x4<f32>(
    1.7916e-4, 4.1571e-4, 3.4492e-4, 4.9264e-5,
    4.1571e-4, 1.0273e-3, 9.6870e-4, 1.6347e-4,
    3.4492e-4, 9.6870e-4, 1.2490e-3, 3.3688e-4,
    4.9264e-5, 1.6347e-4, 3.3688e-4, 2.1070e-4,
);
const SEEN_3: mat4x4<f32> = mat4x4<f32>(
    2.9082e-6, 1.0011e-5, 2.3612e-5, 2.0127e-5,
    1.0011e-5, 3.4752e-5, 8.3347e-5, 7.3511e-5,
    2.3612e-5, 8.3347e-5, 2.1070e-4, 2.0907e-4,
    2.0127e-5, 7.3511e-5, 2.0907e-4, 2.7814e-4,
);

// How much of each band of new noise makes these strengths. It is got nearer to step by step: all
// parts are above nothing, so that it always gets there.
fn shares(strength: vec4<f32>) -> vec4<f32> {
    // Of noise that is new in every pixel.
    var g = strength / vec4<f32>(0.8908, 0.2007, 0.0855, 0.0412);
    let top = max(max(g.x, g.y), max(g.z, g.w));
    if (top <= 1e-6) {
        return vec4<f32>(0.0);
    }
    let want = strength * strength / (top * top);
    g = g / top;
    for (var i = 0; i < 40; i = i + 1) {
        let got = vec4<f32>(dot(g, SEEN_0 * g), dot(g, SEEN_1 * g), dot(g, SEEN_2 * g), dot(g, SEEN_3 * g));
        g = clamp(g * sqrt(want / max(got, vec4<f32>(1e-12))), vec4<f32>(0.0), vec4<f32>(20.0));
    }
    return g * top;
}

@fragment
fn fs_shares(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    var v = vec4<f32>(0.0);
    if (is_first(pos)) {
        v = shares(texel0(vec2<i32>(0)));
    }
    return finished(v);
}

// New in every pixel. `numbers.x` is the frame.
@fragment
fn fs_white(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let k = vec2<i32>(floor(place(pos) - fx.origin + 1e-3));
    let h = scrambled(vec3<i32>(k, i32(fx.numbers.x)), u32(param.seed));
    return finished(vec4<f32>(random3(h), 1.0));
}

// The bands of that, all of one part: those of the brightness, or of a difference.
fn white_bands(k: vec2<i32>, part: i32) -> vec4<f32> {
    let a = texel0(k)[part];
    let b = texel1(k)[part];
    let c = texel2(k)[part];
    let d = texel3(k)[part];
    let e = texel4(k)[part];
    return vec4<f32>(a - b, b - c, c - d, d - e);
}

// Noise with the bands of the other layer: the brightness as in its shadows, middle and lights.
@fragment
fn fs_bright_grain(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let v = white_bands(under(place(pos)), 0);
    let o = vec2<i32>(0);
    return finished(vec4<f32>(dot(v, texel5(o)), dot(v, texel6(o)), dot(v, texel7(o)), 1.0));
}

// The two differences.
@fragment
fn fs_color_grain(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let k = under(place(pos));
    let o = vec2<i32>(0);
    let a = dot(white_bands(k, 1), texel5(o));
    let b = dot(white_bands(k, 2), texel6(o));
    return finished(vec4<f32>(a, b, 0.0, 1.0));
}

@fragment
fn fs_match_grain(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let k = under(p);
    let own = at0(p);
    let y = brightness(vec4<f32>(straight(vec4<f32>(own.rgb, max(own.a, 1e-6))), 1.0));
    let n = vec3<f32>(dot(texel1(k).xyz, tones(y)), texel2(k).xy * param.color * dot(texel3(vec2<i32>(0)).xyz, tones(y)));
    return with_grain(own, together(n) * param.amount);
}
