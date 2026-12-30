// SPDX-License-Identifier: GPL-3.0-only
// After `bands.wgsl`. What is no stronger than the grain goes, band by band. Before that the frames
// beside this one help, wherever they show the same.

// How strong the grain of a brightness is: the three tones are the inputs from `first` on.
fn grain_at(y: f32, a: vec4<f32>, b: vec4<f32>, c: vec4<f32>) -> vec4<f32> {
    let t = tones(y * 0.57735027);
    return a * t.x + b * t.y + c * t.z;
}

// Reads this frame taken apart, the one before, the one after, the whole strength of the tones and
// that of the two differences in parts of it.
// `numbers`: which of the two are there. The fourth part says how much of the grain is left.
@fragment
fn fs_frames(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let k = under(p);
    let own = texel0(k);
    let before = taken_apart(at1(p));
    let after = taken_apart(at2(p));
    let k1 = vec2<i32>(floor(p * fx.inputs[1].xy + fx.inputs[1].zw));
    let k2 = vec2<i32>(floor(p * fx.inputs[2].xy + fx.inputs[2].zw));
    var far = vec2<f32>(0.0);
    var hue = vec2<f32>(0.0);
    var all = vec2<f32>(0.0);
    for (var i = 0; i < 25; i = i + 1) {
        let by = vec2<i32>(i % 5 - 2, i / 5 - 2);
        let c = texel0(k + by);
        let a = taken_apart(texel1(k1 + by));
        let b = taken_apart(texel2(k2 + by));
        let there = select(vec2<f32>(0.0), vec2<f32>(1.0), vec2<f32>(a.a, b.a) * c.a > vec2<f32>(0.0));
        let d = vec2<f32>(a.x - c.x, b.x - c.x);
        far = far + d * d * there;
        let u = a.yz - c.yz;
        let v = b.yz - c.yz;
        hue = hue + vec2<f32>(dot(u, u), dot(v, v)) * there;
        all = all + there;
    }
    let o = vec2<i32>(0);
    let s = dot(texel3(o).xyz, tones(own.x * 0.57735027));
    let t = s * length(vec2<f32>(length(texel4(o)), length(texel5(o))));
    // Two frames with grain of their own are twice as far from each other as one is from none. A
    // frame that is there twice has the same grain, and does not help.
    let r = far / max(all, vec2<f32>(1.0)) / max(2.0 * s * s, 1e-9);
    let q = hue / max(all, vec2<f32>(1.0)) / max(2.0 * t * t, 1e-9);
    var w = smoothstep(vec2<f32>(0.1), vec2<f32>(0.4), r) * (1.0 - smoothstep(vec2<f32>(1.5), vec2<f32>(2.5), max(r, q)));
    w = w * fx.numbers.xy * step(vec2<f32>(24.5), all);
    let sum = 1.0 + w.x + w.y;
    let v = (own.rgb + before.rgb * w.x + after.rgb * w.y) / sum;
    let left = sqrt(1.0 + w.x * w.x + w.y * w.y) / sum;
    return finished(vec4<f32>(v, left * step(1e-6, own.a)));
}

// What is kept of a band: all where much more goes on around than grain, nothing where not.
fn kept(energy: f32, grain: f32) -> f32 {
    let g = grain * grain;
    return clamp((energy - g) / max(energy, 1e-12), 0.0, 1.0);
}

// Energy of a band around here for the parts that are asked for, from two pictures.
fn cleaned(k: vec2<i32>, part: i32, s: vec4<f32>) -> f32 {
    let last = vec2<i32>(textureDimensions(input0)) - 1;
    var sum = vec4<f32>(0.0);
    for (var i = 0; i < 9; i = i + 1) {
        let by = vec2<i32>(i % 3 - 1, i / 3 - 1);
        let k1 = clamp(k + by, vec2<i32>(0), last);
        let k2 = clamp(k + by * 2, vec2<i32>(0), last);
        let k4 = clamp(k + by * 4, vec2<i32>(0), last);
        let k8 = clamp(k + by * 8, vec2<i32>(0), last);
        let d = vec4<f32>(
            texel0(k1)[part] - texel1(k1)[part],
            texel1(k2)[part] - texel2(k2)[part],
            texel2(k4)[part] - texel3(k4)[part],
            texel3(k8)[part] - texel4(k8)[part],
        );
        sum = sum + d * d;
    }
    let e = sum / 9.0;
    let c = vec4<f32>(texel0(k)[part], texel1(k)[part], texel2(k)[part], texel3(k)[part]);
    let base = texel4(k)[part];
    let d = c - vec4<f32>(c.yzw, base);
    return base + d.x * kept(e.x, s.x) + d.y * kept(e.y, s.y) + d.z * kept(e.z, s.z)
        + d.w * kept(e.w, s.w);
}

// A little more than the grain itself, for by chance some places have more of it.
const SURE: f32 = 1.5;

@fragment
fn fs_clean_bright(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let k = under(place(pos));
    let o = vec2<i32>(0);
    let c = texel4(k);
    let s = grain_at(c.x, texel5(o), texel6(o), texel7(o)) * (SURE * c.a * param.amount);
    return finished(vec4<f32>(cleaned(k, 0, s)));
}

@fragment
fn fs_clean_color(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let k = under(place(pos));
    let o = vec2<i32>(0);
    let c = texel4(k);
    let tone = dot(texel7(o).xyz, tones(c.x * 0.57735027));
    let more = SURE * c.a * param.color * tone;
    let a = cleaned(k, 1, texel5(o) * more);
    let b = cleaned(k, 2, texel6(o) * more);
    return finished(vec4<f32>(a, b, 0.0, 1.0));
}

@fragment
fn fs_remove_grain(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let own = at0(p);
    if (own.a <= 0.0) {
        return finished(own);
    }
    let k = vec2<i32>(floor(p * fx.inputs[1].xy + fx.inputs[1].zw));
    let v = together(vec3<f32>(texel1(k).x, texel2(k).xy));
    if (param.view == 1u) {
        // What goes, on grey and four times as strong.
        let gone = to_screen(straight(own)) - v;
        return covering(from_screen(clamp(0.5 + 4.0 * gone, vec3<f32>(0.0), vec3<f32>(1.0))), own.a);
    }
    return covering(from_screen(v), own.a);
}
