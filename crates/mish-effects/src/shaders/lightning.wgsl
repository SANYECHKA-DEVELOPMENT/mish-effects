// SPDX-License-Identifier: GPL-3.0-only

fn chance(k: i32, e: i32, seed: u32) -> f32 {
    return f32(scrambled(vec3<i32>(k, e, 0), seed) >> 8u) / 16777215.0;
}

// How far beside its way a bolt is, in parts of its length, and how steep it is there: in all its
// detail, and without the finer part. Its ends stay.
fn beside(t: f32, seed: u32) -> vec4<f32> {
    let e = floor(param.evolution);
    let between = param.evolution - e;
    let now = between * between * (3.0 - 2.0 * between);
    var all = vec2<f32>(0.0);
    var rough = vec2<f32>(0.0);
    var weight = 0.5;
    var often = 3.0;
    let layers = i32(ceil(param.detail));
    for (var i = 0; i < layers; i = i + 1) {
        let part = weight * min(param.detail - f32(i), 1.0);
        let own = seed + 2u * u32(i);
        let x = t * often + 0.37 * f32(i);
        let k = floor(x);
        let u = x - k;
        let n = i32(k);
        let first = mix(chance(n, i32(e), own), chance(n, i32(e) + 1, own), now);
        let last = mix(chance(n + 1, i32(e), own), chance(n + 1, i32(e) + 1, own), now);
        let high = mix(first, last, u * u * (3.0 - 2.0 * u)) * 2.0 - 1.0;
        let steep = (last - first) * 12.0 * u * (1.0 - u) * often;
        all = all + part * vec2<f32>(high, steep);
        if (i < 2) {
            rough = all;
        }
        weight = weight * 0.5;
        often = often * 2.0;
    }
    // Held at both ends.
    let x = clamp(min(t, 1.0 - t) / 0.2, 0.0, 1.0);
    let held = x * x * (3.0 - 2.0 * x);
    let more = select(-1.0, 1.0, t < 0.5) * 30.0 * x * (1.0 - x);
    return param.amplitude * vec4<f32>(all.x * held, all.y * held + all.x * more, rough.x * held, rough.y * held + rough.x * more);
}

// How far `d`, counted from its start, is from a bolt along `way`, and from its rougher shape: a
// glow that went by every bend of it would have stripes.
fn away_from(d: vec2<f32>, way: vec2<f32>, seed: u32, reach: f32) -> vec2<f32> {
    let long = max(length(way), 1e-3);
    let ahead = way / long;
    let side = dot(d, vec2<f32>(-ahead.y, ahead.x));
    let along = dot(d, ahead);
    let t = clamp(along / long, 0.0, 1.0);
    let beyond = along - t * long;
    var far = vec2<f32>(1e6);
    // Or it is too far for any of it to be seen.
    if (abs(side) <= param.amplitude * long + reach && abs(beyond) <= reach) {
        let b = beside(t, seed);
        let off = (vec2<f32>(side) - b.xz * long) / sqrt(1.0 + b.yw * b.yw);
        far = sqrt(off * off + beyond * beyond);
    }
    return far;
}

@fragment
fn fs_lightning(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let way = from_there(param.end, param.start);
    let d = from_there(p, param.start);
    let seed = u32(param.seed) * 256u;
    let one = pixel();
    let fine = max(one.x, one.y);
    let reach = param.glow + 0.5 * param.width + fine;
    let long = max(length(way), 1e-3);
    let ahead = way / long;
    var core = 0.0;
    var glow = 0.0;
    let bolts = i32(param.branches) + 1;
    for (var i = 0; i < bolts; i = i + 1) {
        let own = seed + 16u * u32(i);
        var from_ = vec2<f32>(0.0);
        var to = way;
        var strong = 1.0;
        if (i > 0) {
            // A branch leaves the bolt on its way, to one side, and is weaker.
            let t = 0.1 + 0.7 * chance(1, 77, own);
            let turn = (0.05 + 0.1 * chance(2, 77, own)) * select(-1.0, 1.0, chance(3, 77, own) < 0.5);
            from_ = way * t + vec2<f32>(-ahead.y, ahead.x) * (beside(t, seed).x * long);
            to = rotated(way, turn) * ((1.0 - t) * (0.3 + 0.5 * chance(4, 77, own)));
            strong = 0.6;
        }
        let far = away_from(d - from_, to, own, reach);
        let half = 0.5 * param.width * strong;
        // Thinner than a pixel it is as much weaker.
        let line = clamp(0.5 - (far.x - max(half, 0.5 * fine)) / fine, 0.0, 1.0);
        core = max(core, line * clamp(2.0 * half / fine, 0.0, 1.0));
        let soft = clamp(1.0 - (far.y - half) / max(param.glow, 1e-3), 0.0, 1.0);
        glow = max(glow, soft * soft * soft * strong * 0.8);
    }
    let part = max(core, glow);
    let color = mix(to_screen(param.color.rgb), to_screen(param.core.rgb), core);
    return drawn(p, from_screen(color), part);
}
