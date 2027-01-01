// SPDX-License-Identifier: GPL-3.0-only
// Every tone goes to where it is in the row of all pixels from dark to bright.

const SIDE: i32 = 96;

fn counted(c: vec4<f32>) -> vec3<f32> {
    let v = clamp(to_screen(straight(c)), vec3<f32>(0.0), vec3<f32>(1.0));
    return select(v, vec3<f32>(lightness(v)), param.way == 0u);
}

// `numbers`: how many pixels wide the table is, and how many it has.
// Each has the part of the picture that is darker than its end.
@fragment
fn fs_table(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let at = vec2<i32>(pos.xy);
    let width = i32(fx.numbers.x);
    let i = at.y * width + at.x;
    if (at.x >= width || i >= i32(fx.numbers.y)) {
        return finished(vec4<f32>(0.0));
    }
    let edge = vec3<f32>(f32(i + 1) / fx.numbers.y);
    let has_edges = abs(fx.across.x * fx.down.y - fx.across.y * fx.down.x) > 1e-9;
    var below = vec3<f32>(0.0);
    var all = 0.0;
    for (var k = 0; k < SIDE * SIDE; k = k + 1) {
        let q = (vec2<f32>(f32(k % SIDE), f32(k / SIDE)) + 0.5) / f32(SIDE);
        let c = texel0(under(select(fx.size * q, from_layer(q), has_edges)));
        // An edge says nothing about the colours.
        if (c.a < 0.5) {
            continue;
        }
        below = below + select(vec3<f32>(0.0), vec3<f32>(1.0), counted(c) < edge);
        all = all + 1.0;
    }
    return finished(vec4<f32>(select(edge, below / max(all, 1.0), all > 0.0), 1.0));
}

// The part that is darker than the end of a step, 0 before the first and 1 after the last.
fn part(i: i32) -> vec3<f32> {
    if (i < 0) {
        return vec3<f32>(0.0);
    }
    if (i >= i32(fx.numbers.y) - 1) {
        return vec3<f32>(1.0);
    }
    let width = i32(fx.numbers.x);
    return texel1(vec2<i32>(i % width, i / width)).rgb;
}

fn rank(x: vec3<f32>) -> vec3<f32> {
    let at = x * fx.numbers.y;
    let i = min(vec3<i32>(at), vec3<i32>(i32(fx.numbers.y) - 1));
    let t = at - vec3<f32>(i);
    let before = vec3<f32>(part(i.r - 1).r, part(i.g - 1).g, part(i.b - 1).b);
    return mix(before, vec3<f32>(part(i.r).r, part(i.g).g, part(i.b).b), t);
}

// The darkest and the brightest tone there is, by halving.
fn ends() -> mat2x3<f32> {
    var out: mat2x3<f32>;
    let count = i32(fx.numbers.y);
    for (var k = 0; k < 3; k = k + 1) {
        var dark = 0;
        var bright = count - 1;
        for (var step = 128; step > 0; step = step / 2) {
            if (dark + step < count && part(dark + step - 1)[k] <= 0.0) {
                dark = dark + step;
            }
            if (bright - step >= 0 && part(bright - step)[k] >= 1.0) {
                bright = bright - step;
            }
        }
        out[0][k] = f32(dark) / f32(count);
        out[1][k] = f32(bright + 1) / f32(count);
    }
    return out;
}

// How far the tones of the picture may be spread: one of a single tone has no row, and stays. One
// answer for all of it, so only the first pixel is worked out.
@fragment
fn fs_sure(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    var sure = vec3<f32>(0.0);
    if (pos.x < 1.0 && pos.y < 1.0) {
        let found = ends();
        sure = smoothstep(vec3<f32>(0.0), vec3<f32>(0.125), found[1] - found[0] - 1.0 / fx.numbers.y);
    }
    return finished(vec4<f32>(sure, 1.0));
}

@fragment
fn fs_equalize(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let c = at0(place(pos));
    if (c.a <= 0.0) {
        return finished(c);
    }
    let v = to_screen(straight(c));
    let sure = texel2(vec2<i32>(0)).rgb;
    let x = clamp(v, vec3<f32>(0.0), vec3<f32>(1.0));
    var out: vec3<f32>;
    if (param.way == 0u) {
        let own = lightness(x);
        let light = mix(own, rank(vec3<f32>(own)).x, sure.x);
        out = x * light / max(own, 1e-4);
        // As strong as this lightness has room for.
        let high = max(out.r, max(out.g, out.b));
        out = light + (out - light) * min(1.0, (1.0 - light) / max(high - light, 1e-4));
    } else {
        out = mix(x, rank(x), sure);
    }
    return covering(from_screen(mix(v, out + v - x, param.amount)), c.a);
}
