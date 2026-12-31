// SPDX-License-Identifier: GPL-3.0-only
// Six by six pixels of the picture around a place say which way a line runs there, and the same
// pixels are put together along it.

// The usual curve through pixels: 1 at one, 0 at all others.
fn sharp(x: f32) -> f32 {
    let a = abs(x);
    if (a >= 2.0) {
        return 0.0;
    }
    if (a >= 1.0) {
        return ((-0.5 * a + 2.5) * a - 4.0) * a + 2.0;
    }
    return (1.5 * a - 2.5) * a * a + 1.0;
}

fn soft(x: f32) -> f32 {
    return exp(-0.5 * x * x);
}

// What a line is seen by: about how bright it is on a screen, and how much of it is there.
fn seen(c: vec4<f32>) -> f32 {
    let light = clamp(dot(c.rgb, vec3<f32>(0.2126, 0.7152, 0.0722)), 0.0, 1.0);
    return select(light, sqrt(light), fx.linear > 0.5) + 0.5 * clamp(c.a, 0.0, 1.0);
}

@fragment
fn fs_enlarge(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = param.center + (place(pos) - param.center) / max(param.scale, 1e-3);
    let c = p * fx.inputs[0].xy + fx.inputs[0].zw - 0.5;
    let first = floor(c);
    let t = c - first;
    let k = vec2<i32>(first);
    var px: array<vec4<f32>, 36>;
    var light: array<f32, 36>;
    for (var i = 0; i < 36; i = i + 1) {
        px[i] = texel0(k + vec2<i32>(i % 6 - 2, i / 6 - 2));
        light[i] = seen(px[i]);
    }
    // How the picture rises around the place, as squares, so that both sides of a line add up.
    var xx = 0.0;
    var xy = 0.0;
    var yy = 0.0;
    for (var y = 1; y < 5; y = y + 1) {
        for (var x = 1; x < 5; x = x + 1) {
            let i = y * 6 + x;
            // Over three rows, so that a slanted line has the same way in all of its pixels.
            let gx = 2.0 * (light[i + 1] - light[i - 1]) + light[i - 5] - light[i - 7] + light[i + 7] - light[i + 5];
            let gy = 2.0 * (light[i + 6] - light[i - 6]) + light[i + 5] - light[i - 7] + light[i + 7] - light[i - 5];
            let d = vec2<f32>(f32(x - 2), f32(y - 2)) - t;
            let w = exp(-0.5 * dot(d, d)) * 0.015625;
            xx = xx + w * gx * gx;
            xy = xy + w * gx * gy;
            yy = yy + w * gy * gy;
        }
    }
    let half = 0.5 * (xx - yy);
    let root = sqrt(half * half + xy * xy);
    let whole = xx + yy;
    // 1 where there is one line and not many ways at once, or none.
    let lined = 2.0 * root / (whole + 1e-4);
    let line = lined * lined;
    // Across the line, half the angle of (half, xy).
    var over = vec2<f32>(root + half, xy);
    if (half < 0.0) {
        over = vec2<f32>(xy, root - half);
    }
    let long = length(over);
    over = select(vec2<f32>(1.0, 0.0), over / max(long, 1e-12), long > 1e-12);
    var made = vec4<f32>(0.0);
    var all = 0.0;
    var smooth_one = vec4<f32>(0.0);
    var some = 0.0;
    var low = vec4<f32>(1e30);
    var high = vec4<f32>(-1e30);
    var lowest = vec4<f32>(1e30);
    var highest = vec4<f32>(-1e30);
    for (var i = 0; i < 36; i = i + 1) {
        let at = vec2<i32>(i % 6 - 2, i / 6 - 2);
        let d = vec2<f32>(at) - t;
        let across = dot(d, over);
        let along = dot(d, vec2<f32>(-over.y, over.x));
        let w = mix(sharp(d.x) * sharp(d.y), sharp(across) * soft(along), line);
        made = made + px[i] * w;
        all = all + w;
        let v = exp(-0.4 * dot(d, d));
        smooth_one = smooth_one + px[i] * v;
        some = some + v;
        if (all2(at, 0, 1)) {
            low = min(low, px[i]);
            high = max(high, px[i]);
        }
        if (all2(at, -1, 2)) {
            lowest = min(lowest, px[i]);
            highest = max(highest, px[i]);
        }
    }
    made = made / max(all, 0.25);
    smooth_one = smooth_one / some;
    // Grain has little to rise by.
    let quiet = param.noise * 0.01 / (param.noise * 0.01 + whole + 1e-9);
    made = mix(made, smooth_one, quiet * step(1e-6, param.noise));
    made = made + (made - smooth_one) * param.detail;
    // No line gets a seam of what is not there.
    let room = 0.5 * param.detail;
    made = clamp(made, mix(low, lowest, room), mix(high, highest, room));
    return finished(vec4<f32>(made.rgb, clamp(made.a, 0.0, 1.0)));
}

fn all2(v: vec2<i32>, a: i32, b: i32) -> bool {
    return v.x >= a && v.y >= a && v.x <= b && v.y <= b;
}
