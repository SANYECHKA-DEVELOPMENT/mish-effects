// SPDX-License-Identifier: GPL-3.0-only

fn source(p: vec2<f32>) -> vec2<f32> {
    let scale = max(fx.scale, vec2<f32>(1e-6));
    let d = (p - param.center) / scale;
    let far = length(d);
    let left = clamp(1.0 - far / max(param.radius, 1e-3), 0.0, 1.0);
    if (left <= 0.0 || far <= 1e-6) {
        return p;
    }
    let way = d / far;
    // Not farther than to the middle, or it would fold over there.
    let high = min(param.height, far) * left * left * (3.0 - 2.0 * left);
    let x = far / max(param.width, 1e-3) - param.phase;
    var shift = way * (sine(x) * high);
    if (param.kind == 1u) {
        // Round and round as well, as water does.
        shift = shift + vec2<f32>(-way.y, way.x) * (cosine(x) * high);
    }
    return p + shift * scale;
}
