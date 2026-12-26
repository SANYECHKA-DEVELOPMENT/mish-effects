// SPDX-License-Identifier: GPL-3.0-only
// Angles in whole turns, clockwise, since y goes down. Graphics cards work out sines and the
// like each in their own way, and some are off in the fourth digit: at the edge of a layer that
// is seen. These are sums and products, which are the same everywhere.

fn sine(turns: f32) -> f32 {
    var t = turns - round(turns);
    if (abs(t) > 0.25) {
        t = select(-0.5, 0.5, t > 0.0) - t;
    }
    let x = t * 6.283185307179586;
    let q = x * x;
    return x * (1.0 + q * (-0.16666666666666666 + q * (0.008333333333333333
        + q * (-0.0001984126984126984 + q * (0.0000027557319223985893
        - q * 0.000000025052108385441720)))));
}

fn cosine(turns: f32) -> f32 {
    return sine(turns + 0.25);
}

// Where `d` points, from -0.5 to 0.5: 0 is to the right, a quarter down.
fn turns_of(d: vec2<f32>) -> f32 {
    let a = abs(d);
    let high = max(a.x, a.y);
    if (high <= 0.0) {
        return 0.0;
    }
    var r = min(a.x, a.y) / high;
    var t = 0.0;
    if (r > 0.41421356) {
        r = (r - 1.0) / (r + 1.0);
        t = 0.125;
    }
    let q = r * r;
    t = t + r * (1.0 - q * (0.3333333333333333 - q * (0.2 - q * (0.14285714285714285
        - q * (0.1111111111111111 - q * 0.09090909090909091))))) / 6.283185307179586;
    if (a.y > a.x) {
        t = 0.25 - t;
    }
    if (d.x < 0.0) {
        t = 0.5 - t;
    }
    return select(t, -t, d.y < 0.0);
}

fn rotated(d: vec2<f32>, turns: f32) -> vec2<f32> {
    let s = sine(turns);
    let c = cosine(turns);
    return vec2<f32>(c * d.x - s * d.y, s * d.x + c * d.y);
}
