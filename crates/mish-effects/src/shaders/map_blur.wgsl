// SPDX-License-Identifier: GPL-3.0-only
// The first input is what tells how bright a place is. The second is right up to `numbers.x` of
// the radius, or with `numbers.w` the picture as it is, and a place is blurred by itself up to
// there, with so many pixels to each side at most. The next ones, `numbers.z` of them, are the picture blurred by `numbers.y` of the radius
// and by the root of two times more each time.

const STEP: f32 = 1.41421356;

// The second input blurred by `t` of the radius, which is less than six pixels, with the bell of
// `fs_bell`. One loop over all places, and `numbers.w` says how far it can go: Direct3D's
// compiler wants to write out two loops in each other whose ends it can work out, and gives up.
fn small(p: vec2<f32>, t: f32) -> vec4<f32> {
    let radius = param.radius * t;
    let wide = max(radius / 3.0, vec2<f32>(1e-3));
    let reach = vec2<i32>(clamp(ceil(radius) - 1.0, vec2<f32>(0.0), vec2<f32>(fx.numbers.w)));
    let row = 2 * reach.x + 1;
    let last = row * (2 * reach.y + 1);
    let k = vec2<i32>(floor(p * fx.inputs[1].xy + fx.inputs[1].zw));
    var sum = vec4<f32>(0.0);
    var all = 0.0;
    for (var i = 0; i < last; i = i + 1) {
        let at = vec2<i32>(i % row, i / row) - reach;
        let v = vec2<f32>(at) / wide;
        let bell = max(exp(-0.5 * v * v) - 0.011109, vec2<f32>(0.0));
        let w = bell.x * bell.y;
        sum = sum + texel1(k + at) * w;
        all = all + w;
    }
    return sum / all;
}

// Each input is read in one place, for Direct3D's compiler puts every call in whole.
fn blurred(p: vec2<f32>, bright: f32) -> vec4<f32> {
    let t = select(bright, 1.0 - bright, param.invert == 1u);
    let n = fx.numbers;
    let last = i32(n.z);
    // The picture `i` and `share` of the next one.
    var i = 0;
    var share = 0.0;
    if (t > n.x && last > 0) {
        var near = n.x;
        var far = n.y;
        while (i < last - 1 && t > far) {
            near = far;
            far = far * STEP;
            i = i + 1;
        }
        // The widths of what is mixed add up by their squares.
        share = clamp((t * t - near * near) / max(far * far - near * near, 1e-9), 0.0, 1.0);
        if (share >= 0.9999) {
            i = i + 1;
            share = 0.0;
        }
    }
    let own = 1.0 - share;
    let next = i + 1;
    var sum = vec4<f32>(0.0);
    if (i == 0) {
        if (n.w > 0.0) {
            sum = small(p, min(t, n.x)) * own;
        } else {
            sum = at1(p) * own;
        }
    }
    if (i == 1 || (next == 1 && share > 0.0)) {
        sum = sum + soft2(p) * select(share, own, i == 1);
    }
    if (i == 2 || (next == 2 && share > 0.0)) {
        sum = sum + soft3(p) * select(share, own, i == 2);
    }
    if (i == 3 || (next == 3 && share > 0.0)) {
        sum = sum + soft4(p) * select(share, own, i == 3);
    }
    if (i == 4 || (next == 4 && share > 0.0)) {
        sum = sum + soft5(p) * select(share, own, i == 4);
    }
    if (i == 5 || (next == 5 && share > 0.0)) {
        sum = sum + soft6(p) * select(share, own, i == 5);
    }
    if (i == 6 || (next == 6 && share > 0.0)) {
        sum = sum + soft7(p) * select(share, own, i == 6);
    }
    return finished(sum);
}

// By the layer itself. Beside it the edge goes on, or nothing of it would get there.
@fragment
fn fs_map_blur(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let half = 0.5 / max(vec2<f32>(length(fx.across), length(fx.down)), vec2<f32>(1.0));
    let q = clamp(on_layer(p), half, 1.0 - half);
    return blurred(p, brightness(at0(from_layer(q))));
}

// By another one.
@fragment
fn fs_map_blur_by(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    return blurred(p, brightness(map0(p)));
}
