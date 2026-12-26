// SPDX-License-Identifier: GPL-3.0-only

@fragment
fn fs_ellipse(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let r = max(0.5 * vec2<f32>(param.width, param.height), vec2<f32>(1e-3));
    let d = from_there(p, param.center);
    // How far the edge is: true of a circle, and near the edge of an ellipse.
    let k = length(d / r);
    let steep = max(length(d / (r * r)), 1e-9);
    var far = k * (k - 1.0) / steep;
    if (k < 1e-4) {
        far = -min(r.x, r.y);
    }
    if (param.thickness > 0.0) {
        far = abs(far) - 0.5 * param.thickness;
    }
    let one = pixel();
    let soft = max(param.feather, max(one.x, one.y));
    var part = clamp(0.5 - far / soft, 0.0, 1.0);
    if (param.invert == 1u) {
        part = 1.0 - part;
    }
    return drawn(p, param.color.rgb, part);
}
