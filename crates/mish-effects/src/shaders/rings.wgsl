// SPDX-License-Identifier: GPL-3.0-only

// Through which size of the shape a place goes, and how much farther a pixel outwards is of that.
fn size_at(d: vec2<f32>, turned: f32) -> vec2<f32> {
    let far = length(d);
    if (param.shape == 0u || far < 1e-6) {
        return vec2<f32>(far, 1.0);
    }
    let sides = floor(param.sides);
    // Folded together it is one line, from a corner to the middle of a side or to the next notch.
    let turns = (turns_of(d) - turned + 0.25) * sides;
    let fold = abs(turns - round(turns)) / sides;
    let own = far * vec2<f32>(cosine(fold), sine(fold));
    let half_ = 0.5 / sides;
    var inner = cosine(half_);
    if (param.shape == 2u) {
        inner = inner * param.depth;
    }
    let side = inner * vec2<f32>(cosine(half_), sine(half_)) - vec2<f32>(1.0, 0.0);
    let whole = side.y;
    let size = (own.x * side.y - own.y * side.x) / max(whole, 1e-6);
    return vec2<f32>(size, abs(whole) / max(length(side), 1e-6));
}

@fragment
fn fs_rings(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = place(pos);
    let d = from_there(p, param.center);
    let one = pixel();
    let far = length(d);
    var fine = max(one.x, one.y);
    if (far > 1e-6) {
        fine = length(d / far * one);
    }
    fine = max(fine, 1e-6);
    let speed = max(param.speed, 1e-3);
    let wide = 0.5 * max(param.start_width, param.end_width) + fine;
    // The shape is at least so much nearer than its corners.
    var inner = 1.0;
    if (param.shape > 0u) {
        inner = cosine(0.5 / floor(param.sides));
    }
    if (param.shape == 2u) {
        inner = inner * param.depth;
    }
    // Ages of the rings that may be here, and which those are.
    let flat_ = max(size_at(vec2<f32>(1.0, 0.0), 0.0).y, 0.02);
    let least = (far - wide / flat_) / speed;
    let most = min((far / max(inner, 0.02) + wide / flat_) / speed, param.lasts);
    let age0 = fx.numbers.x;
    let from_ = max(ceil((least - age0) * param.rate), 0.0);
    let to = min(floor((most - age0) * param.rate), fx.numbers.y);
    var part = 0.0;
    // Where more than these are over each other nothing is left between them.
    for (var i = 0; i < 64; i = i + 1) {
        let n = from_ + f32(i);
        if (n > to) {
            break;
        }
        let age = age0 + n / param.rate;
        let life = age / param.lasts;
        if (life > 1.0) {
            break;
        }
        let r = mix(param.start_width, param.end_width, life) * 0.5;
        let own = size_at(d, param.angle / 6.283185307179586 + param.spin * age);
        let off = abs(own.x - age * speed) * own.y;
        // Thinner than a pixel it is as much weaker.
        let there = clamp((r - off) / fine + 0.5, 0.0, 1.0) * min(2.0 * r / fine, 1.0);
        let up = clamp(life / max(param.fade_in, 1e-4), 0.0, 1.0);
        let down = clamp((1.0 - life) / max(param.fade_out, 1e-4), 0.0, 1.0);
        part = max(part, there * select(up, 1.0, param.fade_in <= 0.0) * down);
    }
    return drawn(p, param.color.rgb, part);
}
