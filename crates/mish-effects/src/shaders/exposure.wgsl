// SPDX-License-Identifier: GPL-3.0-only
// In light: a stop is twice as much of it.

@fragment
fn fs_exposure(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let c = at0(place(pos));
    if (c.a <= 0.0) {
        return finished(c);
    }
    let all = power(to_light(straight(c)) * exp2(param.stops) + param.offset, 1.0 / param.gamma);
    let stops = vec3<f32>(param.red_stops, param.green_stops, param.blue_stops);
    let offset = vec3<f32>(param.red_offset, param.green_offset, param.blue_offset);
    let v = clamp(all, vec3<f32>(-65504.0), vec3<f32>(65504.0)) * exp2(stops) + offset;
    let own = vec3<f32>(
        power(v, 1.0 / param.red_gamma).r,
        power(v, 1.0 / param.green_gamma).g,
        power(v, 1.0 / param.blue_gamma).b,
    );
    return covering(from_light(own), c.a);
}
