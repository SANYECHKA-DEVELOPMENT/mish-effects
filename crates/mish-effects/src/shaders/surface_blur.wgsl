// SPDX-License-Identifier: GPL-3.0-only
// One round of a blur that stops at edges. `numbers.xy` is the share of a place one step beside
// and above, `numbers.z` how many pixels a step is. Nothing changes where a pixel is opaque.

fn seen(c: vec4<f32>) -> vec3<f32> {
    return straight(vec4<f32>(c.rgb, max(c.a, 1e-6)));
}

// By how much two colours differ on a screen, in the channel where it is most.
fn apart(a: vec3<f32>, b: vec3<f32>) -> f32 {
    let d = abs(to_screen(a) - to_screen(b));
    return max(d.x, max(d.y, d.z));
}

@fragment
fn fs_surface(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let k = under(place(pos));
    let c = texel0(k);
    let own = seen(c);
    let step = i32(fx.numbers.z);
    let g = fx.numbers.xy;
    var sum = vec3<f32>(0.0);
    var all = 0.0;
    for (var i = 0; i < 25; i = i + 1) {
        let by = vec2<i32>(i % 5, i / 5) - 2;
        let far = abs(by);
        let there = texel0(k + by * step);
        let other = seen(there);
        let t = min(apart(own, other) / max(param.threshold, 1e-6), 1.0);
        let like = (1.0 - t * t) * (1.0 - t * t);
        let across = select(select(g.x * g.x * g.x * g.x, g.x, far.x == 1), 1.0, far.x == 0);
        let down = select(select(g.y * g.y * g.y * g.y, g.y, far.y == 1), 1.0, far.y == 0);
        let w = across * down * like * clamp(there.a, 0.0, 1.0);
        sum = sum + other * w;
        all = all + w;
    }
    return covering(select(own, sum / max(all, 1e-6), all > 1e-6), c.a);
}

// The edges that were left, one pixel wide.
@fragment
fn fs_edges(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let k = under(place(pos));
    let c = texel0(k);
    let own = seen(c);
    let right = texel0(k + vec2<i32>(1, 0));
    let below = texel0(k + vec2<i32>(0, 1));
    // The outline of the layer is no edge in it.
    let a = apart(own, seen(right)) * step(0.5, right.a);
    let b = apart(own, seen(below)) * step(0.5, below.a);
    let line = smoothstep(0.5, 1.0, max(a, b) / max(param.threshold, 1e-6));
    let ground = select(to_screen(own), vec3<f32>(0.0), param.view == 1u);
    return covering(from_screen(mix(ground, vec3<f32>(1.0), line)), c.a);
}
