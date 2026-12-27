// SPDX-License-Identifier: GPL-3.0-only

fn source(p: vec2<f32>) -> vec2<f32> {
    let r = max(param.radius, vec2<f32>(1e-3));
    let d = (p - param.center) / r;
    let far = length(d);
    if (far >= 1.0 || far <= 1e-6) {
        return p;
    }
    // The way over a ball to what is seen above this place, a quarter of a turn at its edge. Of a
    // hollow one, the other way round.
    var over = 4.0 * turns_of(vec2<f32>(sqrt(max(1.0 - far * far, 0.0)), far));
    if (param.amount < 0.0) {
        over = sine(far * 0.25);
    }
    return param.center + d * (mix(far, over, abs(param.amount)) / far) * r;
}
