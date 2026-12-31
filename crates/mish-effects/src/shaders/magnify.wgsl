// SPDX-License-Identifier: GPL-3.0-only

@fragment
fn fs_magnify(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let own = at0(p);
    // With a link the glass grows as what is seen in it does.
    let grown = select(1.0, param.magnification, param.link > 0u);
    let r = max(param.size * grown, vec2<f32>(1e-3));
    let d = abs(p - param.center) / r;
    let far = select(length(d), max(d.x, d.y), param.shape == 1u);
    let inside = (1.0 - far) * min(r.x, r.y);
    let soft = param.feather.x * select(1.0, param.magnification, param.link > 1u);
    let part = select(clamp(inside + 0.5, 0.0, 1.0), clamp(inside / max(soft, 1.0), 0.0, 1.0), soft > 1.0);
    if (part <= 0.0) {
        return finished(own);
    }
    let less = 1.0 / max(param.magnification, 1e-3);
    let wide = vec2<f32>(less);
    let n = places(wide, 5.0);
    var sum = vec4<f32>(0.0);
    for (var y = 0; y < n.y; y = y + 1) {
        for (var x = 0; x < n.x; x = x + 1) {
            let at = one_of(x, y, n, wide);
            sum = sum + at0(param.center + (p + at - param.center) * less);
        }
    }
    let seen = sum / f32(n.x * n.y);
    let there = part * param.opacity;
    // `numbers` have the mode, 0 for the glass in place of what is under it.
    let mode = u32(fx.numbers.x);
    if (mode == 0u) {
        return finished(mix(own, seen, there));
    }
    let s = seen * there;
    let made = both(mode, unpremult(own), unpremult(s));
    let rgb = (1.0 - own.a) * s.rgb + (1.0 - s.a) * own.rgb + s.a * own.a * made;
    return finished(vec4<f32>(max(rgb, vec3<f32>(0.0)), s.a + own.a - s.a * own.a));
}
