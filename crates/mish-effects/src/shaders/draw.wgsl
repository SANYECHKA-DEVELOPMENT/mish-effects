// SPDX-License-Identifier: GPL-3.0-only
// For effects that draw something. Lengths are pixels of the layer.

// A place counted from another one.
fn from_there(p: vec2<f32>, there: vec2<f32>) -> vec2<f32> {
    return (p - there) / max(fx.scale, vec2<f32>(1e-6));
}

// How large a pixel of the picture is on the layer.
fn pixel() -> vec2<f32> {
    return 1.0 / max(fx.scale, vec2<f32>(1e-6));
}

// How much of a pixel is on the layer: beside it nothing is drawn.
fn on_it(p: vec2<f32>) -> f32 {
    let long = vec2<f32>(length(fx.across), length(fx.down));
    let inside = (0.5 - abs(on_layer(p) - 0.5)) * long + 0.5;
    return clamp(inside.x, 0.0, 1.0) * clamp(inside.y, 0.0, 1.0);
}
