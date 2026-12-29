// SPDX-License-Identifier: GPL-3.0-only

@fragment
fn fs_sound_wave(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    // The menu begins with the line.
    var style = param.style;
    if (style < 2u) {
        style = 1u - style;
    }
    return drawn(p, param.color.rgb, sound_drawn(p, style, 3u).x);
}
