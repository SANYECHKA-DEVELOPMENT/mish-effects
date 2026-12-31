// SPDX-License-Identifier: GPL-3.0-only
// Black, white and the middle are found in a table of how often each value is there.

const SIDE: i32 = 96;
const STEPS: i32 = 256;

// Up to where the part `numbers.x` of the picture is, for each channel; counted from white down
// if `numbers.y` is 1. Without a picture it is where it would be in one that has everything.
fn find() -> vec3<f32> {
    var often: array<vec3<f32>, STEPS>;
    var all = 0.0;
    let has_edges = abs(fx.across.x * fx.down.y - fx.across.y * fx.down.x) > 1e-9;
    let down = fx.numbers.y > 0.5;
    for (var i = 0; i < SIDE * SIDE; i = i + 1) {
        let q = (vec2<f32>(f32(i % SIDE), f32(i / SIDE)) + 0.5) / f32(SIDE);
        let c = texel0(under(select(fx.size * q, from_layer(q), has_edges)));
        // An edge says nothing about the colours.
        if (c.a < 0.5) {
            continue;
        }
        let v = clamp(to_screen(straight(c)), vec3<f32>(0.0), vec3<f32>(1.0));
        let k = vec3<i32>(min(select(v, 1.0 - v, down) * f32(STEPS), vec3<f32>(f32(STEPS - 1))));
        often[k.r].r = often[k.r].r + 1.0;
        often[k.g].g = often[k.g].g + 1.0;
        often[k.b].b = often[k.b].b + 1.0;
        all = all + 1.0;
    }
    let wanted = fx.numbers.x * all;
    var out = vec3<f32>(fx.numbers.x);
    if (all > 0.0) {
        var sum = vec3<f32>(0.0);
        for (var i = 0; i < STEPS; i = i + 1) {
            let own = often[i];
            let next = sum + own;
            let inside = clamp((wanted - sum) / max(own, vec3<f32>(1.0)), vec3<f32>(0.0), vec3<f32>(1.0));
            // In this step, if not before and not after it.
            let here = select(out, (f32(i) + inside) / f32(STEPS), next > vec3<f32>(wanted));
            out = select(out, here, sum <= vec3<f32>(wanted));
            sum = next;
        }
    }
    return select(out, 1.0 - out, down);
}

// One answer for the whole picture: only the first pixel is worked out.
@fragment
fn fs_find(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    var v = vec3<f32>(0.0);
    if (pos.x < 1.0 && pos.y < 1.0) {
        v = find();
    }
    return finished(vec4<f32>(v, 1.0));
}

@fragment
fn fs_auto(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let c = at0(place(pos));
    if (c.a <= 0.0) {
        return finished(c);
    }
    var black = texel1(vec2<i32>(0)).rgb;
    var white = texel2(vec2<i32>(0)).rgb;
    if (param.way == 1u) {
        black = vec3<f32>(min(black.r, min(black.g, black.b)));
        white = vec3<f32>(max(white.r, max(white.g, white.b)));
    }
    // A picture of one tone has no black and white to be found, and stays.
    let sure = smoothstep(vec3<f32>(0.0), vec3<f32>(0.125), white - black);
    black = black * sure;
    white = mix(vec3<f32>(1.0), white, sure);
    let span = max(white - black, vec3<f32>(1e-3));
    let v = to_screen(straight(c));
    var out = (v - black) / span;
    if (param.way == 2u) {
        let middle = clamp((texel3(vec2<i32>(0)).rgb - black) / span, vec3<f32>(0.02), vec3<f32>(0.98));
        let grey = vec3<f32>(dot(middle, vec3<f32>(1.0 / 3.0)));
        let e = clamp(log2(grey) / log2(middle), vec3<f32>(0.25), vec3<f32>(4.0));
        out = vec3<f32>(power(out, e.r).r, power(out, e.g).g, power(out, e.b).b);
    }
    // What was darker than black stays black, and what is brighter than white is still there.
    out = max(out, min(v, vec3<f32>(0.0)));
    return covering(from_screen(mix(v, out, param.amount)), c.a);
}
