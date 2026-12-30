// SPDX-License-Identifier: GPL-3.0-only

@fragment
fn fs_sound_wave(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    // The menu begins with the line.
    var style = param.style;
    if (style < 2u) {
        style = 1u - style;
    }
    var part = 0.0;
    if (param.form == 2u) {
        part = clamp(soft1(p).x, 0.0, 1.0);
    } else {
        part = sound_drawn(p, style, 3u).x;
    }
    return drawn(p, param.color.rgb, part);
}
