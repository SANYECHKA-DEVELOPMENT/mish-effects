// SPDX-License-Identifier: GPL-3.0-only

@fragment
fn fs_magnify(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let own = at0(p);
    let r = max(param.size, vec2<f32>(1e-3));
    let d = abs(p - param.center) / r;
    let far = select(length(d), max(d.x, d.y), param.shape == 1u);
    let inside = (1.0 - far) * min(r.x, r.y);
    let soft = param.feather.x;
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
    return finished(mix(own, sum / f32(n.x * n.y), part * param.opacity));
}
