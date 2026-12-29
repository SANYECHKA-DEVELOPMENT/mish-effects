// SPDX-License-Identifier: GPL-3.0-only
// After `flow.wgsl`, whose ways say where everything goes until the next frame and came from since
// the last one.

// Where the search for the ways to the last frame begins: it came as it goes on. Across a cut
// nothing is known.
@fragment
fn fs_flow_back(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let f = at0(place(pos));
    let known = select(1.0, 0.0, texel1(vec2<i32>(0)).x > 0.5);
    return finished(vec4<f32>(-f.xy / max(f.w, 1e-3) * known, 0.0, 1.0));
}

// The way of the camera at this place, to the next frame and to the last one: that of a picture
// which is moved, turned, scaled and skewed as a whole, and fits best to 36 ways all over it. Those
// that do not go along are something that moves by itself. `numbers.y` counts how often it was
// asked, `numbers.z` is how far off is far.
@fragment
fn fs_camera(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    // For both: how much was counted, the middle of the places, and how they spread.
    var n = vec2<f32>(0.0);
    var x = vec2<f32>(0.0);
    var y = vec2<f32>(0.0);
    var xx = vec2<f32>(0.0);
    var xy = vec2<f32>(0.0);
    var yy = vec2<f32>(0.0);
    var v0 = vec4<f32>(0.0);
    var vx = vec4<f32>(0.0);
    var vy = vec4<f32>(0.0);
    for (var i = 0; i < 36; i = i + 1) {
        let q = (vec2<f32>(f32(i % 6), f32(i / 6)) + 0.5) / 6.0 * fx.size;
        let a = texel0(vec2<i32>(floor(q * fx.inputs[0].xy)));
        let b = texel1(vec2<i32>(floor(q * fx.inputs[1].xy)));
        let v = vec4<f32>(a.xy / max(a.w, 1e-3), b.xy / max(b.w, 1e-3));
        // What went over the edge was not seen, but has the way of what is beside it.
        var w = vec2<f32>(
            select(0.05, 1.0, is_inside(q + v.xy)),
            select(0.05, 1.0, is_inside(q + v.zw)),
        );
        if (fx.numbers.y > 0.5) {
            let last = vec2<i32>(textureDimensions(input2)) - 1;
            let off = (v - planar(q, fx.shrink, last, texel2(vec2<i32>(0)),
                texel2(vec2<i32>(last.x, 0)), texel2(vec2<i32>(0, last.y)))) / fx.numbers.z;
            let much = 1.0 + vec2<f32>(dot(off.xy, off.xy), dot(off.zw, off.zw));
            w = w / (much * much);
        }
        let d = (q - p) / fx.size;
        n = n + w;
        x = x + w * d.x;
        y = y + w * d.y;
        xx = xx + w * d.x * d.x;
        xy = xy + w * d.x * d.y;
        yy = yy + w * d.y * d.y;
        v0 = v0 + w.xxyy * v;
        vx = vx + w.xxyy * d.x * v;
        vy = vy + w.xxyy * d.y * v;
    }
    // A plane through them, and how high it is here.
    let k = 1.0 / max(n, vec2<f32>(1e-6));
    x = x * k;
    y = y * k;
    xx = xx * k + 1e-5;
    xy = xy * k;
    yy = yy * k + 1e-5;
    let a = xx * yy - xy * xy;
    let b = x * yy - xy * y;
    let c = x * xy - xx * y;
    let whole = max(a - x * b + y * c, vec2<f32>(1e-12));
    let way = (v0 * a.xxyy - vx * b.xxyy + vy * c.xxyy) * (k / whole).xxyy;
    return finished(way);
}

// The plane that the pixels of a small picture lie on, also beyond the middle of the outer ones:
// from its first pixel and those at the ends of the first row and column.
fn planar(p: vec2<f32>, shrink: f32, last: vec2<i32>, a: vec4<f32>, b: vec4<f32>, c: vec4<f32>)
    -> vec4<f32> {
    let t = (p / shrink - 0.5) / max(vec2<f32>(last), vec2<f32>(1.0));
    return a + (b - a) * t.x + (c - a) * t.y;
}

