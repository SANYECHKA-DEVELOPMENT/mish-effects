// SPDX-License-Identifier: GPL-3.0-only
// Every point of the first outline goes to that of the second with the same number. `numbers.x` is 1
// if both are closed.

const POINTS = 128;

fn goal(i: i32) -> vec2<f32> {
    return mix(param.first[i].xy, param.second[i].xy, param.amount);
}

// How far `p` is inside the limit, or nothing.
fn within(p: vec2<f32>) -> f32 {
    var near = 1e30;
    var inside = false;
    var a = param.limit[POINTS - 1].xy - p;
    for (var i = 0; i < POINTS; i = i + 1) {
        let b = param.limit[i].xy - p;
        let way = b - a;
        let t = clamp(-dot(a, way) / max(dot(way, way), 1e-12), 0.0, 1.0);
        let d = a + way * t;
        near = min(near, dot(d, d));
        if ((a.y > 0.0) != (b.y > 0.0) && a.x - a.y * way.x / way.y > 0.0) {
            inside = !inside;
        }
        a = b;
    }
    return select(0.0, sqrt(near), inside);
}

// Every point of the line pulls with one over the square of how far it is, which is summed up
// exactly over each piece. On the line itself this is what the line does, in a circle that grows
// it is the picture made larger, and far away it is nothing.
fn source(p: vec2<f32>) -> vec2<f32> {
    let pieces = select(POINTS - 1, POINTS, fx.numbers.x > 0.5);
    var a = goal(0) - p;
    var pull = param.first[0].xy - p - a;
    var sum = vec2<f32>(0.0);
    var whole = 0.0;
    var near = 1e30;
    for (var i = 0; i < pieces; i = i + 1) {
        let n = (i + 1) % POINTS;
        let b = goal(n) - p;
        let next = param.first[n].xy - p - b;
        let way = b - a;
        let long = length(way);
        if (long > 1e-5) {
            let far = abs(a.x * b.y - a.y * b.x);
            let high = max(far / long, 1e-3);
            let from_foot = dot(a, way) / long;
            let all = turns_of(vec2<f32>(dot(a, b), far)) * 6.283185307179586 / high;
            let ends = max(vec2<f32>(dot(a, a), dot(b, b)), vec2<f32>(1e-6));
            let later = clamp((0.5 * log(ends.y / ends.x) - from_foot * all) / long, 0.0, all);
            sum = sum + pull * (all - later) + next * later;
            whole = whole + all;
            let t = clamp(-from_foot / long, 0.0, 1.0);
            let d = a + way * t;
            near = min(near, dot(d, d));
        }
        a = b;
        pull = next;
    }
    var by = sum / max(whole, 1e-12);
    if (param.limit[0].z > 0.5) {
        let left = within(p);
        by = by * left / max(left + sqrt(near), 1e-6);
    }
    return p + by;
}
