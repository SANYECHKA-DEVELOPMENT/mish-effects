// SPDX-License-Identifier: GPL-3.0-only

@fragment
fn fs_beam(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let way = from_there(param.end, param.start);
    let d = from_there(p, param.start);
    let whole = max(dot(way, way), 1e-6);
    // The part of the way that is lit. It comes out of the start and goes into the end.
    let last = param.time * (1.0 + param.length);
    let a = clamp(last - param.length, 0.0, 1.0);
    let b = clamp(last, 0.0, 1.0);
    let t = clamp(dot(d, way) / whole, a, b);
    let far = length(d - way * t);
    let half = 0.5 * mix(param.start_width, param.end_width, t);
    let one = pixel();
    let fine = max(one.x, one.y);
    // Whole up to here, and from here on it goes over to the colour of the edge and to nothing.
    let soft = max(half * param.softness, 0.5 * fine);
    let out = clamp((far - half + soft) / (2.0 * soft), 0.0, 1.0);
    var part = 1.0 - out;
    if (b - a < 1e-5) {
        part = 0.0;
    }
    // Thinner than a pixel it is as much weaker.
    part = part * clamp(2.0 * half / fine, 0.0, 1.0);
    let edge = clamp((far - half * (1.0 - param.softness)) / max(half * param.softness, 1e-3), 0.0, 1.0);
    let color = mix(to_screen(param.inside.rgb), to_screen(param.outside.rgb), edge * step(1e-3, param.softness));
    return drawn(p, from_screen(color), part);
}
