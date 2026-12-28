// SPDX-License-Identifier: GPL-3.0-only

// How much of a moment is in a pixel that lies `off` steps before it.
fn part_of(off: f32) -> f32 {
    if (param.mix == 1u) {
        return max(1.0 - abs(off), 0.0);
    }
    // A little to one side: what lies right between two is the same on every graphics card.
    return select(0.0, 1.0, off > -0.5003 && off <= 0.4997);
}

// Some of the moments, and what the passes before had of theirs. `numbers`: the number of the
// first here, how many there are, and the number of the last of all. Half bright is now, and so is
// a place where the map has nothing.
fn displaced(p: vec2<f32>, map: vec4<f32>) -> vec4<f32> {
    let bright = brightness(vec4<f32>(straight(map), 1.0));
    let at = mix(0.5, bright, clamp(map.a, 0.0, 1.0)) * fx.numbers.z - fx.numbers.x;
    var out = vec4<f32>(0.0);
    if (fx.numbers.x > 0.0) {
        out = at0(p);
    }
    out = out + at2(p) * part_of(0.0 - at);
    out = out + at3(p) * part_of(1.0 - at) * step(2.0, fx.numbers.y);
    out = out + at4(p) * part_of(2.0 - at) * step(3.0, fx.numbers.y);
    out = out + at5(p) * part_of(3.0 - at) * step(4.0, fx.numbers.y);
    out = out + at6(p) * part_of(4.0 - at) * step(5.0, fx.numbers.y);
    out = out + at7(p) * part_of(5.0 - at) * step(6.0, fx.numbers.y);
    return finished(out);
}

@fragment
fn fs_time_displacement(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    return displaced(p, at1(p));
}

@fragment
fn fs_time_displacement_by(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    return displaced(p, map1(p));
}
