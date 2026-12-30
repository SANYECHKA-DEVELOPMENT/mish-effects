// SPDX-License-Identifier: GPL-3.0-only
// A pixel is part of the subject and the rest of the screen, mixed as light. How much of the
// screen there is follows from how much its colour stands out, compared with the screen alone;
// that much of its light is taken away. For hair, glass and smoke the light of the subject is
// what remains, and not a pixel of green with a smaller alpha.
//
// A colour with less of the screen's channel than of another one hides some of the screen: half
// red and half green looks like olive, and a cloth may be olive. So along the edges the pixels
// further inside say what the colour of the subject is.

// The part of the screen in this light, from the colour alone.
fn screen_part(light: vec3<f32>, screen: vec3<f32>) -> f32 {
    let k = strongest(screen);
    let most = excess(strongest_first(screen, k), param.protect);
    // A grey screen stands out nowhere.
    if (most <= 1e-5) {
        return 0.0;
    }
    return clamp(excess(strongest_first(light, k), param.protect) / most, 0.0, 1.0);
}

fn without_screen(light: vec3<f32>, screen: vec3<f32>, part: f32, a: f32) -> vec4<f32> {
    let all = 1.0 - clamp(part * param.gain, 0.0, 1.0);
    let wide = max(param.clip_white - param.clip_black, 1e-3);
    let alpha = clamp((all - param.clip_black) / wide, 0.0, 1.0);
    // The edge may still be worked on, and is shown after that.
    if (param.view == 1u && fx.numbers.w == 0.0) {
        return covering(from_screen(vec3<f32>(alpha)), a);
    }
    if (alpha <= 0.0) {
        return finished(vec4<f32>(0.0));
    }
    // The light of the subject over the part that it has of the pixel. Where next to nothing is
    // left of it, that would be mostly noise.
    let own = max(light - screen * part, vec3<f32>(0.0));
    return covering(from_light(own / max(1.0 - part, 1.0 / 64.0)), a * alpha);
}

// Each pixel for itself.
@fragment
fn fs_screen_key(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let c = at0(place(pos));
    if (c.a <= 0.0) {
        return finished(c);
    }
    let light = to_light(straight(c));
    let screen = to_light(param.color.rgb);
    return without_screen(light, screen, screen_part(light, screen), c.a);
}

// The light, and one more than the part of the screen in it: 0 where there is nothing.
@fragment
fn fs_screen_parts(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let c = at0(place(pos));
    if (c.a <= 0.0) {
        return finished(vec4<f32>(0.0));
    }
    let light = to_light(straight(c));
    return finished(vec4<f32>(light, 1.0 + screen_part(light, to_light(param.color.rgb))));
}

// The same for a pixel that is read: -1 where there is nothing.
fn seen(c: vec2<i32>) -> vec4<f32> {
    let v = texel1(c);
    return vec4<f32>(v.rgb, v.a - 1.0);
}

// How many places are looked at from the pixel to each side.
const SIDE: i32 = 4;

// The part of the screen in the pixel `c` if the subject has the colour that is found further
// inside, or 0 if this is no such edge.
fn part_at_edge(c: vec2<i32>, light: vec3<f32>, screen: vec3<f32>) -> f32 {
    let step = max(param.edge, vec2<f32>(2.0)) / f32(SIDE);
    // Most pixels are far from the screen, and eight others say so.
    var near = 0.0;
    for (var y = -1; y <= 1; y = y + 1) {
        for (var x = -1; x <= 1; x = x + 1) {
            let far = vec2<i32>(round(vec2<f32>(f32(x), f32(y)) * step * f32(SIDE)));
            near = max(near, seen(c + far).a);
        }
    }
    if (near < 0.5) {
        return 0.0;
    }
    // Which way the screen lies.
    var way = vec2<f32>(0.0);
    for (var y = -SIDE; y <= SIDE; y = y + 1) {
        for (var x = -SIDE; x <= SIDE; x = x + 1) {
            let to = vec2<f32>(f32(x), f32(y));
            let part = max(seen(c + vec2<i32>(round(to * step))).a, 0.0);
            way = way + to * part * part;
        }
    }
    let far = length(way);
    if (far < 1e-3) {
        return 0.0;
    }
    way = way / far;
    // The colour on the other side, the more the further away from the screen it is.
    var sum = vec4<f32>(0.0);
    for (var y = -SIDE; y <= SIDE; y = y + 1) {
        for (var x = -SIDE; x <= SIDE; x = x + 1) {
            let to = vec2<f32>(f32(x), f32(y));
            let deep = -dot(to, way);
            let v = seen(c + vec2<i32>(round(to * step)));
            if (deep > 0.5 && v.a >= 0.0) {
                let left = (1.0 - v.a) * (1.0 - v.a);
                sum = sum + vec4<f32>(v.rgb, 1.0) * deep * deep * left * left;
            }
        }
    }
    if (sum.a < 1e-3) {
        return 0.0;
    }
    let across = sum.rgb / sum.a - screen;
    let long = max(dot(across, across), 1e-6);
    let own = clamp(dot(light - screen, across) / long, 0.0, 1.0);
    // Only if it is a mixture of these two, and not something else of the subject at its edge.
    let off = length(light - screen - across * own) / sqrt(long);
    return (1.0 - own) * (1.0 - smoothstep(0.08, 0.25, off));
}

@fragment
fn fs_screen_edges(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let c = at0(place(pos));
    if (c.a <= 0.0) {
        return finished(c);
    }
    let light = to_light(straight(c));
    let screen = to_light(param.color.rgb);
    var part = screen_part(light, screen);
    if (part < 1.0) {
        let own = vec2<i32>(floor(place(pos) * fx.inputs[1].xy + fx.inputs[1].zw));
        part = max(part, part_at_edge(own, light, screen));
    }
    return without_screen(light, screen, part, c.a);
}
