
// A place of a picture, through a smooth curve over sixteen pixels that does not go beyond the
// four around it.
fn sharp0(p: vec2<f32>) -> vec4<f32> {
    let c = p * fx.inputs[0].xy + fx.inputs[0].zw - 0.5;
    let f = floor(c);
    let t = c - f;
    let k = vec2<i32>(f);
    let last = vec2<i32>(textureDimensions(input0)) - 1;
    let u = curve_of(t);
    var sum = vec4<f32>(0.0);
    var low = vec4<f32>(65504.0);
    var high = vec4<f32>(-65504.0);
    for (var i = 0; i < 16; i = i + 1) {
        let d = vec2<i32>(i % 4, i / 4);
        let v = texel0(clamp(k + d - 1, vec2<i32>(0), last));
        sum = sum + v * (u[d.x].x * u[d.y].y);
        if (all(d >= vec2<i32>(1)) && all(d <= vec2<i32>(2))) {
            low = min(low, v);
            high = max(high, v);
        }
    }
    return clamp(sum, low, high);
}

fn sharp1(p: vec2<f32>) -> vec4<f32> {
    let c = p * fx.inputs[1].xy + fx.inputs[1].zw - 0.5;
    let f = floor(c);
    let t = c - f;
    let k = vec2<i32>(f);
    let last = vec2<i32>(textureDimensions(input1)) - 1;
    let u = curve_of(t);
    var sum = vec4<f32>(0.0);
    var low = vec4<f32>(65504.0);
    var high = vec4<f32>(-65504.0);
    for (var i = 0; i < 16; i = i + 1) {
        let d = vec2<i32>(i % 4, i / 4);
        let v = texel1(clamp(k + d - 1, vec2<i32>(0), last));
        sum = sum + v * (u[d.x].x * u[d.y].y);
        if (all(d >= vec2<i32>(1)) && all(d <= vec2<i32>(2))) {
            low = min(low, v);
            high = max(high, v);
        }
    }
    return clamp(sum, low, high);
}

fn curve_of(t: vec2<f32>) -> array<vec2<f32>, 4> {
    let t2 = t * t;
    let t3 = t2 * t;
    return array<vec2<f32>, 4>(
        -0.5 * t3 + t2 - 0.5 * t,
        1.5 * t3 - 2.5 * t2 + 1.0,
        -1.5 * t3 + 2.0 * t2 + 0.5 * t,
        0.5 * t3 - 0.5 * t2,
    );
}

fn way2(p: vec2<f32>) -> vec2<f32> {
    let f = at2(p);
    return f.xy / max(f.w, 1e-3);
}

fn is_in(p: vec2<f32>) -> bool {
    return all(p >= vec2<f32>(0.0)) && all(p <= fx.size);
}

// How far apart two colours are on a screen.
fn apart(a: vec4<f32>, b: vec4<f32>) -> f32 {
    let d = vec4<f32>(to_screen(a.rgb) - to_screen(b.rgb), a.a - b.a);
    return dot(d, d);
}

// The picture between two moments: each pixel from where it comes from and where it goes to.
@fragment
fn fs_between(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let part = fx.numbers.x;
    // Another scene: there is nothing between the two.
    if (texel3(vec2<i32>(0)).x > 0.5) {
        if (part < 0.5) {
            return finished(at0(p));
        }
        return finished(at1(p));
    }
    let v = way2(p);
    let pa = p - v * part;
    let pb = p + v * (1.0 - part);
    let a = sharp0(pa);
    let b = sharp1(pb);
    // Beyond the edge there is nothing to see.
    if (!is_in(pa) || !is_in(pb)) {
        let wa = select(0.001, 1.0 - part, is_in(pa));
        let wb = select(0.001, part, is_in(pb));
        return finished((a * wa + b * wb) / (wa + wb));
    }
    let own = mix(a, b, part);
    let gap = apart(a, b);
    let unfit = smoothstep(0.0003, 0.002, gap);
    if (unfit == 0.0) {
        return finished(own);
    }
    // Behind the edge of something that moves there is what only one moment shows, and no way fits.
    // One of those around may: what fits better counts for more.
    var all = 1.0 / (gap + 0.001);
    var sum = own * all;
    for (var i = 0; i < 16; i = i + 1) {
        // Eight places near and eight farther away.
        let n = i % 8;
        let k = select(n, n + 1, n >= 4);
        let d = vec2<f32>(f32(k % 3 - 1), f32(k / 3 - 1)) * fx.numbers.y * select(20.0, 8.0, i < 8);
        let w = way2(p + d);
        let qa = p - w * part;
        let qb = p + w * (1.0 - part);
        if (is_in(p + d) && is_in(qa) && is_in(qb)) {
            let ca = at0(qa);
            let cb = at1(qb);
            let much = 1.0 / (apart(ca, cb) + 0.001);
            sum = sum + mix(ca, cb, part) * much;
            all = all + much;
        }
    }
    return finished(mix(own, sum / all, unfit));
}
