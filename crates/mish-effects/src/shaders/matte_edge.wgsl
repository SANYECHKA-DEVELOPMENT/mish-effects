// SPDX-License-Identifier: GPL-3.0-only
// The edge of a matte goes in or out by looking for the least or the most opaque place around each
// pixel. A pass gives the matte with the colours that belong to it: where it grows, those of the
// nearest places that are opaque.

// If the picture is taken to go on beside the layer, as seen from `p`, and a side is no farther than
// `reach` pixels away. Text and shapes end before
// the sides of their layer, so nothing goes on there.
fn goes_on(p: vec2<f32>, reach: f32) -> bool {
    let whole = abs(fx.across.x * fx.down.y - fx.across.y * fx.down.x);
    let q = on_layer(p);
    let inside = min(q, 1.0 - q);
    let near = min(inside.x * whole / max(length(fx.down), 1e-6), inside.y * whole / max(length(fx.across), 1e-6));
    return param.sides == 1u && whole > 1e-6 && all(inside >= vec2<f32>(0.0)) && near <= reach + 1.0;
}

// The nearest place on the layer that is a whole pixel.
fn on_it(p: vec2<f32>) -> vec2<f32> {
    let half = 0.5 / max(vec2<f32>(length(fx.across), length(fx.down)), vec2<f32>(1.0));
    return from_layer(clamp(on_layer(p), half, 1.0 - half));
}

fn read(p: vec2<f32>, on: bool) -> vec4<f32> {
    var q = p;
    if (on) {
        q = on_it(p);
    }
    return at0(q);
}

// How much of the picture is cut off along the side of the layer that `p` lies beyond, no farther
// than `reach` pixels from it.
fn cut_near(p: vec2<f32>, reach: vec2<f32>) -> f32 {
    let q = on_layer(p);
    let half = 0.5 / max(vec2<f32>(length(fx.across), length(fx.down)), vec2<f32>(1.0));
    let kept = clamp(q, half, 1.0 - half);
    let upright = q.x < 0.0 || q.x > 1.0;
    let side = select(fx.across, fx.down, upright);
    // One over its length, made exact by a step of Newton.
    let square = max(dot(side, side), 1e-12);
    var over = 1.0 / sqrt(square);
    over = over * (1.5 - 0.5 * square * over * over);
    let long = square * over;
    let way = side * over;
    let start = from_layer(select(vec2<f32>(0.0, kept.y), vec2<f32>(kept.x, 0.0), upright));
    let middle = select(q.x, q.y, upright) * long;
    let end = max(long - 0.5, 0.5);
    let far = dot(way * way, reach);
    var cut = 0.0;
    for (var i = -16; i <= 16; i = i + 1) {
        cut = max(cut, at0(start + way * clamp(middle + far * f32(i) / 16.0, 0.5, end)).a);
    }
    return clamp(cut, 0.0, 1.0);
}

struct Found {
    most: f32,
    least: f32,
    // The colours, the more opaque ones more, and what they weigh.
    sum: vec4<f32>,
};

fn with_one(f: Found, c: vec4<f32>) -> Found {
    let a = clamp(c.a, 0.0, 1.0);
    let a2 = a * a;
    let w = a2 * a2;
    return Found(
        max(f.most, a),
        min(f.least, a),
        f.sum + vec4<f32>(c.rgb * a2 * a, w),
    );
}

fn moved_to(own: vec4<f32>, f: Found) -> vec4<f32> {
    if (fx.numbers.z == 0.0) {
        return finished(own * (f.least / max(own.a, 1e-6)));
    }
    return finished(vec4<f32>(f.sum.rgb / max(f.sum.a, 1e-20) * f.most, f.most));
}

// A disc of up to three pixels.
@fragment
fn fs_disc(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let on = goes_on(p, 3.0);
    let by = max(fx.numbers.xy, vec2<f32>(1e-3));
    let own = at0(p);
    var f = with_one(Found(0.0, 1.0, vec4<f32>(0.0)), own);
    // All pixels in it, and then around its edge, which lies between them.
    for (var i = 0; i < 49; i = i + 1) {
        let d = vec2<f32>(f32(i % 7 - 3), f32(i / 7 - 3));
        let far = d / by;
        if (dot(far, far) <= 1.0) {
            f = with_one(f, read(p + d, on));
        }
    }
    for (var i = 0; i < 16; i = i + 1) {
        let turn = f32(i) * 0.39269908;
        f = with_one(f, read(p + vec2<f32>(cos(turn), sin(turn)) * by, on));
    }
    return moved_to(own, f);
}

// What the pass before found, from its middle and from all around.
@fragment
fn fs_ring(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let on = goes_on(p, max(fx.numbers.x, fx.numbers.y));
    let own = at0(p);
    var f = with_one(Found(0.0, 1.0, vec4<f32>(0.0)), own);
    for (var i = 0; i < 24; i = i + 1) {
        let turn = f32(i) * 0.26179939;
        f = with_one(f, read(p + vec2<f32>(cos(turn), sin(turn)) * fx.numbers.xy, on));
    }
    return moved_to(own, f);
}

// A bell along `numbers.xy` that ends `numbers.z` pixels away.
@fragment
fn fs_softer(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let far = fx.numbers.z;
    let on = goes_on(p, far);
    let gap = max(far / 32.0, min(1.0, far * 0.25));
    let n = i32(ceil(far / gap));
    var sum = vec4<f32>(0.0);
    var all = 0.0;
    for (var i = -n; i <= n; i = i + 1) {
        let x = f32(i) * gap;
        let v = 3.0 * x / far;
        let w = max(exp(-0.5 * v * v) - 0.011109, 0.0);
        sum = sum + read(p + fx.numbers.xy * x, on) * w;
        all = all + w;
    }
    return finished(sum / all);
}

// The matte that was made of the picture, on the picture. `numbers`: how far its edge went at most.
@fragment
fn fs_matte_edge(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let c = at0(p);
    let made = at1(p);
    var a = clamp(made.a, 0.0, 1.0);
    let q = on_layer(p);
    let beside = any(q < vec2<f32>(0.0)) || any(q > vec2<f32>(1.0));
    if (param.sides == 1u && beside) {
        // Nothing comes out where the picture is only cut, there or close by along this side.
        // One pixel for the reading between two, and one for an edge that is half there: a search that
        // ends on such a pixel leaves a speck beyond the side.
        a = a * (1.0 - cut_near(p, fx.numbers.xy + 2.0));
    }
    if (param.view == 1u) {
        return covering(from_screen(vec3<f32>(a)), select(1.0, 0.0, beside));
    }
    if (a <= c.a) {
        return finished(c * (a / max(c.a, 1e-6)));
    }
    // What was hardly there, like a shadow, takes the colour of what now covers it.
    let more = clamp(made.rgb / max(made.a, 1e-6), vec3<f32>(-65504.0), vec3<f32>(65504.0));
    let own = c.rgb + more * (a - c.a);
    return finished(vec4<f32>(mix(more * a, own, smoothstep(0.4, 1.0, c.a / a)), a));
}
