// SPDX-License-Identifier: GPL-3.0-only

@fragment
fn fs_noise(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let k = vec2<i32>(floor(cell_of(p) + 1e-3));
    let h = scrambled(vec3<i32>(k, i32(fx.numbers.x)), u32(param.seed));
    var n = random3(h) * 0.57735027;
    if (param.kind == 0u) {
        let v = vec3<u32>(h & 1023u, (h >> 10u) & 1023u, (h >> 20u) & 1023u);
        n = (vec3<f32>(v) + 0.5) / 512.0 - 1.0;
    }
    if (param.color == 0u) {
        n = n.xxx;
    }
    return with_grain(at0(p), n * param.amount * many_in_one());
}
