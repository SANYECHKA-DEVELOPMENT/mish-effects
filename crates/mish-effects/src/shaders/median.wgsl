// SPDX-License-Identifier: GPL-3.0-only
// The colour that half of those around are darker than, each of red, green and blue for itself.
// It is closed in on: three times the part between the least and the most is cut in eight. Pixels
// count by how opaque they are. The one shader is behind two effects, so it knows no `param`.

// The farthest place that is looked at, in steps of `numbers.zw`.
const FAR: i32 = 5;

// `numbers.xy` is the radius in those steps.
fn share(by: vec2<i32>) -> f32 {
    let r = max(fx.numbers.xy, vec2<f32>(1e-3));
    let d = length(vec2<f32>(by) / r);
    return clamp((1.0 - d) * max(r.x, r.y) + 0.5, 0.0, 1.0);
}

// Colour, not multiplied, and alpha.
fn seen(p: vec2<f32>, k: vec2<i32>, by: vec2<i32>) -> vec4<f32> {
    var c: vec4<f32>;
    if (all(fx.numbers.zw == vec2<f32>(1.0))) {
        c = texel0(k + by);
    } else {
        c = at0(p + vec2<f32>(by) * fx.numbers.zw);
    }
    let a = max(c.a, 0.0);
    return vec4<f32>(straight(vec4<f32>(c.rgb, max(a, 1e-6))), a);
}

const ACROSS: i32 = 11;
const PLACES: i32 = 121;

@fragment
fn fs_least(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let k = under(p);
    var least = vec4<f32>(65504.0);
    for (var i = 0; i < PLACES; i = i + 1) {
        let by = vec2<i32>(i % ACROSS - FAR, i / ACROSS - FAR);
        if (share(by) > 0.0) {
            let c = seen(p, k, by);
            least = min(least, vec4<f32>(select(vec3<f32>(65504.0), c.rgb, c.a > 0.0), c.a));
        }
    }
    return finished(least);
}

@fragment
fn fs_most(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let k = under(p);
    var most = vec4<f32>(-65504.0);
    for (var i = 0; i < PLACES; i = i + 1) {
        let by = vec2<i32>(i % ACROSS - FAR, i / ACROSS - FAR);
        if (share(by) > 0.0) {
            let c = seen(p, k, by);
            most = max(most, vec4<f32>(select(vec3<f32>(-65504.0), c.rgb, c.a > 0.0), c.a));
        }
    }
    return finished(most);
}

// Where a pixel lies between the least and the most.
fn between(c: vec4<f32>, least: vec4<f32>, most: vec4<f32>) -> vec4<f32> {
    return (c - least) / max(most - least, vec4<f32>(1e-6));
}

// Reads the picture, the least, the most and how far it got; `wide` is how
// large the parts are that it finds the right one of.
fn closer(pos: vec4<f32>, before: vec4<f32>, wide: f32) -> vec4<f32> {
    let p = place(pos);
    let k = under(p);
    let least = at1(p);
    let most = at2(p);
    var all = vec4<f32>(0.0);
    var n1 = vec4<f32>(0.0);
    var n2 = vec4<f32>(0.0);
    var n3 = vec4<f32>(0.0);
    var n4 = vec4<f32>(0.0);
    var n5 = vec4<f32>(0.0);
    var n6 = vec4<f32>(0.0);
    var n7 = vec4<f32>(0.0);
    for (var i = 0; i < PLACES; i = i + 1) {
        let by = vec2<i32>(i % ACROSS - FAR, i / ACROSS - FAR);
        let part = share(by);
        if (part > 0.0) {
            let c = seen(p, k, by);
            let w = part * vec4<f32>(c.aaa, 1.0);
            let t = (between(c, least, most) - before) / wide;
            all = all + w;
            n1 = n1 + select(vec4<f32>(0.0), w, t < vec4<f32>(1.0));
            n2 = n2 + select(vec4<f32>(0.0), w, t < vec4<f32>(2.0));
            n3 = n3 + select(vec4<f32>(0.0), w, t < vec4<f32>(3.0));
            n4 = n4 + select(vec4<f32>(0.0), w, t < vec4<f32>(4.0));
            n5 = n5 + select(vec4<f32>(0.0), w, t < vec4<f32>(5.0));
            n6 = n6 + select(vec4<f32>(0.0), w, t < vec4<f32>(6.0));
            n7 = n7 + select(vec4<f32>(0.0), w, t < vec4<f32>(7.0));
        }
    }
    // Not quite half: which of two that are right in the middle must not hang on a rounding.
    let half = 0.4999 * all;
    let steps = step(n1, half) + step(n2, half) + step(n3, half) + step(n4, half) + step(n5, half)
        + step(n6, half) + step(n7, half);
    return before + steps * wide;
}

@fragment
fn fs_eighth(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    return finished(closer(pos, vec4<f32>(0.0), 0.125));
}

@fragment
fn fs_sixty_fourth(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    return finished(closer(pos, at3(place(pos)), 0.015625));
}

@fragment
fn fs_last_part(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    return finished(closer(pos, at3(place(pos)), 0.001953125));
}

// The mean of the pixels in the part that is left: if it is one, exactly that. Not multiplied.
@fragment
fn fs_middle(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let k = under(p);
    let least = at1(p);
    let most = at2(p);
    let from_there = at3(p);
    var sum = vec4<f32>(0.0);
    var all = vec4<f32>(0.0);
    for (var i = 0; i < PLACES; i = i + 1) {
        let by = vec2<i32>(i % ACROSS - FAR, i / ACROSS - FAR);
        let part = share(by);
        if (part > 0.0) {
            let c = seen(p, k, by);
            let t = (between(c, least, most) - from_there) * 512.0;
            let last = from_there > vec4<f32>(0.9975);
            let mine = (t >= vec4<f32>(0.0)) & ((t < vec4<f32>(1.0)) | last);
            let w = select(vec4<f32>(0.0), part * vec4<f32>(c.aaa, 1.0), mine);
            sum = sum + c * w;
            all = all + w;
        }
    }
    let guess = mix(least, most, from_there);
    return finished(select(guess, sum / max(all, vec4<f32>(1e-6)), all > vec4<f32>(1e-6)));
}
