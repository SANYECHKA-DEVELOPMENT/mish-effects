// SPDX-License-Identifier: GPL-3.0-only
// Blending modes. The CPU reference with the formulas is src/blend.rs; keep both in step.
// Mode numbers follow BlendMode::ALL. The formula of each is in modes.wgsl of mish-effects.

struct BlendU {
    mode: u32,
    seed: u32,
    // bit 0 preserve transparency, bit 1 clamp, bit 2 quantize to 8 bits, bit 3 matte,
    // bit 4 an adjustment layer
    flags: u32,
    matte_mode: u32,
    // the texture's corner in the whole frame, for the dissolve pattern
    origin: vec2<u32>,
    pad: vec2<u32>,
};

@group(0) @binding(0) var<uniform> bu: BlendU;
@group(0) @binding(1) var below: texture_2d<f32>;
@group(0) @binding(2) var layer: texture_2d<f32>;
@group(0) @binding(3) var matte: texture_2d<f32>;
// What an adjustment layer puts in place of what is below, as far as `layer` covers it.
@group(0) @binding(4) var instead: texture_2d<f32>;

const LUMA_709 = vec3<f32>(0.2126, 0.7152, 0.0722);

fn hash_u(x: u32, y: u32, seed: u32) -> u32 {
    var v = x * 0x9E3779B9u + y * 0x85EBCA6Bu + seed * 0xC2B2AE35u;
    v = v * 747796405u + 2891336453u;
    let w = ((v >> ((v >> 28u) + 4u)) ^ v) * 277803737u;
    return (w >> 22u) ^ w;
}

fn hash01(x: u32, y: u32, seed: u32) -> f32 {
    return f32(hash_u(x, y, seed) >> 8u) / 16777216.0;
}

fn matte_factor(mode: u32, m: vec4<f32>) -> f32 {
    // Clamped to 0..1 like matte_factor in blend.rs (HDR mattes in 32 bit mode).
    let luma = dot(m.rgb, LUMA_709);
    var f: f32;
    switch mode {
        case 0u: { f = m.a; }
        case 1u: { f = 1.0 - m.a; }
        case 2u: { f = luma; }
        default: { f = 1.0 - luma; }
    }
    return clamp(f, 0.0, 1.0);
}

fn blend_px(dst: vec4<f32>, src0: vec4<f32>, mt: vec4<f32>, px: vec2<u32>) -> vec4<f32> {
    let mode = bu.mode;
    var s = src0;
    if ((bu.flags & 8u) != 0u) {
        s = s * matte_factor(bu.matte_mode, mt);
    }
    let preserve = (bu.flags & 1u) != 0u;
    if (preserve) {
        s = s * dst.a;
    }
    let sa = s.a;
    let da = dst.a;
    let uni = sa + da - sa * da;
    var o: vec4<f32>;
    switch mode {
        case 9u: { o = vec4<f32>(s.rgb + dst.rgb, uni); }
        case 36u: { o = vec4<f32>(s.rgb + dst.rgb, min(sa + da, 1.0)); }
        case 37u: { o = vec4<f32>(s.rgb + (1.0 - sa) * dst.rgb, uni); }
        case 32u, 33u, 34u, 35u: {
            let luma = dot(s.rgb, LUMA_709);
            var f: f32;
            if (mode == 32u) { f = sa; }
            else if (mode == 33u) { f = luma; }
            else if (mode == 34u) { f = 1.0 - sa; }
            else { f = 1.0 - luma; }
            o = dst * f;
        }
        case 1u, 2u: {
            if (hash01(px.x, px.y, bu.seed) < sa) {
                o = vec4<f32>(unpremult(s), 1.0);
            } else {
                o = dst;
            }
        }
        default: {
            let classic = mode == 6u || mode == 13u || mode == 24u;
            var cb: vec3<f32>;
            var cs: vec3<f32>;
            if (classic) {
                cb = dst.rgb;
                cs = s.rgb;
            } else {
                cb = unpremult(dst);
                cs = unpremult(s);
            }
            let bm = both(mode, cb, cs);
            let us = unpremult(s);
            o = vec4<f32>((1.0 - da) * sa * us + (1.0 - sa) * dst.rgb + sa * da * bm, uni);
        }
    }
    if (preserve) {
        o.a = da;
    }
    if ((bu.flags & 2u) != 0u) {
        o = clamp(o, vec4<f32>(0.0), vec4<f32>(1.0));
    }
    if ((bu.flags & 4u) != 0u) {
        o = floor(o * 255.0 + 0.5) / 255.0;
    }
    return o;
}

fn adjusted(d: vec4<f32>, s: vec4<f32>, cover: f32) -> vec4<f32> {
    var o = mix(d, s, cover);
    if ((bu.flags & 1u) != 0u) {
        o = vec4<f32>(unpremult(o) * d.a, d.a);
    }
    if ((bu.flags & 2u) != 0u) {
        o = clamp(o, vec4<f32>(0.0), vec4<f32>(1.0));
    }
    if ((bu.flags & 4u) != 0u) {
        o = floor(o * 255.0 + 0.5) / 255.0;
    }
    return o;
}

@fragment
fn fs_blend(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = vec2<i32>(pos.xy);
    let d = textureLoad(below, p, 0);
    let s = textureLoad(layer, p, 0);
    var m = vec4<f32>(0.0);
    if ((bu.flags & 8u) != 0u) {
        m = textureLoad(matte, p, 0);
    }
    if ((bu.flags & 16u) != 0u) {
        var cover = s.a;
        if ((bu.flags & 8u) != 0u) {
            cover = cover * matte_factor(bu.matte_mode, m);
        }
        return stored(adjusted(d, textureLoad(instead, p, 0), cover));
    }
    return stored(blend_px(d, s, m, vec2<u32>(p) + bu.origin));
}
