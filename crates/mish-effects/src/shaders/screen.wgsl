// SPDX-License-Identifier: GPL-3.0-only
// The colour of a screen behind somebody: its strongest channel first, the others after it.

fn strongest(v: vec3<f32>) -> u32 {
    if (v.g >= v.r && v.g >= v.b) {
        return 1u;
    }
    return select(0u, 2u, v.b > v.r);
}

fn strongest_first(v: vec3<f32>, k: u32) -> vec3<f32> {
    if (k == 1u) {
        return v.gbr;
    }
    return select(v.rgb, v.brg, k == 2u);
}

fn back_in_order(v: vec3<f32>, k: u32) -> vec3<f32> {
    if (k == 1u) {
        return v.brg;
    }
    return select(v.rgb, v.gbr, k == 2u);
}

// How much stronger the first channel is than the others: than the stronger one of them if
// `protect` is 1, than the weaker one if it is 0.
fn excess(v: vec3<f32>, protect: f32) -> f32 {
    return v.x - mix(min(v.y, v.z), max(v.y, v.z), protect);
}
