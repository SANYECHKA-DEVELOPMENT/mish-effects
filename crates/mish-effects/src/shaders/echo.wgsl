// SPDX-License-Identifier: GPL-3.0-only

// One echo more. `numbers`: how strong it is, and all that is there already together.
@fragment
fn fs_echo(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let a = at0(p);
    let own = at1(p);
    let b = own * fx.numbers.x;
    var out = a + b * (1.0 - clamp(a.a, 0.0, 1.0));
    if (param.mode == 1u) {
        out = b + a * (1.0 - clamp(b.a, 0.0, 1.0));
    } else if (param.mode == 2u) {
        out = vec4<f32>(a.rgb + b.rgb, min(a.a + b.a, 1.0));
    } else if (param.mode == 3u) {
        // What is brighter than white has nothing left to add to.
        out = a + b * (1.0 - clamp(a, vec4<f32>(0.0), vec4<f32>(1.0)));
    } else if (param.mode == 4u) {
        out = max(a, b);
    } else if (param.mode == 5u) {
        out = mix(a, min(a, own), fx.numbers.x);
    } else if (param.mode == 6u) {
        out = mix(a, own, fx.numbers.x / (fx.numbers.x + fx.numbers.y));
    }
    return finished(out);
}
