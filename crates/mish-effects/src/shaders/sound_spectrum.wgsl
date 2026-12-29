// SPDX-License-Identifier: GPL-3.0-only

@fragment
fn fs_sound_spectrum(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let v = sound_drawn(p, param.style, param.side);
    let color = mix(to_screen(param.color.rgb), to_screen(param.color_end.rgb), v.y);
    return drawn(p, from_screen(color), v.x);
}
