// SPDX-License-Identifier: GPL-3.0-only
// The hue in sixths of a turn from red, and 0 for grey.
fn hue_of(v: vec3<f32>, high: f32, span: f32) -> f32 {
    if (span <= 0.0) {
        return 0.0;
    }
    var h: f32;
    if (high == v.r) {
        h = (v.g - v.b) / span;
    } else if (high == v.g) {
        h = (v.b - v.r) / span + 2.0;
    } else {
        h = (v.r - v.g) / span + 4.0;
    }
    return h - 6.0 * floor(h / 6.0);
}
