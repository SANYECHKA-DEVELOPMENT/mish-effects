// SPDX-License-Identifier: GPL-3.0-only
// After `smooth_noise.wgsl`. Grain is looked at in what a screen gets, where it is about as strong
// in the dark as in the light, and by its coarseness: `BANDS` pictures, each with what is twice as
// coarse as in the one before. A colour is taken apart into how bright it is and two differences.
// All three are as strong as each other in grain that is different in red, green and blue.

// Energies are kept this many times larger, for halves count badly near nothing.
const KEPT: f32 = 1024.0;

fn apart(v: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(
        (v.r + v.g + v.b) * 0.57735027,
        (v.r - v.b) * 0.70710678,
        (v.r - 2.0 * v.g + v.b) * 0.40824829,
    );
}

fn together(v: vec3<f32>) -> vec3<f32> {
    let a = v.x * 0.57735027;
    let b = v.y * 0.70710678;
    let c = v.z * 0.40824829;
    return vec3<f32>(a + b + c, a - 2.0 * c, a - b + c);
}

// How much a brightness from 0 to 1 belongs to the shadows, the middle and the lights.
fn tones(y: f32) -> vec3<f32> {
    let low = clamp((0.5 - y) / 0.35, 0.0, 1.0);
    let high = clamp((y - 0.5) / 0.35, 0.0, 1.0);
    return vec3<f32>(low, 1.0 - low - high, high);
}

// Three numbers around 0 with a deviation of 1, near ones often and far ones seldom.
fn random3(h: u32) -> vec3<f32> {
    let k = vec3<u32>(h & 1023u, (h >> 10u) & 1023u, (h >> 20u) & 1023u);
    let u = (vec3<f32>(k) + 0.5) / 1024.0;
    return log(u / (1.0 - u)) / 1.8138;
}

// The pixel of the layer that this place is in. The pattern stays with the layer.
fn cell_of(p: vec2<f32>) -> vec2<f32> {
    return clamp((p - fx.origin) / max(fx.scale, vec2<f32>(1e-6)), vec2<f32>(-1e8), vec2<f32>(1e8));
}

// Where a pixel is smaller than those of the layer it shows the mean of many.
fn many_in_one() -> f32 {
    return min(sqrt(fx.scale.x * fx.scale.y), 1.0);
}

// A colour of the layer with this added to it as a screen gets it. What was not beyond black and
// white does not get there.
fn with_grain(own: vec4<f32>, n: vec3<f32>) -> vec4<f32> {
    if (own.a <= 0.0) {
        return finished(own);
    }
    let v = to_screen(straight(own));
    let to = clamp(v + n, min(v, vec3<f32>(0.0)), max(v, vec3<f32>(1.0)));
    return covering(from_screen(to), own.a);
}
