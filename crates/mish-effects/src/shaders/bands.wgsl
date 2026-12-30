// SPDX-License-Identifier: GPL-3.0-only
// After `grain.wgsl`: how strong the grain of a picture is, by its coarseness and the brightness.
// It is seen where the picture is calm: of 64 places the fifth with the least in them.

fn taken_apart(c: vec4<f32>) -> vec4<f32> {
    let a = clamp(c.a, 0.0, 1.0);
    let own = straight(vec4<f32>(c.rgb, max(a, 1e-6)));
    let v = clamp(to_screen(own), vec3<f32>(-100.0), vec3<f32>(100.0));
    return vec4<f32>(apart(v), a);
}

@fragment
fn fs_apart(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    return finished(taken_apart(at0(place(pos))));
}

// The next coarser picture. `numbers.x`: how far the pixels it looks at are from each other.
@fragment
fn fs_coarser(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let k = under(place(pos));
    let gap = i32(fx.numbers.x);
    let last = vec2<i32>(textureDimensions(input0)) - 1;
    let share = vec3<f32>(0.375, 0.25, 0.0625);
    var sum = vec4<f32>(0.0);
    for (var i = 0; i < 25; i = i + 1) {
        let by = vec2<i32>(i % 5 - 2, i / 5 - 2);
        let c = texel0(clamp(k + by * gap, vec2<i32>(0), last));
        let w = share[abs(by.x)] * share[abs(by.y)] * c.a;
        sum = sum + vec4<f32>(c.rgb * w, w);
    }
    return finished(vec4<f32>(sum.rgb / max(sum.a, 1e-6), sum.a));
}

// How much is in each band of the four pixels under this one: of the brightness if `numbers.x` is
// 0, or of one of the differences.
@fragment
fn fs_energy(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let k = 2 * vec2<i32>(floor(pos.xy));
    let part = i32(fx.numbers.x);
    var sum = vec4<f32>(0.0);
    for (var i = 0; i < 4; i = i + 1) {
        let q = k + vec2<i32>(i & 1, i >> 1u);
        let a = texel0(q)[part];
        let b = texel1(q)[part];
        let c = texel2(q)[part];
        let d = texel3(q)[part];
        let e = texel4(q)[part];
        let v = vec4<f32>(a - b, b - c, c - d, d - e);
        sum = sum + v * v;
    }
    return finished(sum * 0.25 * KEPT);
}

const SIDE: i32 = 8;
const PLACES: i32 = 64;

// One of the places, in pixels of the whole picture: a corner where four tiles meet, so that it
// stands for all four. `tile` is how wide one is.
fn calm_place(i: i32, tile: f32) -> vec2<f32> {
    let n = max(floor(fx.size / tile) - 1.0, vec2<f32>(1.0));
    let q = (vec2<f32>(f32(i % SIDE), f32(i / SIDE)) + 0.5) / f32(SIDE);
    return (floor(q * n) + 1.0) * tile;
}

// What a place counts for: for each of the tones, and for all.
fn counts(c: vec4<f32>, energy: f32) -> vec4<f32> {
    // Not at an edge of the layer, nor where nothing is because the camera saw no more: in what is
    // as dark or as bright as it gets.
    let y = c.x * 0.57735027;
    let seen = energy > 5e-4 || (y > 0.03 && y < 0.97);
    let there = select(0.0, 1.0, c.a > 0.99 && seen);
    // What is halfway to another tone would speak for this one: the calmest is often there.
    return vec4<f32>(clamp(3.0 * tones(y) - 2.0, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0) * there;
}

// What these say is one thing for the whole picture, so only their first pixel is worked out.
fn is_first(pos: vec4<f32>) -> bool {
    return pos.x < 1.0 && pos.y < 1.0;
}

// Up to where a place is calm, for each of the tones and for all: the binary logarithm of its
// energy. Reads the energies and the coarsest picture; `numbers.x` is the width of a tile.
fn calm() -> vec4<f32> {
    var low = vec4<f32>(-12.0);
    var high = vec4<f32>(20.0);
    for (var round = 0; round < 12; round = round + 1) {
        let middle = 0.5 * (low + high);
        var under_it = vec4<f32>(0.0);
        var all = vec4<f32>(0.0);
        for (var i = 0; i < PLACES; i = i + 1) {
            let q = calm_place(i, fx.numbers.x);
            let e = dot(at0(q), vec4<f32>(1.0));
            let w = counts(at1(q), e);
            all = all + w;
            under_it = under_it + w * step(vec4<f32>(log2(max(e, 1e-6))), middle);
        }
        let enough = under_it >= 0.2 * all;
        high = select(high, middle, enough);
        low = select(middle, low, enough);
    }
    return high;
}

@fragment
fn fs_calm(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    var v = vec4<f32>(0.0);
    if (is_first(pos)) {
        v = calm();
    }
    return finished(v);
}

// The deviation in each band where it is calm. Reads the energies that are wanted, those of the
// brightness, the coarsest picture and `fs_calm`. `numbers.y` is the tone. If it is 3 it is for all,
// and in parts of how strong the grain of the brightness is there: a difference is as much weaker in
// the lights as that is.
fn strength() -> vec4<f32> {
    let calm = texel3(vec2<i32>(0));
    let tone = i32(fx.numbers.y);
    var sum = vec4<f32>(0.0);
    var all = 0.0;
    var any_sum = vec4<f32>(0.0);
    var any_all = 0.0;
    var bright = 0.0;
    for (var i = 0; i < PLACES; i = i + 1) {
        let q = calm_place(i, fx.numbers.x);
        let e = dot(at1(q), vec4<f32>(1.0));
        let w = counts(at2(q), e);
        let size = log2(max(e, 1e-6));
        let own = at0(q);
        // A tone that is only where much goes on would have far too much: more than four times as
        // strong as elsewhere is no grain.
        let near = w * step(vec4<f32>(size), min(calm, vec4<f32>(calm.w + 4.0)));
        // For all: the calm places of every tone, for the calmest of them may have lost its grain.
        let mine = select(near[tone], near.x + near.y + near.z, tone == 3);
        sum = sum + own * mine;
        all = all + mine;
        bright = bright + e * mine;
        let whole = w.w * step(size, calm.w);
        any_sum = any_sum + own * whole;
        any_all = any_all + whole;
    }
    // What is hardly there says nothing: then it is as everywhere.
    let known = clamp(all - 0.5, 0.0, 1.0);
    if (tone == 3) {
        return sqrt(min(max(sum, vec4<f32>(0.0)) / max(bright, 1e-3), vec4<f32>(9.0)));
    }
    let mean = mix(any_sum / max(any_all, 1e-3), sum / max(all, 1e-3), known);
    return sqrt(max(mean, vec4<f32>(0.0)) / KEPT);
}

@fragment
fn fs_strength(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    var v = vec4<f32>(0.0);
    if (is_first(pos)) {
        v = strength();
    }
    return finished(v);
}

// The whole deviation in each of the three tones, from those in the bands.
@fragment
fn fs_whole(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let o = vec2<i32>(0);
    return finished(vec4<f32>(length(texel0(o)), length(texel1(o)), length(texel2(o)), 0.0));
}
