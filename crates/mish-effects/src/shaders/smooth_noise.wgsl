// SPDX-License-Identifier: GPL-3.0-only

// A number for every corner of the cells, the same on every graphics card.
fn scrambled(k: vec3<i32>, seed: u32) -> u32 {
    let c = bitcast<vec3<u32>>(k);
    var h = seed * 747796405u + 2891336453u;
    h = (h ^ (h >> 16u) ^ c.x) * 2654435769u;
    h = (h ^ (h >> 15u) ^ c.y) * 2246822519u;
    h = (h ^ (h >> 13u) ^ c.z) * 3266489917u;
    h = (h ^ (h >> 16u)) * 668265263u;
    return h ^ (h >> 15u);
}

// How much a corner adds at `d` from it: the slope there goes to one of the twelve edges of a
// cube.
fn slope(h: u32, d: vec3<f32>) -> f32 {
    let one = select(1.0, -1.0, (h & 1u) == 1u);
    let two = select(1.0, -1.0, (h & 2u) == 2u);
    let way = (h >> 2u) % 3u;
    if (way == 0u) {
        return one * d.x + two * d.y;
    }
    if (way == 1u) {
        return one * d.y + two * d.z;
    }
    return one * d.z + two * d.x;
}

// Smooth random numbers from about -1 to 1. Over the third axis they come again after `cycle`
// cells, if it is not 0.
fn smooth_noise(p: vec3<f32>, seed: u32, cycle: i32) -> f32 {
    let f = floor(p);
    let t = p - f;
    let k = vec3<i32>(f);
    let u = t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    var sum = 0.0;
    for (var i = 0; i < 8; i = i + 1) {
        let c = vec3<i32>(i & 1, (i >> 1u) & 1, (i >> 2u) & 1);
        var own = k + c;
        if (cycle > 0) {
            own.z = ((own.z % cycle) + cycle) % cycle;
        }
        let e = vec3<f32>(c);
        let share = mix(1.0 - u, u, e);
        sum = sum + share.x * share.y * share.z * slope(scrambled(own, seed), t - e);
    }
    return sum;
}

// The same, and how it rises along the first two axes.
fn sloping_noise(p: vec3<f32>, seed: u32, cycle: i32) -> vec3<f32> {
    let f = floor(p);
    let t = p - f;
    let k = vec3<i32>(f);
    let u = t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let du = 30.0 * t * t * (t * (t - 2.0) + 1.0);
    var sum = vec3<f32>(0.0);
    for (var i = 0; i < 8; i = i + 1) {
        let c = vec3<i32>(i & 1, (i >> 1u) & 1, (i >> 2u) & 1);
        var own = k + c;
        if (cycle > 0) {
            own.z = ((own.z % cycle) + cycle) % cycle;
        }
        let e = vec3<f32>(c);
        let h = scrambled(own, seed);
        let share = mix(1.0 - u, u, e);
        let more = mix(-du, du, e);
        let v = slope(h, t - e);
        // What a step along each axis adds, by the slope itself.
        let way = vec2<f32>(
            slope(h, vec3<f32>(1.0, 0.0, 0.0)),
            slope(h, vec3<f32>(0.0, 1.0, 0.0)),
        );
        let all = share.x * share.y * share.z;
        sum = sum + vec3<f32>(
            all * v,
            more.x * share.y * share.z * v + all * way.x,
            share.x * more.y * share.z * v + all * way.y,
        );
    }
    return sum;
}
