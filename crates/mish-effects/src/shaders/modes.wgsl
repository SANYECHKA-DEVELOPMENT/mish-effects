// SPDX-License-Identifier: GPL-3.0-only
// What the blending modes make of two colours that are not premultiplied: `b` is below, `s` comes
// over it. The numbers follow BlendMode::ALL. The compositor uses them too, and src/blend.rs of
// mish-render has them for the processor: keep both in step.

const LUMA_NS = vec3<f32>(0.3, 0.59, 0.11);

fn unpremult(c: vec4<f32>) -> vec3<f32> {
    if (c.a > 0.0) {
        // WGSL division is accurate to 2.5 ulp, so white (c == a) may come out just under
        // 1 and land on the wrong side of a threshold. Make that case exact, as on the CPU.
        return select(c.rgb / c.a, vec3<f32>(1.0), c.rgb == vec3<f32>(c.a));
    }
    return vec3<f32>(0.0);
}

fn screen1(b: f32, s: f32) -> f32 { return b + s - b * s; }

fn color_burn(b: f32, s: f32) -> f32 {
    // WHITE_EPS in blend.rs: unpremultiplied white may come out a little under 1.
    if (b >= 1.0 - 1.0 / 1048576.0) { return 1.0; }
    if (s <= 0.0) { return 0.0; }
    return 1.0 - min((1.0 - b) / s, 1.0);
}

fn color_dodge(b: f32, s: f32) -> f32 {
    if (b <= 0.0) { return 0.0; }
    if (s >= 1.0) { return 1.0; }
    return min(b / (1.0 - s), 1.0);
}

fn hard_light(b: f32, s: f32) -> f32 {
    if (s <= 0.5) { return b * 2.0 * s; }
    return screen1(b, 2.0 * s - 1.0);
}

fn soft_light(b: f32, s: f32) -> f32 {
    if (s <= 0.5) { return b - (1.0 - 2.0 * s) * b * (1.0 - b); }
    var d: f32;
    if (b <= 0.25) {
        d = ((16.0 * b - 12.0) * b + 4.0) * b;
    } else {
        d = sqrt(max(b, 0.0));
    }
    return b + (2.0 * s - 1.0) * (d - b);
}

fn separable(mode: u32, b: f32, s: f32) -> f32 {
    switch mode {
        case 3u: { return min(b, s); }
        case 4u: { return b * s; }
        case 5u, 6u: { return color_burn(b, s); }
        case 7u: { return b + s - 1.0; }
        case 10u: { return max(b, s); }
        case 11u: { return screen1(b, s); }
        case 12u, 13u: { return color_dodge(b, s); }
        case 14u: { return b + s; }
        case 16u: { return hard_light(s, b); }
        case 17u: { return soft_light(b, s); }
        case 18u: { return hard_light(b, s); }
        case 19u: { return b + 2.0 * s - 1.0; }
        case 20u: {
            if (s <= 0.5) { return color_burn(b, 2.0 * s); }
            return color_dodge(b, 2.0 * s - 1.0);
        }
        case 21u: {
            if (s <= 0.5) { return min(b, 2.0 * s); }
            return max(b, 2.0 * s - 1.0);
        }
        case 22u: {
            if (b + s >= 1.0) { return 1.0; }
            return 0.0;
        }
        case 23u, 24u: { return abs(b - s); }
        case 25u: { return b + s - 2.0 * b * s; }
        case 26u: { return b - s; }
        case 27u: {
            if (s > 0.0) { return b / s; }
            if (b > 0.0) { return 1.0; }
            return 0.0;
        }
        default: { return s; }
    }
}

fn lum(c: vec3<f32>) -> f32 { return dot(c, LUMA_NS); }

fn clip_color(c0: vec3<f32>) -> vec3<f32> {
    var c = c0;
    let l = lum(c);
    let n = min(min(c.r, c.g), c.b);
    let x = max(max(c.r, c.g), c.b);
    // A grey has n = x = l: nothing to clip, and the formulas would divide 0 by 0.
    if (n < 0.0 && l > n) {
        c = l + (c - l) * l / (l - n);
    }
    if (x > 1.0 && x > l) {
        c = l + (c - l) * (1.0 - l) / (x - l);
    }
    return c;
}

fn set_lum(c: vec3<f32>, l: f32) -> vec3<f32> {
    let d = l - lum(c);
    return clip_color(c + d);
}

fn sat(c: vec3<f32>) -> f32 {
    return max(max(c.r, c.g), c.b) - min(min(c.r, c.g), c.b);
}

fn set_sat(c: vec3<f32>, s: f32) -> vec3<f32> {
    let n = min(min(c.r, c.g), c.b);
    let x = max(max(c.r, c.g), c.b);
    if (x > n) {
        return (c - n) * s / (x - n);
    }
    return vec3<f32>(0.0);
}

fn non_separable(mode: u32, b: vec3<f32>, s: vec3<f32>) -> vec3<f32> {
    switch mode {
        case 8u: {
            if (lum(s) < lum(b)) { return s; }
            return b;
        }
        case 15u: {
            if (lum(s) > lum(b)) { return s; }
            return b;
        }
        case 28u: { return set_lum(set_sat(s, sat(b)), lum(b)); }
        case 29u: { return set_lum(set_sat(b, sat(s)), lum(b)); }
        case 30u: { return set_lum(s, lum(b)); }
        default: { return set_lum(b, lum(s)); }
    }
}

// Any mode that has a formula for two colours.
fn both(mode: u32, b: vec3<f32>, s: vec3<f32>) -> vec3<f32> {
    if (mode == 8u || mode == 15u || (mode >= 28u && mode <= 31u)) {
        return non_separable(mode, b, s);
    }
    return vec3<f32>(separable(mode, b.r, s.r), separable(mode, b.g, s.g), separable(mode, b.b, s.b));
}
