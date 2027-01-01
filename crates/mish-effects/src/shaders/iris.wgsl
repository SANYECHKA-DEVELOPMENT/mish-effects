// SPDX-License-Identifier: GPL-3.0-only
// How far a place is from the middle is counted in sizes of the star: 1 on the edge of one whose
// points are a pixel of the layer away. `numbers.x` is how steep its sides are, `numbers.y` the
// size of the one where nothing is left, `numbers.z` one by the width of its edge, and
// `numbers.w` the way from one point to the next.

@fragment
fn fs_iris(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    if (param.completion >= 1.0) {
        return finished(vec4<f32>(0.0));
    }
    // In pixels of the layer: a star on a stretched one is stretched with it.
    let away = (p - param.center) / max(fx.scale, vec2<f32>(1e-6));
    let far = length(away);
    var turn = 0.0;
    if (far > 1e-6) {
        turn = atan2(away.x, -away.y) - param.angle;
    }
    let sector = fx.numbers.w;
    turn = abs(turn - round(turn / sector) * sector);
    let size = far * (cos(turn) + fx.numbers.x * sin(turn));
    var t = (size - fx.numbers.y) * fx.numbers.z;
    if (param.way == 1u) {
        t = -t;
    }
    t = clamp(t, 0.0, 1.0);
    return finished(at0(p) * (t * t * (3.0 - 2.0 * t)));
}
