// SPDX-License-Identifier: GPL-3.0-only

fn source(p: vec2<f32>) -> vec2<f32> {
    let r = max(param.radius, vec2<f32>(1e-3));
    let d = (p - param.center) / r;
    let left = 1.0 - length(d);
    if (left <= 0.0) {
        return p;
    }
    return param.center + rotated(d, -param.angle * left * left) * r;
}
