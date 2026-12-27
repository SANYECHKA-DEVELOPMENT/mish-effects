// SPDX-License-Identifier: GPL-3.0-only

// How far a place is moved, and how much more a cell of the noise to the right and below.
struct Shift {
    by: vec2<f32>,
    right: vec2<f32>,
    below: vec2<f32>,
}

// Two of `smooth_noise` at once, each with how steep it is across and down. Without `both` the
// second is nothing.
fn steep_noise(p: vec3<f32>, seed: u32, both: bool) -> array<vec3<f32>, 2> {
    let f = floor(p);
    let t = p - f;
    let k = vec3<i32>(f);
    let u = t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let du = 30.0 * t * t * (t * (t - 2.0) + 1.0);
    var one = vec3<f32>(0.0);
    var two = vec3<f32>(0.0);
    for (var i = 0; i < 8; i = i + 1) {
        let c = vec3<i32>(i & 1, (i >> 1u) & 1, (i >> 2u) & 1);
        let e = vec3<f32>(c);
        let share = mix(1.0 - u, u, e);
        let more = mix(-du, du, e);
        // What a corner adds by its height, and by its slope.
        let all = share.x * share.y * share.z;
        let high = vec3<f32>(all, more.x * share.y * share.z, share.x * more.y * share.z);
        let d = t - e;
        let a = scrambled(k + c, seed);
        one = one + high * slope(a, d) + all * vec3<f32>(0.0, slope(a, vec3<f32>(1.0, 0.0, 0.0)), slope(a, vec3<f32>(0.0, 1.0, 0.0)));
        if (both) {
            let b = scrambled(k + c, seed + 16u);
            two = two + high * slope(b, d) + all * vec3<f32>(0.0, slope(b, vec3<f32>(1.0, 0.0, 0.0)), slope(b, vec3<f32>(0.0, 1.0, 0.0)));
        }
    }
    return array<vec3<f32>, 2>(one, two);
}

// `at` is counted in cells. A twist and a bulge go by how steep the noise is, and say nothing
// about what is beside the place.
fn shift_at(at: vec2<f32>) -> Shift {
    let first = u32(param.seed) * 32u;
    var out = Shift(vec2<f32>(0.0), vec2<f32>(0.0), vec2<f32>(0.0));
    var q = at;
    var all = 0.0;
    var weight = 1.0;
    var fine = 1.0;
    let layers = i32(ceil(param.complexity));
    for (var i = 0; i < layers; i = i + 1) {
        // The last one comes in slowly.
        let part = weight * min(param.complexity - f32(i), 1.0);
        let place = vec3<f32>(q + 0.37 * f32(i), param.evolution);
        let n = steep_noise(place, first + u32(i), param.kind == 0u);
        if (param.kind == 1u) {
            out.by = out.by + part * 0.5 * vec2<f32>(-n[0].z, n[0].y);
        } else if (param.kind == 2u) {
            out.by = out.by + part * 0.5 * n[0].yz;
        } else {
            // Down only, across only, or each by a noise of its own.
            var x = n[0];
            var y = n[1];
            if (param.kind == 4u) {
                x = n[1];
                y = n[0];
            }
            out.by = out.by + part * vec2<f32>(x.x, y.x);
            out.right = out.right + part * fine * vec2<f32>(x.y, y.y);
            out.below = out.below + part * fine * vec2<f32>(x.z, y.z);
        }
        all = all + part;
        weight = weight * 0.5;
        q = q * 2.0;
        fine = fine * 2.0;
    }
    let whole = 1.0 / max(all, 1e-6);
    out.by = clamp(out.by * whole, vec2<f32>(-1.0), vec2<f32>(1.0));
    out.right = out.right * whole;
    out.below = out.below * whole;
    return out;
}

@fragment
fn fs_turbulent(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let cell = max(fx.scale, vec2<f32>(1e-6)) * param.size;
    let here = (p - param.offset) / cell;
    var s = shift_at(here);
    if (param.kind == 1u || param.kind == 2u) {
        s.right = (shift_at(here + vec2<f32>(1.0 / cell.x, 0.0)).by - s.by) * cell.x;
        s.below = (shift_at(here + vec2<f32>(0.0, 1.0 / cell.y)).by - s.by) * cell.y;
    }
    let x = vec2<f32>(1.0, 0.0);
    let reach = 2.0 * abs(param.amount);
    let own = pinned(p, param.pin, reach);
    let q = p + s.by * param.amount * own;
    let to_right = (s.by + s.right / cell.x) * param.amount * pinned(p + x.xy, param.pin, reach);
    let to_below = (s.by + s.below / cell.y) * param.amount * pinned(p + x.yx, param.pin, reach);
    let right = p + x.xy + to_right - q;
    let below = p + x.yx + to_below - q;
    // The places in a pixel lie along what is beside it, for the noise takes long.
    let wide = vec2<f32>(length(right), length(below));
    let n = places(wide, 5.0);
    var sum = vec4<f32>(0.0);
    for (var y = 0; y < n.y; y = y + 1) {
        for (var x = 0; x < n.x; x = x + 1) {
            let at = one_of(x, y, n, wide);
            sum = sum + at0(q + right * at.x + below * at.y);
        }
    }
    return finished(sum / f32(n.x * n.y));
}
