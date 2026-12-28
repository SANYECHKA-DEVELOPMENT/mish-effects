// SPDX-License-Identifier: GPL-3.0-only
// The passes of `flow.rs`: where everything in the picture goes from one moment to the next.
//
// A place of the picture that is wanted has a way `v`, in pixels of the picture: what is seen
// there was `part * v` behind at the first moment and will be `(1 - part) * v` ahead at the second.
// So the way is known for each pixel that is drawn, and none is left without one.
//
// `numbers.x` is the part, `numbers.y` how many pixels one of this pass stands for.

// How bright both moments are, as a screen shows them, each in front of black, and how much of the
// pixel is inside of the picture.
@fragment
fn fs_flow_look(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let a = at0(p);
    let b = at1(p);
    let inside = clamp(fx.size + 0.5 - p, vec2<f32>(0.0), vec2<f32>(1.0));
    let k = inside.x * inside.y;
    return finished(vec4<f32>(brightness(a) * k, brightness(b) * k, 0.0, k));
}

// Both moments, one place in each. Beyond the edge it is the edge.
fn look0(p: vec2<f32>) -> vec4<f32> {
    let half = 0.5 * fx.shrink;
    let c = at0(clamp(p, vec2<f32>(half), max(fx.size - half, vec2<f32>(half))));
    return c / max(c.w, 1e-3);
}

fn is_inside(p: vec2<f32>) -> bool {
    return all(p >= vec2<f32>(0.0)) && all(p <= fx.size);
}

// The way that the second input has at a place.
fn way1(p: vec2<f32>) -> vec2<f32> {
    let f = at1(p);
    return f.xy / max(f.w, 1e-3);
}

// If the place is in the picture at both moments.
fn is_seen(p: vec2<f32>, v: vec2<f32>) -> bool {
    return is_inside(p - v * fx.numbers.x) && is_inside(p + v * (1.0 - fx.numbers.x));
}

fn texel_place(p: vec2<f32>) -> vec2<i32> {
    return vec2<i32>(floor(p / fx.shrink));
}

// How little the two moments are alike around `p` if everything there goes by `v`.
fn unlike(p: vec2<f32>, v: vec2<f32>) -> f32 {
    let last = vec2<i32>(textureDimensions(input0)) - 1;
    let ka = texel_place(p - v * fx.numbers.x);
    let kb = texel_place(p + v * (1.0 - fx.numbers.x));
    var sum = 0.0;
    for (var i = 0; i < 9; i = i + 1) {
        let d = vec2<i32>(i % 3 - 1, i / 3 - 1);
        let a = texel0(clamp(ka + d, vec2<i32>(0), last));
        let b = texel0(clamp(kb + d, vec2<i32>(0), last));
        sum = sum + abs(a.x / max(a.w, 1e-3) - b.y / max(b.w, 1e-3));
    }
    return sum;
}

// The way from the pass before, which is half as large. At the edge of something that moves it is
// a mixture there: one of the ways around may fit better.
@fragment
fn fs_flow_finer(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let far = 2.0 * fx.shrink;
    let own = way1(p);
    var best = own;
    // Another one has to be better by far, or noise would choose.
    var least = unlike(p, own) * 0.8 - 0.02;
    // What went over the edge can not be compared.
    if (!is_seen(p, own)) {
        least = -1.0;
    }
    for (var i = 0; i < 4; i = i + 1) {
        let d = vec2<f32>(f32(i % 2) * 2.0 - 1.0, f32(i / 2) * 2.0 - 1.0);
        let v = way1(p + d * far);
        let u = unlike(p, v);
        if (u < least && is_seen(p, v)) {
            least = u;
            best = v;
        }
    }
    return finished(vec4<f32>(best, 0.0, 1.0));
}

// How the brightness changes across and down, in pixels of this pass, what the two moments differ
// by if nothing moved, and how bright it is.
@fragment
fn fs_flow_slope(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let v = way1(p);
    let pa = p - v * fx.numbers.x;
    let pb = p + v * (1.0 - fx.numbers.x);
    let a = look0(pa).x;
    let b = look0(pb).y;
    let x = vec2<f32>(fx.shrink, 0.0);
    let y = vec2<f32>(0.0, fx.shrink);
    let right = look0(pa + x).x + look0(pb + x).y;
    let left = look0(pa - x).x + look0(pb - x).y;
    let down = look0(pa + y).x + look0(pb + y).y;
    let up = look0(pa - y).x + look0(pb - y).y;
    var g = vec2<f32>(right - left, down - up) * 0.25;
    var c = b - a - dot(g, v / fx.shrink);
    if (!is_seen(p, v)) {
        g = vec2<f32>(0.0);
        c = 0.0;
    }
    return finished(vec4<f32>(g, c, 0.5 * (a + b)));
}

