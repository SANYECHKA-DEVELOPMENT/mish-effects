// SPDX-License-Identifier: GPL-3.0-only

// What a colour says, from 0 to 1, by the place in `SAYS`. Half of it moves nothing, and so does
// a place where the map has nothing.
fn said(c: vec4<f32>, kind: u32) -> f32 {
    if (kind == 8u) {
        return 0.5;
    }
    if (kind == 3u) {
        return clamp(c.a, 0.0, 1.0);
    }
    let v = clamp(to_screen(straight(c)), vec3<f32>(0.0), vec3<f32>(1.0));
    let high = max(v.r, max(v.g, v.b));
    let low = min(v.r, min(v.g, v.b));
    let span = high - low;
    var out = 0.0;
    switch (kind) {
        case 0u: { out = v.r; }
        case 1u: { out = v.g; }
        case 2u: { out = v.b; }
        case 4u: { out = dot(v, vec3<f32>(0.2126, 0.7152, 0.0722)); }
        case 5u: { out = (high + low) * 0.5; }
        case 6u: { out = select(0.0, span / max(1.0 - abs(high + low - 1.0), 1e-6), span > 1e-6); }
        default: {
            if (span > 1e-6) {
                if (high == v.r) {
                    out = fract((v.g - v.b) / span / 6.0 + 1.0);
                } else if (high == v.g) {
                    out = ((v.b - v.r) / span + 2.0) / 6.0;
                } else {
                    out = ((v.r - v.g) / span + 4.0) / 6.0;
                }
            }
        }
    }
    return mix(0.5, clamp(out, 0.0, 1.0), clamp(c.a, 0.0, 1.0));
}

fn moved(p: vec2<f32>, c: vec4<f32>) -> vec2<f32> {
    let by = vec2<f32>(said(c, param.horizontal_by), said(c, param.vertical_by)) * 2.0 - 1.0;
    return p - by * vec2<f32>(param.horizontal.x, param.vertical.y);
}

fn seen(q: vec2<f32>) -> vec4<f32> {
    if (param.wrap == 1u) {
        return tiled(on_layer(q));
    }
    return at0(q);
}

// The layer as its own map. Beside it the edge goes on.
fn itself(p: vec2<f32>) -> vec4<f32> {
    let half = 0.5 / max(vec2<f32>(length(fx.across), length(fx.down)), vec2<f32>(1.0));
    return at0(from_layer(clamp(on_layer(p), half, 1.0 - half)));
}

// By the layer itself.
@fragment
fn fs_displace(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let a = p + vec2<f32>(0.5, 0.0);
    let b = p - vec2<f32>(0.5, 0.0);
    let c = p + vec2<f32>(0.0, 0.5);
    let d = p - vec2<f32>(0.0, 0.5);
    let right = moved(a, itself(a)) - moved(b, itself(b));
    let below = moved(c, itself(c)) - moved(d, itself(d));
    let wide = vec2<f32>(length(right), length(below));
    let n = places(wide, 3.0);
    var sum = vec4<f32>(0.0);
    for (var y = 0; y < n.y; y = y + 1) {
        for (var x = 0; x < n.x; x = x + 1) {
            // Every place asks the map for itself, or an edge in it would leave a line of what
            // lies between the two sides.
            let at = p + one_of(x, y, n, wide);
            sum = sum + seen(moved(at, itself(at)));
        }
    }
    return finished(sum / f32(n.x * n.y));
}

// By another one.
@fragment
fn fs_displace_by(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let a = p + vec2<f32>(0.5, 0.0);
    let b = p - vec2<f32>(0.5, 0.0);
    let c = p + vec2<f32>(0.0, 0.5);
    let d = p - vec2<f32>(0.0, 0.5);
    let right = moved(a, map1(a)) - moved(b, map1(b));
    let below = moved(c, map1(c)) - moved(d, map1(d));
    let wide = vec2<f32>(length(right), length(below));
    let n = places(wide, 3.0);
    var sum = vec4<f32>(0.0);
    for (var y = 0; y < n.y; y = y + 1) {
        for (var x = 0; x < n.x; x = x + 1) {
            // Every place asks the map for itself, or an edge in it would leave a line of what
            // lies between the two sides.
            let at = p + one_of(x, y, n, wide);
            sum = sum + seen(moved(at, map1(at)));
        }
    }
    return finished(sum / f32(n.x * n.y));
}
