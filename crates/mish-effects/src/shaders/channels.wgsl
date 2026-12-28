// SPDX-License-Identifier: GPL-3.0-only

// One channel by its place in `FROM`.
fn channel(own: vec4<f32>, other: vec4<f32>, kind: u32) -> f32 {
    if (kind >= 10u) {
        return select(0.0, 1.0, kind == 10u);
    }
    let v = select(own, other, kind >= 5u);
    let k = kind % 5u;
    if (k == 4u) {
        return lightness(v.rgb);
    }
    return v[k];
}

fn put_together(own: vec4<f32>, other: vec4<f32>) -> vec4<f32> {
    let color = vec3<f32>(
        channel(own, other, param.red),
        channel(own, other, param.green),
        channel(own, other, param.blue),
    );
    return covering(from_screen(color), clamp(channel(own, other, param.alpha), 0.0, 1.0));
}

@fragment
fn fs_channels(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    return put_together(parts(at0(place(pos))), vec4<f32>(0.0));
}

@fragment
fn fs_channels_of(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    return put_together(parts(at0(p)), parts(map1(p) * reached(p)));
}
