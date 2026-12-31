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
    var to = p;
    if (param.kind == 0u) {
        // Counted so that a circle that is nearly a line loses no digits.
        if (abs(b) >= 1e-5) {
            let k = b * 1.5707963267948966 / half.x;
            let s = sine(b * 0.125);
            let q = vec2<f32>(x * half.x, y * half.y + s * s / k);
            let d = vec2<f32>(k * q.x, 1.0 - k * q.y);
            let along = turns_of(d.yx) * 6.283185307179586 / k;
            to = vec2<f32>(along, (2.0 * q.y - k * dot(q, q)) / (1.0 + length(d))) / half;
        }
    } else if (param.kind == 1u) {
        let s = 0.5 * b * hill(x);
        to.y = (y - s) / (1.0 + s);
    } else if (param.kind == 2u) {
        let s = 0.5 * b * hill(x);
        to.y = (y + s) / (1.0 + s);
    } else if (param.kind == 3u) {
        to.y = y + b * hill(x);
    } else if (param.kind == 4u) {
        to.y = y / (1.0 + 0.9 * b * hill(x));
    } else if (param.kind == 5u) {
        to.y = y + 0.5 * b * swing(x);
    } else if (param.kind == 6u) {
        if (abs(y) < 1.0) {
            let c = -0.4 * b * swing(x);
            to.y = 2.0 * (y - c) / (1.0 + sqrt(max(1.0 - 4.0 * c * (y - c), 0.0)));
        }
    } else if (param.kind == 7u) {
        to.y = y / (1.0 - 0.8 * b * swing(x));
    } else if (param.kind == 8u) {
        to.y = y + b * sine(0.25 * clamp(x, -1.0, 1.0));
    } else if (param.kind >= 11u) {
        // One edge stays, the other opens like a fan and goes out in the middle.
        let side = select(-1.0, 1.0, param.kind == 11u);
        let open = 0.5 * (1.0 + clamp(side * y, -1.0, 1.5));
        to.x = x / (1.0 + 0.5 * b * open * open);
        let s = 0.25 * b * hill(to.x);
        to.y = side * (side * y - s) / (1.0 + s);
    } else {
        let k = vec2<f32>(select(-0.35, 0.35, param.kind == 9u), 0.35) * b;
        to = nearer(to, p, k);
        to = nearer(to, p, k);
        to = nearer(to, p, k);
        to = nearer(to, p, k);
        to = nearer(to, p, k);
        // Beside the layer there may be no such place.
        let off = to * (1.0 + k * vec2<f32>(hill(to.y), hill(to.x))) - p;
        if (dot(off, off) > 1e-6) {
            to = vec2<f32>(1e4);
        }
    }
    return to;
}

fn source(p: vec2<f32>) -> vec2<f32> {
    var q = on_layer(p) * 2.0 - 1.0;
    // One end is nearer and the other farther away. Beyond the horizon there is nothing.
    let v = 0.6 * param.vertical;
    let h = 0.6 * param.horizontal;
    let below = 1.0 + v * q.y;
    q = vec2<f32>(q.x * sqrt(1.0 - v * v), q.y + v) / max(below, 1e-3);
    let beside = 1.0 + h * q.x;
    q = vec2<f32>(q.x + h, q.y * sqrt(1.0 - h * h)) / max(beside, 1e-3);
    let half = max(0.5 * vec2<f32>(length(fx.across), length(fx.down)) / max(fx.scale, vec2<f32>(1e-6)), vec2<f32>(1e-3));
    let down = param.axis == 1u;
    let bent = unbent(select(q, q.yx, down), select(half, half.yx, down));
    let to = from_layer(0.5 * select(bent, bent.yx, down) + 0.5);
    return select(to, vec2<f32>(-1e6), min(below, beside) < 1e-3);
}

// As `fs_warp`, but the places in a pixel lie on a curve through its middle and its sides, and the
// shapes are not worked out again for each: with all their branches in the loop, Macs with Intel
// lost every place but one.
@fragment
fn fs_bend(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let h = vec2<f32>(0.5, 0.0);
    let middle = source(p);
    let left = source(p - h.xy);
    let right = source(p + h.xy);
    let above = source(p - h.yx);
    let below = source(p + h.yx);
    var across = right - left;
    var down = below - above;
    var bow = 2.0 * (left + right - 2.0 * middle);
    var sag = 2.0 * (above + below - 2.0 * middle);
    // One of them is nowhere.
    if (length(across) + length(bow) > 1e3) {
        across = vec2<f32>(0.0);
        bow = vec2<f32>(0.0);
    }
    if (length(down) + length(sag) > 1e3) {
        down = vec2<f32>(0.0);
        sag = vec2<f32>(0.0);
    }
    let wide = vec2<f32>(length(across), length(down));
    let n = places(wide, 5.0);
    var sum = vec4<f32>(0.0);
    for (var y = 0; y < n.y; y = y + 1) {
        for (var x = 0; x < n.x; x = x + 1) {
            let at = one_of(x, y, n, wide);
            sum = sum + at0(middle + (across + bow * at.x) * at.x + (down + sag * at.y) * at.y);
        }
    }
    return finished(sum / f32(n.x * n.y));
}
