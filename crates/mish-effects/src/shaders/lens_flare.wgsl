// SPDX-License-Identifier: GPL-3.0-only

// A round spot of light with a soft edge, 1 in it.
fn spot(d: vec2<f32>, r: f32) -> f32 {
    return clamp((r - length(d)) / max(0.25 * r, 1e-3), 0.0, 1.0);
}

@fragment
fn fs_lens_flare(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let own = at0(p);
    let size = max(param.size, 1e-3);
    let d = from_there(p, param.light);
    let r = length(d) / size;
    // The light itself, and what it leaves around it.
    let near = clamp(1.0 - r, 0.0, 1.0);
    let core = clamp(1.0 - 5.0 * r, 0.0, 1.0);
    var sum = param.color.rgb * (0.7 * near * near * near) + vec3<f32>(1.5 * core * core);
    // A ring, red outside and blue inside.
    let ring = 1.0 - abs(vec3<f32>(r) - vec3<f32>(0.64, 0.62, 0.6)) / 0.05;
    sum = sum + 0.22 * clamp(ring, vec3<f32>(0.0), vec3<f32>(1.0));
    if (param.rays >= 1.0 && r > 1e-4) {
        let turns = turns_of(d) - param.turn / 6.283185307179586;
        var ray = 0.5 + 0.5 * cosine(turns * floor(param.rays));
        ray = ray * ray;
        ray = ray * ray;
        ray = ray * ray;
        ray = ray * ray;
        let left = clamp(1.0 - r / 1.6, 0.0, 1.0);
        sum = sum + param.color.rgb * (0.6 * ray * left * left);
    }
    // The light thrown to and fro between the glasses: on the line through the middle.
    let middle = from_layer(vec2<f32>(0.5));
    let line = from_there(param.light, middle);
    let here = from_there(p, middle);
    let places = array<vec4<f32>, 6>(
        vec4<f32>(0.55, 0.10, 0.9, 0.6),
        vec4<f32>(0.25, 0.05, 0.5, 0.9),
        vec4<f32>(-0.25, 0.14, 0.4, 0.7),
        vec4<f32>(-0.50, 0.08, 0.9, 0.5),
        vec4<f32>(-0.85, 0.24, 0.6, 0.4),
        vec4<f32>(-1.25, 0.16, 0.3, 0.8),
    );
    for (var i = 0; i < 6; i = i + 1) {
        let one = places[i];
        let tint = vec3<f32>(one.z, 0.6, one.w);
        sum = sum + tint * (0.35 * param.ghosts * spot(here - line * one.x, one.y * size));
    }
    let light = clamp(sum * param.brightness * on_it(p), vec3<f32>(0.0), vec3<f32>(65504.0));
    let high = clamp(max(light.r, max(light.g, light.b)), 0.0, 1.0);
    if (param.blend == 2u) {
        return finished(vec4<f32>(light, high));
    }
    let alpha = max(own.a, high);
    if (param.blend == 1u) {
        let a = clamp(own.rgb, vec3<f32>(0.0), vec3<f32>(1.0));
        let b = clamp(light, vec3<f32>(0.0), vec3<f32>(1.0));
        return finished(vec4<f32>(max(own.rgb, a + b - a * b), alpha));
    }
    return finished(vec4<f32>(own.rgb + light, alpha));
}
