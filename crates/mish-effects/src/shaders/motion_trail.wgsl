
// The longest way in a tile: `numbers.x` pixels of the pass before each way, each `numbers.y` wide.
@fragment
fn fs_trail_most(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let n = i32(fx.numbers.x);
    let k = vec2<i32>(floor(pos.xy)) * n;
    var best = vec2<f32>(0.0);
    for (var i = 0; i < 16; i = i + 1) {
        let d = vec2<i32>(i % 4, i / 4);
        if (d.x < n && d.y < n) {
            best = longer(best, texel0(k + d).xy);
        }
    }
    return finished(vec4<f32>(best, 0.0, 1.0));
}

// The same of the nine tiles around.
@fragment
fn fs_trail_around(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let k = vec2<i32>(floor(pos.xy));
    var best = vec2<f32>(0.0);
    for (var i = 0; i < 9; i = i + 1) {
        best = longer(best, texel0(k + vec2<i32>(i % 3 - 1, i / 3 - 1)).xy);
    }
    return finished(vec4<f32>(best, 0.0, 1.0));
}

// NOTE: only one that is longer by a little counts, or rounding would choose between two that are as
// long, and another graphics card would take the other.
fn longer(a: vec2<f32>, b: vec2<f32>) -> vec2<f32> {
    return select(a, b, dot(b, b) > dot(a, a) * 1.002 + 1e-6);
}

// Half the trail of what has this way, no longer than what is known of the tiles around.
fn trail_of(way: vec2<f32>) -> vec2<f32> {
    let v = way * fx.numbers.x;
    return v * min(1.0, fx.numbers.y / max(length(v), 1e-6));
}

// A pixel of the picture, or one of a smaller one if the places are farther apart.
fn seen(p: vec2<f32>, gap: f32) -> vec4<f32> {
    let q = clamp(p, vec2<f32>(0.5), fx.size - 0.5);
    if (gap <= 1.5) {
        return texel0(vec2<i32>(floor(q * fx.inputs[0].xy + fx.inputs[0].zw)));
    }
    if (gap <= 3.0) {
        return texel4(vec2<i32>(floor(q / 2.0)));
    }
    return texel5(vec2<i32>(floor(q / 4.0)));
}

// What is at this place while the shutter is open, at 32 moments: something faster that comes by,
// or what is around on its own way.
@fragment
fn fs_trail(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let most = trail_of(texel2(vec2<i32>(floor(p / fx.numbers.y))).xy);
    let far = length(most);
    if (far < 0.25 || texel3(vec2<i32>(0)).x > 0.5) {
        return finished(at0(p));
    }
    let own = trail_of(way1(p));
    let gap = far / 16.0;
    let own_gap = length(own) / 16.0;
    var sum = vec4<f32>(0.0);
    for (var i = 0; i < 32; i = i + 1) {
        let t = (f32(i) + 0.5) / 16.0 - 1.0;
        let q = p + most * t;
        let there = trail_of(texel1(vec2<i32>(floor(q * fx.inputs[1].xy))).xy);
        // It is here at that time if it goes the same way and as far.
        let miss = length(there - most) * abs(t);
        let comes = clamp(1.5 - miss, 0.0, 1.0);
        sum = sum + mix(seen(p + own * t, own_gap), seen(q, gap), comes);
    }
    return finished(sum / 32.0);
}