// When a place was taken, in frames from the middle of the picture on.
fn taken(p: vec2<f32>) -> f32 {
    let q = clamp(on_layer(p), vec2<f32>(0.0), vec2<f32>(1.0)) - 0.5;
    var t = q.y;
    if (param.scan == 1u) {
        t = -q.y;
    } else if (param.scan == 2u) {
        t = q.x;
    } else if (param.scan == 3u) {
        t = -q.x;
    }
    return t * param.rate;
}

// How far what is seen at `q` was from there when the middle was taken. It was seen at three times,
// and goes between them as something does that is thrown. `there` says which of the other two count.
fn moved(q: vec2<f32>, there: vec2<f32>) -> vec2<f32> {
    var next = vec2<f32>(0.0);
    var last = vec2<f32>(0.0);
    if (fx.numbers.z > 0.0) {
        let end = vec2<i32>(textureDimensions(input1)) - 1;
        let both = planar(q, fx.numbers.z, end, texel1(vec2<i32>(0)), texel1(vec2<i32>(end.x, 0)),
            texel1(vec2<i32>(0, end.y)));
        next = both.xy;
        last = both.zw;
    } else {
        next = way1(q);
        let f = at3(q);
        last = f.xy / max(f.w, 1e-3);
    }
    let now = taken(q);
    let on = max(1.0 + taken(q + next) - now, 0.25);
    let back = min(-1.0 + taken(q + last) - now, -0.25);
    if (there.x > 0.5 && there.y > 0.5) {
        let to = -now;
        return next * (to * (to - back) / (on * (on - back)))
            + last * (to * (to - on) / (back * (back - on)));
    }
    return -now * (next / on * there.x + last / back * there.y);
}

// A pixel between others, sharper than a straight line through them makes it.
fn sharp(p: vec2<f32>) -> vec4<f32> {
    let c = p * fx.inputs[0].xy + fx.inputs[0].zw - 0.5;
    let f = floor(c);
    let t = c - f;
    let k = vec2<i32>(f);
    let a = t * (-0.5 + t * (1.0 - 0.5 * t));
    let b = 1.0 + t * t * (-2.5 + 1.5 * t);
    let c_ = t * (0.5 + t * (2.0 - 1.5 * t));
    let d_ = t * t * (-0.5 + 0.5 * t);
    var weights = array<f32, 8>(
        a.x, a.y, b.x, b.y, c_.x, c_.y, d_.x, d_.y,
    );
    var sum = vec4<f32>(0.0);
    var least = vec4<f32>(65504.0);
    var most = vec4<f32>(-65504.0);
    for (var i = 0; i < 16; i = i + 1) {
        let d = vec2<i32>(i % 4, i / 4);
        var at = k + d - 1;
        // Nothing of what is beyond the edge comes in if that is filled.
        if (param.fill == 1u) {
            at = clamp(at, vec2<i32>(0), vec2<i32>(textureDimensions(input0)) - 1);
        }
        let v = texel0(at);
        sum = sum + v * weights[d.x * 2] * weights[d.y * 2 + 1];
        if (d.x % 3 != 0 && d.y % 3 != 0) {
            least = min(least, v);
            most = max(most, v);
        }
    }
    return clamp(sum, least, most);
}

@fragment
fn fs_rolling_shutter(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    // Not across a cut.
    let there = fx.numbers.xy
        * step(vec2<f32>(texel2(vec2<i32>(0)).x, texel4(vec2<i32>(0)).x), vec2<f32>(0.5));
    var q = p;
    // Which place comes here is not known, only where each goes: it is looked for.
    for (var i = 0; i < 6; i = i + 1) {
        q = p - moved(q, there);
    }
    if (param.fill == 1u) {
        let half = 0.5 / max(vec2<f32>(length(fx.across), length(fx.down)), vec2<f32>(1.0));
        q = from_layer(clamp(on_layer(q), half, 1.0 - half));
        q = clamp(q, vec2<f32>(0.5), max(fx.size - 0.5, vec2<f32>(0.5)));
    }
    return finished(sharp(q));
}
