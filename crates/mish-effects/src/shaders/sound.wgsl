// SPDX-License-Identifier: GPL-3.0-only
// After `turns.wgsl` and `drawn.wgsl`: numbers along a line or around a circle. The second input has them in a row.
// Lengths are pixels of the layer.

// Number `i`, and if there is one: around a circle the first comes after the last.
fn height_of(i: i32) -> vec2<f32> {
    let n = i32(textureDimensions(input1).x);
    var k = i;
    if (param.form == 1u) {
        k = ((i % n) + n) % n;
    }
    let there = k >= 0 && k < n;
    let v = texel1(vec2<i32>(clamp(k, 0, n - 1), 0)).x * param.height;
    return vec2<f32>(v, select(0.0, 1.0, there));
}

// How much of the inside is here, `d` pixels from its edge.
fn within(d: f32, soft: f32) -> f32 {
    return clamp(d / soft + 0.5, 0.0, 1.0);
}

fn to_segment(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let way = b - a;
    let t = clamp(dot(p - a, way) / max(dot(way, way), 1e-9), 0.0, 1.0);
    return length(p - a - way * t);
}

// How much of a pixel the drawing covers, and how high above the line it is. `style` is 0 for bars,
// 1 for a line, 2 for dots. `side`: 0 on both sides of the line, 1 above, 2 below, and 3 where the
// number says.
fn sound_drawn(p: vec2<f32>, style: u32, side: u32) -> vec2<f32> {
    let d = from_there(p, param.start);
    let way = from_there(param.end, param.start);
    let far = max(length(way), 1e-3);
    let n = f32(textureDimensions(input1).x);
    // Along the line and above it, how long it is, and how much wider the circle is out here.
    let dir = way / far;
    var at = vec2<f32>(dot(d, dir), d.x * dir.y - d.y * dir.x);
    var long = far;
    var wide = 1.0;
    if (param.form == 1u) {
        let turn = turns_of(vec2<f32>(at.x, -at.y));
        long = far * 6.283185307;
        wide = length(d) / far;
        at = vec2<f32>((turn - floor(turn)) * long, length(d) - far);
    }
    let one = pixel();
    let fine = max(one.x, one.y);
    let half = 0.5 * param.thickness;
    let soft = max(fine, param.softness * param.thickness);
    // Thinner than a pixel it is as much weaker.
    let thin = clamp(param.thickness / fine, 0.0, 1.0);
    let gap = long / n;
    let k = i32(floor(clamp(at.x / gap, -100.0, n + 100.0)));
    // As far as one can reach. Thicker than 90 of the gaps it is not whole any more.
    let reach = i32(clamp(ceil((half + soft) / gap) + 1.0, 1.0, 45.0));
    var part = 0.0;
    var next = height_of(k - reach);
    for (var i = 0; i <= 90; i = i + 1) {
        if (i <= 2 * reach) {
            let this_one = k - reach + i;
            let own = next;
            next = height_of(this_one + 1);
            let mid = (f32(this_one) + 0.5) * gap;
            let x = (at.x - mid) * wide;
            let high = own.x;
            var y = at.y;
            if (side == 0u) {
                y = abs(y);
            } else if (side == 2u) {
                y = -y;
            }
            var here = 0.0;
            if (style == 0u) {
                let top = max(high, 0.0);
                var low = min(high, 0.0);
                if (side == 0u) {
                    low = -top;
                }
                here = within(half - abs(x), soft) * within(min(top - y, y - low), fine)
                    * clamp((top - low) / fine, 0.0, 1.0);
            } else if (style == 2u) {
                here = within(half - length(vec2<f32>(x, y - high)), soft);
            } else {
                let there = to_segment(vec2<f32>(x, y), vec2<f32>(0.0, high),
                    vec2<f32>(gap * wide, next.x));
                here = within(half - there, soft) * next.y;
            }
            part = max(part, here * own.y);
        }
    }
    return vec2<f32>(part * thin, clamp(abs(at.y) / max(param.height, 1e-3), 0.0, 1.0));
}
