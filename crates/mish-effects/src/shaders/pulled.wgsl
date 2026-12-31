// SPDX-License-Identifier: GPL-3.0-only
// After `places.wgsl` and an effect that says with `source(p)` which place of the picture is seen
// at `p`. As `fs_warp`, but `source` takes long: it is worked out once into a picture of its own,
// and what is around it is told by the pixels beside.

// Each number in two parts: a half alone has too few digits for a place in a large picture.
@fragment
fn fs_places(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let there = clamp(source(place(pos)), vec2<f32>(-60000.0), vec2<f32>(60000.0));
    // Whole numbers that a half still has: all to 2048, every fourth to 8192, then every 32nd.
    let far = abs(there);
    let less = select(vec2<f32>(4.0), vec2<f32>(1.0), far < vec2<f32>(2047.0));
    let step_ = select(vec2<f32>(32.0), less, far < vec2<f32>(8190.0));
    let rough = round(there / step_) * step_;
    return finished(vec4<f32>(rough, there - rough));
}

fn place_of(c: vec2<i32>) -> vec2<f32> {
    let two = texel1(c);
    return two.xy + two.zw;
}

// How far apart the places of two neighbours are, both of the same pair.
fn apart(c: vec2<i32>, to: vec2<i32>) -> vec2<f32> {
    let last = vec2<i32>(textureDimensions(input1)) - 1;
    // The last pixel of an odd row has nobody after it.
    let first = max(min(c - (c & to), last - to), vec2<i32>(0)) * to + c * (1 - to);
    return place_of(min(first + to, last)) - place_of(first);
}

// NOTE: not `dpdxFine` of `source`. Mesa's llvmpipe 25.2 gives wrong differences for some pixels
// after its long loop, though the places themselves are right.
@fragment
fn fs_pulled(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let c = vec2<i32>(floor(pos.xy));
    let there = place_of(c);
    let across = apart(c, vec2<i32>(1, 0));
    let down = apart(c, vec2<i32>(0, 1));
    let wide = vec2<f32>(length(across), length(down));
    let n = places(wide, 5.0);
    var sum = vec4<f32>(0.0);
    for (var y = 0; y < n.y; y = y + 1) {
        for (var x = 0; x < n.x; x = x + 1) {
            let at = one_of(x, y, n, wide);
            sum = sum + at0(there + across * at.x + down * at.y);
        }
    }
    return finished(sum / f32(n.x * n.y));
}
