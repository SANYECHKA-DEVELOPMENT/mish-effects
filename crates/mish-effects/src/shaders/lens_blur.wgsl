// SPDX-License-Identifier: GPL-3.0-only
// Out of focus, a point of light is as large as the opening of the lens and has its shape. It
// is light that is spread, so it is counted as light whatever the project mixes in.

@fragment
fn fs_light(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let c = at0(place(pos));
    if (c.a <= 0.0) {
        return vec4<f32>(0.0);
    }
    let own = straight(c);
    let v = to_screen(own);
    let bright = max(v.r, max(v.g, v.b));
    let t = param.threshold;
    let more = 1.0 + param.highlights * smoothstep(t - 0.1, t, bright);
    return covering(to_light(own) * more, c.a);
}

// How much of the place `at` lies in the opening. `opening` in blurs.rs is the same.
fn opening(r: vec2<f32>, at: vec2<f32>) -> f32 {
    let q = at / r;
    let far = length(q);
    let sides = f32(param.shape) + 2.0;
    var edge = 1.0;
    var slope = 1.0;
    if (sides > 2.5 && far > 0.0) {
        let part = 6.2831853 / sides;
        let angle = atan2(q.x, -q.y) - param.rotation;
        let turn = angle - part * floor(angle / part) - part / 2.0;
        edge = mix(cos(part / 2.0) / cos(turn), 1.0, param.roundness);
        slope = mix(cos(turn), 1.0, param.roundness);
    }
    return clamp((edge - far) * slope * min(r.x, r.y) + 0.5, 0.0, 1.0);
}

// The places from `numbers.x` on, row by row, `numbers.y` to each side of the middle and
// `numbers.z` pixels apart. `numbers.w` makes them one together.
fn gathered(pos: vec4<f32>) -> vec4<f32> {
    let r = max(param.radius / fx.shrink, vec2<f32>(0.01));
    let side = i32(fx.numbers.y);
    let row = 2 * side + 1;
    let first = i32(fx.numbers.x);
    let last = min(first + 96, row * row);
    let own = vec2<i32>(pos.xy);
    var sum = vec4<f32>(0.0);
    for (var i = first; i < last; i = i + 1) {
        let at = vec2<f32>(vec2<i32>(i % row - side, i / row - side)) * fx.numbers.z;
        let w = opening(r, at);
        if (w > 0.0) {
            sum = sum + texel0(own + vec2<i32>(round(at))) * w;
        }
    }
    return sum * fx.numbers.w;
}

@fragment
fn fs_gather(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    return finished(gathered(pos));
}

@fragment
fn fs_gather_more(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    return finished(texel1(vec2<i32>(pos.xy)) + gathered(pos));
}

// The first input at a place, by a curve through its pixels. `soft0` would take the tops off:
// these pixels are smooth already, for each is a mean of many. It goes no farther than the
// four pixels around the place do.
fn through(p: vec2<f32>) -> vec4<f32> {
    if (fx.inputs[0].x >= 1.0) {
        return at0(p);
    }
    let c = p * fx.inputs[0].xy + fx.inputs[0].zw - 0.5;
    let f = floor(c);
    let t = c - f;
    let k = vec2<i32>(f);
    let u = array<vec2<f32>, 4>(
        t * (t * (1.0 - 0.5 * t) - 0.5),
        t * t * (1.5 * t - 2.5) + 1.0,
        t * (t * (2.0 - 1.5 * t) + 0.5),
        t * t * (0.5 * t - 0.5),
    );
    var sum = vec4<f32>(0.0);
    var low = texel0(k);
    var high = low;
    for (var y = 0; y < 4; y = y + 1) {
        for (var x = 0; x < 4; x = x + 1) {
            let v = texel0(k + vec2<i32>(x - 1, y - 1));
            sum = sum + v * (u[x].x * u[y].y);
            if ((x == 1 || x == 2) && (y == 1 || y == 2)) {
                low = min(low, v);
                high = max(high, v);
            }
        }
    }
    return clamp(sum, low, high);
}

// How far out of focus the other layer says a place is, as a part of the radius.
@fragment
fn fs_depth(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let t = abs(brightness(map0(place(pos))) - param.focus);
    return vec4<f32>(t, t, t, 1.0);
}

// The second input at a pixel: that part, or `own` beside the picture.
fn part(k: vec2<i32>, own: f32) -> f32 {
    let c = texel1(k);
    return select(own, c.r / max(c.a, 1e-6), c.a > 0.0);
}

// The places from `numbers.x` on as in `gathered`, for a lens that is up to `numbers.w` of its
// radius wide. A place takes from another one as much as the smaller opening of both reaches: what
// is in focus stays sharp, and leaves no trace in what lies behind it. With the colours, or only
// how much it is of all together.
fn near(pos: vec4<f32>, colours: bool) -> vec4<f32> {
    let full = param.radius / fx.shrink;
    let side = i32(fx.numbers.y);
    let row = 2 * side + 1;
    let first = i32(fx.numbers.x);
    let last = min(first + 96, row * row);
    let k = vec2<i32>(pos.xy);
    let own = min(part(k, 0.0), fx.numbers.w);
    var sum = vec4<f32>(0.0);
    for (var i = first; i < last; i = i + 1) {
        let at = vec2<f32>(vec2<i32>(i % row - side, i / row - side)) * fx.numbers.z;
        let there = k + vec2<i32>(round(at));
        let r = max(full * min(own, part(there, own)), vec2<f32>(0.01));
        let w = opening(r, at) / max(r.x * r.y, 0.3);
        if (w > 0.0) {
            var c = vec4<f32>(1.0);
            if (colours) {
                c = texel0(there);
            }
            sum = sum + c * w;
        }
    }
    return sum;
}

@fragment
fn fs_near(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    return finished(near(pos, true));
}

@fragment
fn fs_near_more(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    return finished(texel2(vec2<i32>(pos.xy)) + near(pos, true));
}

@fragment
fn fs_near_weight(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    return finished(near(pos, false));
}

@fragment
fn fs_near_weight_more(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    return finished(texel2(vec2<i32>(pos.xy)) + near(pos, false));
}

@fragment
fn fs_level(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let k = vec2<i32>(pos.xy);
    return finished(texel0(k) / max(texel1(k).r, 1e-6));
}

// The first input where the place is farther out of focus than `numbers.x` of the radius, the
// third where it is less, and a little of both before that.
@fragment
fn fs_levels(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let k = vec2<i32>(pos.xy);
    let t = smoothstep(0.8 * fx.numbers.x, fx.numbers.x, part(k, 0.0));
    return finished(mix(texel2(k), through(p), t));
}

@fragment
fn fs_shown(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let c = through(place(pos));
    if (c.a <= 0.0) {
        return vec4<f32>(0.0);
    }
    return covering(from_light(straight(c)), clamp(c.a, 0.0, 1.0));
}