// The way that fits best to all around, and is like the ways around where nothing says more. What
// has another brightness or does not go along weighs less.
@fragment
fn fs_flow_solve(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let k = vec2<i32>(floor(pos.xy));
    let last = vec2<i32>(textureDimensions(input0)) - 1;
    let v0 = texel1(k).xy / fx.shrink;
    let own = texel0(k);
    var xx = 0.0;
    var xy = 0.0;
    var yy = 0.0;
    var r = vec2<f32>(0.0);
    var mean = vec2<f32>(0.0);
    var all = 0.0;
    for (var i = 0; i < 49; i = i + 1) {
        let d = vec2<i32>(i % 7 - 3, i / 7 - 3);
        let q = clamp(k + d, vec2<i32>(0), last);
        let s = texel0(q);
        let v = texel1(q).xy / fx.shrink;
        let other = (s.w - own.w) * 12.0;
        let off = (dot(s.xy, v0) + s.z) * 20.0;
        let near = exp(-f32(d.x * d.x + d.y * d.y) / 8.0) / (1.0 + other * other);
        let w = near / (1.0 + off * off);
        xx = xx + w * s.x * s.x;
        xy = xy + w * s.x * s.y;
        yy = yy + w * s.y * s.y;
        r = r - w * s.xy * s.z;
        let apart = v - v0;
        let like = near / (1.0 + dot(apart, apart));
        mean = mean + v * like;
        all = all + like;
    }
    mean = mean / max(all, 1e-6);
    // What a slope this small says is noise.
    let hold = all * 0.00002;
    xx = xx + hold;
    yy = yy + hold;
    r = r + mean * hold;
    let whole = max(xx * yy - xy * xy, 1e-20);
    var v = vec2<f32>(yy * r.x - xy * r.y, xx * r.y - xy * r.x) / whole;
    // The slope is right only close by.
    let step = v - v0;
    v = v0 + step * min(1.0, 2.0 / max(length(step), 1e-6));
    return finished(vec4<f32>(v * fx.shrink, 0.0, 1.0));
}

// Which way candidate `i` is, of nine by nine, in pixels of this pass. `numbers.z` is the first of
// the four that a pass has.
fn candidate(i: i32) -> vec2<i32> {
    let n = i32(fx.numbers.z) + i;
    return vec2<i32>(n % 9 - 4, n / 9 - 4);
}

// What the two moments differ by if everything goes by one of four ways.
fn differs(k: vec2<i32>, by: vec2<i32>, last: vec2<i32>) -> f32 {
    let ka = k - vec2<i32>(floor(vec2<f32>(by) * fx.numbers.x + 0.4997));
    let kb = ka + by;
    let a = texel0(clamp(ka, vec2<i32>(0), last));
    let b = texel0(clamp(kb, vec2<i32>(0), last));
    let gap = abs(a.x / max(a.w, 1e-3) - b.y / max(b.w, 1e-3));
    // What went over the edge is not known: it speaks a little against this way.
    let there = all(ka >= vec2<i32>(0)) && all(ka <= last) && all(kb >= vec2<i32>(0))
        && all(kb <= last);
    return select(0.03, min(gap, 0.3), there);
}

@fragment
fn fs_flow_try(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let k = vec2<i32>(floor(pos.xy));
    let last = vec2<i32>(textureDimensions(input0)) - 1;
    return finished(vec4<f32>(
        differs(k, candidate(0), last),
        differs(k, candidate(1), last),
        differs(k, candidate(2), last),
        differs(k, candidate(3), last),
    ));
}

// The best way so far, and how well it fits: that of the passes before or one of these four.
@fragment
fn fs_flow_best(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let k = vec2<i32>(floor(pos.xy));
    let last = vec2<i32>(textureDimensions(input0)) - 1;
    var sum = vec4<f32>(0.0);
    var all = 0.0;
    for (var i = 0; i < 81; i = i + 1) {
        let d = vec2<i32>(i % 9 - 4, i / 9 - 4);
        let w = exp(-f32(d.x * d.x + d.y * d.y) / 8.0);
        sum = sum + w * texel0(clamp(k + d, vec2<i32>(0), last));
        all = all + w;
    }
    sum = sum / all;
    var best = vec3<f32>(0.0, 0.0, 65504.0);
    if (fx.numbers.z > 0.0) {
        best = texel1(k).xyz;
    }
    best = better(best, sum.x, candidate(0));
    best = better(best, sum.y, candidate(1));
    best = better(best, sum.z, candidate(2));
    best = better(best, sum.w, candidate(3));
    return finished(vec4<f32>(best, 1.0));
}

// A long way needs a better reason.
fn better(best: vec3<f32>, differ: f32, by: vec2<i32>) -> vec3<f32> {
    let v = vec2<f32>(by);
    let all = differ + 0.0005 * length(v);
    if (by.y <= 4 && all < best.z) {
        return vec3<f32>(v * fx.shrink, all);
    }
    return best;
}

// If the second moment is another scene: 1 all over the picture. The ways bring the two together
// if anything of the one is in the other. In films with a known movement the places that are looked
// at here are apart by a tenth of what brightness spreads over the picture at most, across a cut by
// a seventh to a half.
@fragment
fn fs_flow_cut(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    var gap = 0.0;
    var sum = vec2<f32>(0.0);
    var squares = vec2<f32>(0.0);
    var all = 0.0;
    for (var i = 0; i < 64; i = i + 1) {
        let p = (vec2<f32>(f32(i % 8), f32(i / 8)) + 0.5) / 8.0 * fx.size;
        let v = way1(p);
        if (is_seen(p, v)) {
            let a = look0(p - v * fx.numbers.x).x;
            let b = look0(p + v * (1.0 - fx.numbers.x)).y;
            gap = gap + abs(a - b);
            sum = sum + vec2<f32>(a, b);
            squares = squares + vec2<f32>(a * a, b * b);
            all = all + 1.0;
        }
    }
    let n = max(all, 1.0);
    let mean = sum / n;
    let spread = sqrt(max(squares / n - mean * mean, vec2<f32>(0.0)));
    let cut = gap / n > 0.16 * max(spread.x, spread.y) + 0.01;
    return finished(vec4<f32>(select(0.0, 1.0, cut), 0.0, 0.0, 1.0));
}
