// SPDX-License-Identifier: GPL-3.0-only
// A thing in a matte is small if no straight line of the size asked for fits into it, whichever of
// eight ways it goes. So a hair stays, however thin it is. What is not small keeps its edge.

const WAYS: i32 = 8;
// Places on a line to each side of its middle.
const SIDE: i32 = 3;

fn way(i: i32) -> vec2<f32> {
    let turn = f32(i) * 0.39269908;
    return vec2<f32>(cos(turn), sin(turn));
}

// The matte between its two ends.
@fragment
fn fs_matte(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let a = at0(place(pos)).a;
    let wide = max(param.clip_white - param.clip_black, 1e-3);
    return finished(vec4<f32>(clamp((a - param.clip_black) / wide, 0.0, 1.0)));
}

// How much there is of what is looked at: of the matte, or of what it leaves out.
fn there(a: f32) -> f32 {
    return select(a, 1.0 - a, fx.numbers.z == 1.0);
}

// From the middle of a line to its end: past the edge of a speck as wide as the line is long.
fn half_line() -> vec2<f32> {
    return 0.5 * fx.numbers.xy + 0.5;
}

// The less of the two places as far from `p` as this, one to each side.
fn both(p: vec2<f32>, to: vec2<f32>) -> f32 {
    return min(there(at0(p + to).a), there(at0(p - to).a));
}

// The least on the line around this pixel, for four of the ways.
@fragment
fn fs_lines(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let first = i32(fx.numbers.w) * 4;
    var least = vec4<f32>(there(at0(p).a));
    for (var i = 1; i <= SIDE; i = i + 1) {
        let far = half_line() * (f32(i) / f32(SIDE));
        let found = vec4<f32>(
            both(p, way(first) * far),
            both(p, way(first + 1) * far),
            both(p, way(first + 2) * far),
            both(p, way(first + 3) * far),
        );
        least = min(least, found);
    }
    return finished(least);
}

// The most of all lines that this pixel lies on.
@fragment
fn fs_long(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let k = vec2<i32>(floor(place(pos) * fx.inputs[0].xy + fx.inputs[0].zw));
    var most = 0.0;
    for (var i = -SIDE; i <= SIDE; i = i + 1) {
        for (var j = 0; j < 4; j = j + 1) {
            // A little more, for half a pixel is rounded up by one graphics card and down by another.
            let by = half_line() * (f32(i) / f32(SIDE)) * 1.001;
            most = max(most, texel0(k + vec2<i32>(round(way(j) * by)))[j]);
            most = max(most, texel1(k + vec2<i32>(round(way(j + 4) * by)))[j]);
        }
    }
    return finished(vec4<f32>(most));
}

// All of what a long line lies in or beside. The rest becomes like what is around it.
@fragment
fn fs_without_small(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let k = vec2<i32>(floor(p * fx.inputs[1].xy + fx.inputs[1].zw));
    let own = there(at0(p).a);
    var most = 0.0;
    for (var i = 0; i < 25; i = i + 1) {
        most = max(most, texel1(k + vec2<i32>(i % 5 - 2, i / 5 - 2)).a);
    }
    let left = mix(min(most, own), own, clamp(3.0 * most / max(own, 1e-4) - 0.5, 0.0, 1.0));
    return finished(vec4<f32>(there(left)));
}

@fragment
fn fs_matte_clean(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let c = at0(p);
    let a = clamp(at1(p).a, 0.0, 1.0);
    if (param.view == 1u) {
        let q = on_layer(p);
        let beside = any(q < vec2<f32>(0.0)) || any(q > vec2<f32>(1.0));
        return covering(from_screen(vec3<f32>(a)), select(1.0, 0.0, beside));
    }
    if (a <= c.a) {
        return finished(c * (a / max(c.a, 1e-6)));
    }
    // What is nearly opaque has its own colour. A hole has none, and gets the one around it.
    let near = soft2(p);
    var more = c.rgb / max(c.a, 1e-6);
    if (near.a > 1e-4) {
        more = mix(near.rgb / near.a, more, smoothstep(0.1, 0.5, c.a));
    }
    more = clamp(more, vec3<f32>(-65504.0), vec3<f32>(65504.0));
    return finished(vec4<f32>(c.rgb + more * (a - c.a), a));
}
