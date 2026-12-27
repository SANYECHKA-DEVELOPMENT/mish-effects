// SPDX-License-Identifier: GPL-3.0-only

fn source(p: vec2<f32>) -> vec2<f32> {
    let scale = max(fx.scale, vec2<f32>(1e-6));
    let size = vec2<f32>(length(fx.across), length(fx.down)) / scale;
    var long = size.x;
    if (param.along == 1u) {
        long = size.y;
    }
    if (param.along == 2u) {
        long = length(size);
    }
    // Half of the view, in turns, is as far as the edge that it is measured to.
    let half = param.field_of_view / 12.566370614359172;
    let d = (p - param.center) / scale;
    let far = length(d) / max(long * 0.5, 1e-3);
    if (half < 1e-5 || far <= 1e-6) {
        return p;
    }
    let edge = sine(half) / cosine(half);
    var from_ = 0.0;
    if (param.reverse == 1u) {
        from_ = turns_of(vec2<f32>(1.0, far * edge)) / half;
    } else {
        let t = far * half;
        // Beside the lens and behind it there is nothing.
        if (t > 0.2499) {
            return vec2<f32>(-1e6);
        }
        from_ = sine(t) / cosine(t) / edge;
    }
    return param.center + d * (from_ / far) * scale;
}
