// SPDX-License-Identifier: GPL-3.0-only
// `numbers.xy` is the way the slats go away, `numbers.z` how far along it the first one begins,
// and `numbers.w` how long it is from one to the next.

// How much is left from the beginning of the first slat to here, in slats. The first `gone` of
// each is away.
fn left_until(x: f32, gone: f32) -> f32 {
    let whole = floor(x);
    return whole * (1.0 - gone) + max(x - whole - gone, 0.0);
}

@fragment
fn fs_blinds(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let gone = param.completion;
    if (gone >= 1.0) {
        return finished(vec4<f32>(0.0));
    }
    // The mean over the width of an edge, a pixel at least. Slats that are narrower than that
    // fade evenly.
    let wide = max(length(fx.numbers.xy * param.feather), 1.0) / fx.numbers.w;
    var from_ = (dot(p, fx.numbers.xy) - fx.numbers.z) / fx.numbers.w - 0.5 * wide;
    from_ = from_ - floor(from_);
    let t = (left_until(from_ + wide, gone) - left_until(from_, gone)) / wide;
    return finished(at0(p) * clamp(t, 0.0, 1.0));
}
