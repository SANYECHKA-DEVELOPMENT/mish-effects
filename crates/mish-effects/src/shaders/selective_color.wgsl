// SPDX-License-Identifier: GPL-3.0-only
// What a colour lacks of white is its ink: cyan takes red away, magenta green and yellow blue, and
// black all of them.

fn inked(light: vec3<f32>, ink: vec3<f32>, black: f32) -> vec3<f32> {
    let more = (ink + black + ink * black) * select(vec3<f32>(1.0), 1.0 - light, param.way == 0u);
    return clamp(-more, -light, 1.0 - light);
}

@fragment
fn fs_selective_color(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let c = at0(place(pos));
    if (c.a <= 0.0) {
        return finished(c);
    }
    let v = to_screen(straight(c));
    let x = clamp(v, vec3<f32>(0.0), vec3<f32>(1.0));
    let high = max(x.r, max(x.g, x.b));
    let low = min(x.r, min(x.g, x.b));
    let middle = x.r + x.g + x.b - high - low;
    // How much of a colour is one of the three, and how much lies between two.
    let first = high - middle;
    let second = middle - low;
    var out = vec3<f32>(0.0);
    if (high == x.r) {
        out = out + first * inked(x, vec3<f32>(param.reds_cyan, param.reds_magenta, param.reds_yellow), param.reds_black);
    } else if (high == x.g) {
        out = out + first * inked(x, vec3<f32>(param.greens_cyan, param.greens_magenta, param.greens_yellow), param.greens_black);
    } else {
        out = out + first * inked(x, vec3<f32>(param.blues_cyan, param.blues_magenta, param.blues_yellow), param.blues_black);
    }
    if (low == x.b) {
        out = out + second * inked(x, vec3<f32>(param.yellows_cyan, param.yellows_magenta, param.yellows_yellow), param.yellows_black);
    } else if (low == x.r) {
        out = out + second * inked(x, vec3<f32>(param.cyans_cyan, param.cyans_magenta, param.cyans_yellow), param.cyans_black);
    } else {
        out = out + second * inked(x, vec3<f32>(param.magentas_cyan, param.magentas_magenta, param.magentas_yellow), param.magentas_black);
    }
    let white = max(2.0 * low - 1.0, 0.0);
    let black = max(1.0 - 2.0 * high, 0.0);
    let neutral = 1.0 - abs(high - 0.5) - abs(low - 0.5);
    out = out + white * inked(x, vec3<f32>(param.whites_cyan, param.whites_magenta, param.whites_yellow), param.whites_black);
    out = out + neutral * inked(x, vec3<f32>(param.neutrals_cyan, param.neutrals_magenta, param.neutrals_yellow), param.neutrals_black);
    out = out + black * inked(x, vec3<f32>(param.blacks_cyan, param.blacks_magenta, param.blacks_yellow), param.blacks_black);
    return covering(from_screen(v + out), c.a);
}
