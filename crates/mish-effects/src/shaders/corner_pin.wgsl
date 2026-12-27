// SPDX-License-Identifier: GPL-3.0-only

// The way back from four corners as a camera sees them to a square. The rows of a 3x3 matrix
// but for a factor, whose sign says which side of the horizon is in front.
fn source(p: vec2<f32>) -> vec2<f32> {
    // Counted from the first corner, or large places would eat up the digits.
    let b = param.upper_right - param.upper_left;
    let c = param.lower_right - param.upper_left;
    let d = param.lower_left - param.upper_left;
    let away = b - c + d;
    let one = b - c;
    let two = d - c;
    let whole = one.x * two.y - two.x * one.y;
    let nothing = vec2<f32>(-1e6);
    if (abs(whole) < 1e-9) {
        return nothing;
    }
    let g = (away.x * two.y - two.x * away.y) / -whole;
    let h = (one.x * away.y - away.x * one.y) / -whole;
    let u = b * (1.0 + g);
    let v = d * (1.0 + h);
    let sign_ = u.x * v.y - v.x * u.y;
    let q = p - param.upper_left;
    let w = sign_ + (u.y * h - v.y * g) * q.x + (v.x * g - u.x * h) * q.y;
    if (w * sign_ <= 1e-6 * sign_ * sign_) {
        return nothing;
    }
    return from_layer(vec2<f32>(v.y * q.x - v.x * q.y, u.x * q.y - u.y * q.x) / w);
}
