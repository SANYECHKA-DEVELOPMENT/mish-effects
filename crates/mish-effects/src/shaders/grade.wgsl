// SPDX-License-Identifier: GPL-3.0-only
// In the order in which light goes through it: what the camera got, what the film makes of it,
// and what is put in front of the lens last.

const MOST: vec3<f32> = vec3<f32>(65504.0);

// A warmer or colder light, and greener or more violet. A grey keeps how bright it is.
fn balanced(v: vec3<f32>) -> vec3<f32> {
    let by = exp2(vec3<f32>(0.6, 0.0, -0.6) * param.temperature + vec3<f32>(0.2, -0.4, 0.2) * param.tint);
    return v * by / lightness(by);
}

// Each step goes up everywhere, and so do all of them together.
fn toned(v: vec3<f32>) -> vec3<f32> {
    var x = clamp(v, vec3<f32>(0.0), vec3<f32>(1.0));
    // What is beyond black and white moves along with them.
    var out = v + param.contrast * (x * x * (3.0 - 2.0 * x) - x);
    x = clamp(out, vec3<f32>(0.0), vec3<f32>(1.0));
    var y = 1.0 - x;
    out = out + 0.7 * param.shadows * x * y * y * y;
    x = clamp(out, vec3<f32>(0.0), vec3<f32>(1.0));
    y = 1.0 - x;
    out = out + 0.7 * param.highlights * y * x * x * x;
    x = clamp(out, vec3<f32>(0.0), vec3<f32>(1.0));
    out = out + 0.2 * param.whites * x * x * x * x;
    y = 1.0 - clamp(out, vec3<f32>(0.0), vec3<f32>(1.0));
    return out + 0.12 * param.blacks * y * y * y * y;
}

fn saturated(v: vec3<f32>) -> vec3<f32> {
    let light = lightness(v);
    let high = max(v.r, max(v.g, v.b));
    let low = min(v.r, min(v.g, v.b));
    let strong = clamp((high - low) / max(high, 1e-4), 0.0, 1.0);
    let by = (1.0 + param.saturation) * (1.0 + param.vibrance * (1.0 - strong));
    return light + (v - light) * by;
}

fn curved(v: vec3<f32>) -> vec3<f32> {
    let own = vec3<f32>(along_curve_red(v.r), along_curve_green(v.g), along_curve_blue(v.b));
    return vec3<f32>(along_curve(own.r), along_curve(own.g), along_curve(own.b));
}

// The colour at a place of a wheel, without any light of its own: red on the right, green and
// blue a third of the way round from it.
fn on_wheel(at: vec2<f32>, level: f32) -> vec3<f32> {
    let c = vec3<f32>(at.x, dot(at, vec2<f32>(-0.5, 0.8660254)), dot(at, vec2<f32>(-0.5, -0.8660254)));
    return 0.3 * (c - lightness(c) + level);
}

fn turned_by_wheels(v: vec3<f32>) -> vec3<f32> {
    let l = clamp(lightness(v), 0.0, 1.0);
    return v
        + on_wheel(param.shadow_wheel, param.shadow_level) * (1.0 - l) * (1.0 - l)
        + on_wheel(param.middle_wheel, param.middle_level) * 2.0 * l * (1.0 - l)
        + on_wheel(param.light_wheel, param.light_level) * l * l;
}

// Hue in sixths of a turn, how strong and how light, and how far apart the channels are.
fn taken_apart(v: vec3<f32>) -> vec4<f32> {
    let high = max(v.r, max(v.g, v.b));
    let low = min(v.r, min(v.g, v.b));
    let span = high - low;
    return vec4<f32>(hue_of(v, high, span), clamp(span / max(high, 1e-4), 0.0, 1.0), (high + low) / 2.0, span);
}

fn within(far: f32, wide: f32) -> f32 {
    return clamp(1.0 - (far - wide) / max(param.second_softness, 1e-3), 0.0, 1.0);
}

// How much of the second colour is in one, from 0 to 1.
fn of_second(v: vec4<f32>) -> f32 {
    let own = taken_apart(clamp(to_screen(param.second_color.rgb), vec3<f32>(0.0), vec3<f32>(1.0)));
    let turn = fract((v.x - own.x) / 6.0 + 1.0);
    var part = min(within(abs(v.y - own.y), param.second_strength), within(abs(v.z - own.z), param.second_light));
    // A grey has no hue.
    if (own.w > 1.0 / 64.0) {
        let far = clamp(1.0 - (min(turn, 1.0 - turn) - param.second_hue) / max(param.second_softness * 0.5, 1e-3), 0.0, 1.0);
        part = min(part, far * clamp(v.w * 64.0, 0.0, 1.0));
    }
    return part;
}

// How far out a place is: 1 in the middle of the edges, on a circle or an ellipse, or on a frame
// with ever sharper corners.
fn outwards(p: vec2<f32>) -> f32 {
    var d = abs(on_layer(p) * 2.0 - 1.0);
    let sides = max(vec2<f32>(length(fx.across / fx.scale), length(fx.down / fx.scale)), vec2<f32>(1e-3));
    let circle = sides / max(sides.x, sides.y);
    d = min(d * mix(vec2<f32>(1.0), circle, max(param.vignette_round, 0.0)), vec2<f32>(100.0));
    let n = 2.0 + 10.0 * max(-param.vignette_round, 0.0);
    let far = max(max(d.x, d.y), 1e-6);
    let near = max(min(d.x, d.y) / far, 1e-6);
    return far * exp2(log2(1.0 + exp2(log2(near) * n)) / n);
}

@fragment
fn fs_grade(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let c = at0(p);
    if (c.a <= 0.0) {
        return finished(c);
    }
    let light = balanced(to_light(straight(c))) * exp2(param.exposure);
    var v = toned(light_to_screen(clamp(light, -MOST, MOST)));
    v = turned_by_wheels(curved(saturated(v)));
    v = clamp(v, -MOST, MOST);
    var part = 0.0;
    if (param.second == 1u) {
        let own = taken_apart(v);
        part = of_second(own);
        if (param.second_show == 1u) {
            return covering(from_screen(vec3<f32>(part)), c.a);
        }
        let hue = own.x + param.second_turn / 1.0471975512 * part;
        let strong = own.w * (1.0 + param.second_saturation * part);
        v = mix(v, own.z + (pure_hue(hue) - 0.5) * strong, step(1e-6, part));
    }
    let edge = 1.5 * param.vignette_size;
    let soft = max(0.75 * param.vignette_softness, 1e-3);
    let out = smoothstep(edge - soft, edge + soft, outwards(p));
    let by = exp2(param.second_exposure * part + 4.0 * param.vignette * out);
    return covering(from_light(clamp(screen_to_light(v) * by, -MOST, MOST)), c.a);
}
