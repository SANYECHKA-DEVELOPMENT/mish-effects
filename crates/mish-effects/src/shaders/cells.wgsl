// SPDX-License-Identifier: GPL-3.0-only

// Two numbers from 0 to 1 for a cell.
fn two_of(k: vec2<i32>, seed: u32) -> vec2<f32> {
    let h = scrambled(vec3<i32>(k, 0), seed);
    return vec2<f32>(f32(h >> 16u), f32(h & 0xffffu)) / 65535.0;
}

// Every point goes round in its own cell, and is back after a whole turn.
fn point_of(c: vec2<i32>, seed: u32) -> vec2<f32> {
    let own = two_of(c, seed);
    let round_ = vec2<f32>(sine(param.evolution + own.x), sine(param.evolution + own.y));
    return vec2<f32>(c) + 0.5 + 0.5 * param.disorder * round_;
}

// How far that is, in the way this kind measures: round, by both ways together, or by the longer.
fn far_to(d: vec2<f32>) -> f32 {
    let a = abs(d);
    if (param.kind == 3u) {
        return (a.x + a.y) * (a.x + a.y);
    }
    if (param.kind == 4u) {
        return max(a.x, a.y) * max(a.x, a.y);
    }
    return dot(d, d);
}

@fragment
fn fs_cells(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let at = from_there(p, param.offset) / max(param.size, 1e-3);
    let k = vec2<i32>(floor(at));
    let seed = u32(param.seed);
    // The nearest point, and whose cell this is.
    var near = 1e9;
    var first = vec2<f32>(0.0);
    var cell = k;
    for (var i = 0; i < 25; i = i + 1) {
        let c = k + vec2<i32>(i % 5 - 2, i / 5 - 2);
        let there = point_of(c, seed) - at;
        let far = far_to(there);
        if (far < near) {
            near = far;
            first = there;
            cell = c;
        }
    }
    var v = 0.0;
    if (param.kind == 0u || param.kind == 3u || param.kind == 4u) {
        // Bright in the middle.
        v = 1.0 - sqrt(near);
    } else if (param.kind == 1u) {
        // Dark along the borders: how far the nearest line is that lies half way to another point.
        v = 1.0;
        for (var i = 0; i < 25; i = i + 1) {
            let c = k + vec2<i32>(i % 5 - 2, i / 5 - 2);
            if (any(c != cell)) {
                let there = point_of(c, seed) - at;
                let between = length(there - first);
                v = min(v, (dot(there, there) - near) / max(between, 1e-6));
            }
        }
    } else if (param.kind == 5u) {
        // Each slopes its own way.
        let tilt = two_of(cell, seed + 7919u) - 0.5;
        v = 0.5 + dot(first, tilt) * 1.4;
    } else {
        v = two_of(cell, seed + 7919u).x;
    }
    v = clamp((v - 0.5) * param.contrast + 0.5, 0.0, 1.0);
    if (param.invert == 1u) {
        v = 1.0 - v;
    }
    let color = mix(to_screen(param.dark.rgb), to_screen(param.bright.rgb), v);
    return drawn_in(u32(fx.numbers.x), p, from_screen(color), 1.0);
}
