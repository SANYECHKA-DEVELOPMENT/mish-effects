// SPDX-License-Identifier: GPL-3.0-only

fn random_at(k: f32) -> f32 {
    return f32(scrambled(vec3<i32>(i32(k), 0, 0), 7u) >> 8u) / 8388607.5 - 1.0;
}

// How high the wave is, from -1 to 1. `x` counts waves.
fn wave(x: f32) -> f32 {
    let t = fract(x);
    var high = sine(x);
    if (param.kind == 1u) {
        high = 1.0 - 4.0 * abs(fract(x + 0.25) - 0.5);
    }
    if (param.kind == 2u) {
        high = select(-1.0, 1.0, t < 0.5);
    }
    if (param.kind == 3u) {
        high = 2.0 * t - 1.0;
    }
    if (param.kind == 4u) {
        let u = 2.0 * fract(2.0 * t) - 1.0;
        high = select(-1.0, 1.0, t < 0.5) * sqrt(max(1.0 - u * u, 0.0));
    }
    if (param.kind == 5u) {
        let k = floor(x);
        high = mix(random_at(k), random_at(k + 1.0), t * t * (3.0 - 2.0 * t));
    }
    return high;
}

fn source(p: vec2<f32>) -> vec2<f32> {
    let scale = max(fx.scale, vec2<f32>(1e-6));
    let d = (p - from_layer(vec2<f32>(0.5))) / scale;
    let turns = param.direction / 6.283185307179586;
    let side = vec2<f32>(cosine(turns), sine(turns));
    // The way it runs, clockwise from above.
    let way = vec2<f32>(side.y, -side.x);
    let high = param.height * pinned(p, param.pin, 2.0 * abs(param.height) * scale);
    return p + side * (wave(dot(d, way) / max(param.width, 1e-3) - param.phase) * high) * scale;
}
