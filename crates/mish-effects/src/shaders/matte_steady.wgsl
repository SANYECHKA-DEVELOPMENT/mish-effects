// SPDX-License-Identifier: GPL-3.0-only
// The middle one of what a pixel has in this frame and in those beside it.

// Of seven numbers from 0 to 1. Fewer are made seven by as many zeros as ones, which moves no
// middle. The last of the eight is no number.
fn middle(a: vec4<f32>, b: vec4<f32>) -> f32 {
    var out = a.x;
    for (var i = 0; i < 7; i = i + 1) {
        let v = select(b[i % 4], a[i % 4], i < 4);
        let one = vec4<f32>(1.0);
        let none = vec4<f32>(0.0);
        let less = dot(select(none, one, a < vec4<f32>(v)), one) + dot(select(none, one, b < vec4<f32>(v)), one);
        let most = dot(select(none, one, a <= vec4<f32>(v)), one) + dot(select(none, one, b <= vec4<f32>(v)), one);
        if (less < 3.5 && most > 3.5) {
            out = v;
        }
    }
    return out;
}

@fragment
fn fs_matte_steady(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let c = at0(p);
    let own = clamp(c.a, 0.0, 1.0);
    var sum = at1(p) + at2(p);
    // The number that is none is larger than all.
    var a = vec4<f32>(own, at1(p).a, at2(p).a, 0.0);
    var b = vec4<f32>(1.0, 0.0, 1.0, 9.0);
    if (fx.numbers.x > 1.5) {
        sum = sum + at3(p) + at4(p);
        a.w = at3(p).a;
        b.x = at4(p).a;
    }
    if (fx.numbers.x > 2.5) {
        sum = sum + at5(p) + at6(p);
        b.y = at5(p).a;
        b.z = at6(p).a;
    }
    a = clamp(a, vec4<f32>(0.0), vec4<f32>(1.0));
    b = vec4<f32>(clamp(b.xyz, vec3<f32>(0.0), vec3<f32>(1.0)), b.w);
    let by = middle(a, b) - own;
    // Whole up to the limit, and nothing from twice as much on.
    let trembles = clamp(2.0 - abs(by) / max(param.limit, 1e-4), 0.0, 1.0);
    let alpha = own + by * trembles * param.amount;
    if (param.view == 1u) {
        return covering(from_screen(vec3<f32>(alpha)), 1.0);
    }
    if (alpha <= own) {
        return finished(c * (alpha / max(own, 1e-6)));
    }
    // What comes back has the colour of the frames that have it.
    let more = clamp(sum.rgb / max(sum.a, 1e-6), vec3<f32>(-65504.0), vec3<f32>(65504.0));
    return finished(vec4<f32>(c.rgb + more * (alpha - own), alpha));
}
