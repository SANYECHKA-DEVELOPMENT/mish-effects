// SPDX-License-Identifier: GPL-3.0-only
// The way back from the shapes in `bend.rs`. The sides of the layer lie at -1 and 1, and `x` runs
// along the bend.

// 1 in the middle, 0 at both ends and beyond.
fn hill(x: f32) -> f32 {
    let c = clamp(x, -1.0, 1.0);
    return 1.0 - c * c;
}

// One wave from end to end.
fn swing(x: f32) -> f32 {
    return sine(0.5 * clamp(x, -1.0, 1.0));
}

// One step from `q` towards the place that goes to `p`, where both sides swell by `k`.
fn nearer(q: vec2<f32>, p: vec2<f32>, k: vec2<f32>) -> vec2<f32> {
    let high = vec2<f32>(hill(q.y), hill(q.x));
    let steep = select(vec2<f32>(0.0), -2.0 * q.yx, abs(q.yx) < vec2<f32>(1.0));
    let off = q * (1.0 + k * high) - p;
    let a = 1.0 + k * high;
    let b = k * q * steep;
    let whole = a.x * a.y - b.x * b.y;
    return q - vec2<f32>(a.y * off.x - b.x * off.y, a.x * off.y - b.y * off.x) / max(whole, 0.1);
}

fn unbent(p: vec2<f32>, half: vec2<f32>) -> vec2<f32> {
    let b = param.bend;
    let x = p.x;
    let y = p.y;
    if (param.kind == 0u) {
        // Counted so that a circle that is nearly a line loses no digits.
        let k = b * 1.5707963267948966 / half.x;
        if (abs(b) < 1e-5) {
            return p;
        }
        let s = sine(b * 0.125);
        let q = vec2<f32>(x * half.x, y * half.y + s * s / k);
        let d = vec2<f32>(k * q.x, 1.0 - k * q.y);
        let along = turns_of(d.yx) * 6.283185307179586 / k;
        return vec2<f32>(along, (2.0 * q.y - k * dot(q, q)) / (1.0 + length(d))) / half;
    }
    if (param.kind == 1u) {
        let s = 0.5 * b * hill(x);
        return vec2<f32>(x, (y - s) / (1.0 + s));
    }
    if (param.kind == 2u) {
        let s = 0.5 * b * hill(x);
        return vec2<f32>(x, (y + s) / (1.0 + s));
    }
    if (param.kind == 3u) {
        return vec2<f32>(x, y + b * hill(x));
    }
    if (param.kind == 4u) {
        return vec2<f32>(x, y / (1.0 + 0.9 * b * hill(x)));
    }
    if (param.kind == 5u) {
        return vec2<f32>(x, y + 0.5 * b * swing(x));
    }
    if (param.kind == 6u) {
        if (abs(y) >= 1.0) {
            return p;
        }
        let c = -0.4 * b * swing(x);
        return vec2<f32>(x, 2.0 * (y - c) / (1.0 + sqrt(max(1.0 - 4.0 * c * (y - c), 0.0))));
    }
    if (param.kind == 7u) {
        return vec2<f32>(x, y / (1.0 - 0.8 * b * swing(x)));
    }
    if (param.kind == 8u) {
        return vec2<f32>(x, y + b * sine(0.25 * clamp(x, -1.0, 1.0)));
    }
    let k = vec2<f32>(select(-0.35, 0.35, param.kind == 9u), 0.35) * b;
    var q = nearer(p, p, k);
    q = nearer(q, p, k);
    q = nearer(q, p, k);
    q = nearer(q, p, k);
    q = nearer(q, p, k);
    // Beside the layer there may be no such place.
    let off = q * (1.0 + k * vec2<f32>(hill(q.y), hill(q.x))) - p;
    if (dot(off, off) > 1e-6) {
        return vec2<f32>(1e4);
    }
    return q;
}

fn source(p: vec2<f32>) -> vec2<f32> {
    let nothing = vec2<f32>(-1e6);
    var q = on_layer(p) * 2.0 - 1.0;
    // One end is nearer and the other farther away.
    let v = 0.6 * param.vertical;
    let h = 0.6 * param.horizontal;
    let below = 1.0 + v * q.y;
    if (below < 1e-3) {
        return nothing;
    }
    q = vec2<f32>(q.x * sqrt(1.0 - v * v), q.y + v) / below;
    let beside = 1.0 + h * q.x;
    if (beside < 1e-3) {
        return nothing;
    }
    q = vec2<f32>(q.x + h, q.y * sqrt(1.0 - h * h)) / beside;
    let half = max(0.5 * vec2<f32>(length(fx.across), length(fx.down)) / max(fx.scale, vec2<f32>(1e-6)), vec2<f32>(1e-3));
    if (param.axis == 1u) {
        q = unbent(q.yx, half.yx).yx;
    } else {
        q = unbent(q, half);
    }
    return from_layer(0.5 * q + 0.5);
}
