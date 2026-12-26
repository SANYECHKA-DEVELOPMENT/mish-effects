// SPDX-License-Identifier: GPL-3.0-only

fn source(p: vec2<f32>) -> vec2<f32> {
    let r = max(vec2<f32>(param.horizontal.x, param.vertical.y), vec2<f32>(1e-3));
    let away = p - param.center;
    let d = away / r;
    let left = 1.0 - dot(d, d);
    if (left <= 0.0) {
        return p;
    }
    return p - away * (param.amount * left * left);
}
