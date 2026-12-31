// SPDX-License-Identifier: GPL-3.0-only

@fragment
fn fs_timecode(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    // In pixels of the layer along its own sides, however it is turned in the picture.
    let one = pixel();
    let sides = vec2<f32>(length(fx.across), length(fx.down));
    let d = (on_layer(p) - on_layer(param.position)) * sides * one;
    let inside = min(d - fx.numbers.xy, fx.numbers.zw - d) / one + 0.5;
    let behind = clamp(inside.x, 0.0, 1.0) * clamp(inside.y, 0.0, 1.0) * param.box;
    let letters = clamp(at1(p).x, 0.0, 1.0);
    // The letters over the box.
    let part = letters + behind * (1.0 - letters);
    let color = param.color.rgb * letters + param.box_color.rgb * behind * (1.0 - letters);
    return drawn(p, color / max(part, 1e-6), part);
}
