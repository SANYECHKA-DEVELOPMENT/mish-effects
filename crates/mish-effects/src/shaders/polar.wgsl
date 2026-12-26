// SPDX-License-Identifier: GPL-3.0-only

// Where in the layer, in parts of it, the place is that is seen at `p`.
fn polar(p: vec2<f32>) -> vec2<f32> {
    let scale = max(fx.scale, vec2<f32>(1e-6));
    let size = vec2<f32>(length(fx.across), length(fx.down)) / scale;
    let round_ = max(min(size.x, size.y) * 0.5, 1e-3);
    let q = on_layer(p);
    if (param.kind == 0u) {
        // Once around from above, and the upper edge in the middle.
        let d = (q - 0.5) * size;
        return vec2<f32>(fract(turns_of(vec2<f32>(-d.y, d.x))), length(d) / round_);
    }
    let way = vec2<f32>(sine(q.x), -cosine(q.x));
    return 0.5 + way * (q.y * round_) / max(size, vec2<f32>(1e-3));
}

// Between two places in parts of the layer. Once around, the end is beside the beginning.
fn between(a: vec2<f32>, b: vec2<f32>) -> vec2<f32> {
    let d = a - b;
    return select(d, vec2<f32>(d.x - round(d.x), d.y), param.kind == 0u);
}

fn polar_seen(p: vec2<f32>) -> vec4<f32> {
    let q = polar(p);
    if (param.amount < 1.0 || param.kind == 1u) {
        return at0(from_layer(mix(on_layer(p), q, param.amount)));
    }
    let high = max(length(fx.down), 1.0);
    let half = 0.5 / high;
    let rim = clamp((1.0 - q.y) * high + 0.5, 0.0, 1.0);
    let at = vec2<f32>(q.x, clamp(q.y, half, 1.0 - half));
    // Only where the end meets the beginning are both looked at.
    if (abs(q.x - 0.5) < 0.5 - 1.0 / max(length(fx.across), 2.0)) {
        return at0(from_layer(at)) * rim;
    }
    return tiled(at) * rim;
}

@fragment
fn fs_polar(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let h = vec2<f32>(0.5, 0.0);
    let long = vec2<f32>(length(fx.across), length(fx.down));
    // Beside the layer there is nothing, though the formulas go on.
    let inside = (0.5 - abs(on_layer(p) - 0.5)) * long + 0.5;
    let part = clamp(inside.x, 0.0, 1.0) * clamp(inside.y, 0.0, 1.0);
    if (part <= 0.0) {
        return finished(vec4<f32>(0.0));
    }
    let right = between(polar(p + h.xy), polar(p - h.xy)) * long;
    let below = between(polar(p + h.yx), polar(p - h.yx)) * long;
    let wide = mix(vec2<f32>(1.0), vec2<f32>(length(right), length(below)), param.amount);
    let n = places(wide, 5.0);
    var sum = vec4<f32>(0.0);
    for (var y = 0; y < n.y; y = y + 1) {
        for (var x = 0; x < n.x; x = x + 1) {
            let at = one_of(x, y, n, wide);
            sum = sum + polar_seen(p + at);
        }
    }
    return finished(sum / f32(n.x * n.y) * part);
}
