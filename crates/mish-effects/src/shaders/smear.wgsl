// SPDX-License-Identifier: GPL-3.0-only
// First how far each place around the part goes along with it, then all the steps of the way back.

const POINTS = 128;
const STEPS = 32;

// 1 in the part, falling to nothing at the reach, which `numbers` have. The picture lies over the
// sides of the part with the reach around them.
@fragment
fn fs_smear_part(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    var low = param.part[0].xy;
    var high = low;
    for (var i = 1; i < POINTS; i = i + 1) {
        low = min(low, param.part[i].xy);
        high = max(high, param.part[i].xy);
    }
    let reach = fx.numbers.xy;
    let p = mix(low - reach, high + reach, place(pos) / fx.size);
    var near = 1e30;
    var inside = false;
    var a = (param.part[POINTS - 1].xy - p) / reach;
    for (var i = 0; i < POINTS; i = i + 1) {
        let b = (param.part[i].xy - p) / reach;
        let way = b - a;
        let t = clamp(-dot(a, way) / max(dot(way, way), 1e-20), 0.0, 1.0);
        let d = a + way * t;
        near = min(near, dot(d, d));
        if ((a.y > 0.0) != (b.y > 0.0) && a.x - a.y * way.x / way.y > 0.0) {
            inside = !inside;
        }
        a = b;
    }
    let along = select(1.0 - smoothstep(0.0, 1.0, sqrt(near)), 1.0, inside);
    // In two parts: a half has too few digits for a long way.
    let rough = round(along * 1024.0) / 1024.0;
    return finished(vec4<f32>(rough, (along - rough) * 1024.0, 0.0, 1.0));
}

// Where the part is at this part of the way, from where it began.
fn gone(part: f32) -> vec2<f32> {
    if (param.way[0].z < 0.5) {
        return vec2<f32>(0.0);
    }
    let last = select(POINTS - 1, POINTS, param.way[0].w > 0.5);
    let at = clamp(part, 0.0, 1.0) * f32(last);
    let k = min(i32(floor(at)), last - 1);
    let there = mix(param.way[k].xy, param.way[(k + 1) % POINTS].xy, at - f32(k));
    return there - param.way[0].xy;
}

fn source(p0: vec2<f32>) -> vec2<f32> {
    let low = fx.numbers.xy;
    let wide = max(fx.numbers.zw - low, vec2<f32>(1e-6));
    let middle = low + 0.5 * wide;
    var p = p0;
    var now = param.amount;
    var at = gone(now);
    for (var i = STEPS; i > 0; i = i - 1) {
        let before = param.amount * f32(i - 1) / f32(STEPS);
        let was = gone(before);
        // Where it lay in the part before all this. Turning goes by the pixels of the layer.
        let d = rotated((p - middle - at) / fx.scale, -param.turn * now) * pow(param.size, -now);
        let q = (d * fx.scale + 0.5 * wide) / wide;
        if (all(q > vec2<f32>(0.0)) && all(q < vec2<f32>(1.0))) {
            let two = at1(q * fx.size).xy;
            let along = clamp(two.x + two.y / 1024.0, 0.0, 1.0);
            let back = middle + was + rotated(d, param.turn * before) * pow(param.size, before) * fx.scale;
            p = mix(p, back, along);
        }
        now = before;
        at = was;
    }
    return p;
}
