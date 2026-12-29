// SPDX-License-Identifier: GPL-3.0-only

@fragment
fn fs_sound_spectrum(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    var v = vec2<f32>(0.0);
    if (param.form == 2u) {
        v = clamp(soft1(p).xy, vec2<f32>(0.0), vec2<f32>(1.0));
    } else {
        v = sound_drawn(p, param.style, param.side);
    }
    let color = mix(to_screen(param.color.rgb), to_screen(param.color_end.rgb), v.y);
    return drawn(p, from_screen(color), v.x);
}
