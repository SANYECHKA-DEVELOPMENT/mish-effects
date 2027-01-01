// SPDX-License-Identifier: GPL-3.0-only
// The pedestal is what black becomes, and the gain makes all of it brighter.
fn lifted(v: vec3<f32>, gamma: vec3<f32>, pedestal: vec3<f32>, gain: vec3<f32>) -> vec3<f32> {
    let bent = vec3<f32>(power(v, 1.0 / gamma.r).r, power(v, 1.0 / gamma.g).g, power(v, 1.0 / gamma.b).b);
    return (pedestal + bent * (1.0 - pedestal)) * gain;
}

@fragment
fn fs_gamma_gain(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let c = at0(place(pos));
    if (c.a <= 0.0) {
        return finished(c);
    }
    let v = to_screen(straight(c));
    let all = lifted(v, vec3<f32>(param.gamma), vec3<f32>(param.pedestal), vec3<f32>(param.gain));
    let out = lifted(
        clamp(all, vec3<f32>(-65504.0), vec3<f32>(65504.0)),
        vec3<f32>(param.red_gamma, param.green_gamma, param.blue_gamma),
        vec3<f32>(param.red_pedestal, param.green_pedestal, param.blue_pedestal),
        vec3<f32>(param.red_gain, param.green_gain, param.blue_gain),
    );
    return covering(from_screen(out), c.a);
}
