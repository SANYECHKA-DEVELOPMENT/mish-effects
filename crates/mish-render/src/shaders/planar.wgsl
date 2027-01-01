// SPDX-License-Identifier: GPL-3.0-only
// From a picture for a file (16 bits, laid over black unless the file has alpha) to the planes of
// an encoder: limited range BT.709.

struct PlaneU {
    // of the picture
    size: vec2<u32>,
    // in words of four bytes: where the plane begins and how far its rows are apart, and where the
    // second plane begins that is made with it
    at: u32,
    stride: u32,
    second: u32,
    rows: u32,
    // 0 brightness, 1 U and V apart, 2 U and V in turns, 3 alpha, 4 colour at half the width into
    // `between`, for those of half the height
    what: u32,
    // bit 0: 10 bits in 16; bit 1: colour at half the width; bit 2: and at half the height; bit 3:
    // the 10 bits are the upper ones
    how: u32,
};

@group(0) @binding(0) var picture: texture_2d<u32>;
@group(0) @binding(1) var<uniform> plane: PlaneU;
@group(0) @binding(2) var<storage, read_write> words: array<u32>;
@group(0) @binding(3) var<storage, read_write> between: array<u32>;

fn color_at(p: vec2<i32>) -> vec4<f32> {
    let c = clamp(p, vec2<i32>(0), vec2<i32>(plane.size) - 1);
    return vec4<f32>(textureLoad(picture, c, 0)) / 65535.0;
}

fn luma(c: vec3<f32>) -> f32 {
    return dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
}

// The share of the pixels to either side of where a colour of half the size lies: a bicubic curve
// (B = 0, C = 0.6) twice as wide.
fn share(i: i32) -> f32 {
    let k = min(i, 7 - i);
    if (k == 3) {
        return 0.4359375;
    }
    if (k == 2) {
        return 0.1203125;
    }
    if (k == 1) {
        return -0.0421875;
    }
    return -0.0140625;
}

fn apart(c: vec3<f32>) -> vec2<f32> {
    let y = luma(c);
    return vec2<f32>((c.b - y) / 1.8556, (c.r - y) / 1.5748);
}

// Of half the width, at a row of the picture.
fn across(at: vec2<i32>) -> vec2<f32> {
    var c = vec3<f32>(0.0);
    for (var x = 0; x < 8; x = x + 1) {
        c = c + color_at(vec2<i32>(2 * at.x + x - 3, at.y)).rgb * share(x);
    }
    return apart(c);
}

fn half_width() -> i32 {
    return i32((plane.size.x + 1u) / 2u);
}

// U and V of a place in their plane, around 0.
fn chroma(at: vec2<i32>) -> vec2<f32> {
    if ((plane.how & 2u) == 0u) {
        return apart(color_at(at).rgb);
    }
    if ((plane.how & 4u) == 0u) {
        return across(at);
    }
    // Eight rows of what `across` has made: with all of it at once every colour would take 64
    // pixels, and a 4K frame three times as long.
    var c = vec2<f32>(0.0);
    let wide = half_width();
    let x = min(at.x, wide - 1);
    for (var i = 0; i < 8; i = i + 1) {
        let y = clamp(2 * at.y + i - 3, 0, i32(plane.size.y) - 1);
        c = c + unpack2x16snorm(between[y * wide + x]) * share(i);
    }
    return c;
}

// What is lost by 8 bits is spread over 8 by 8 pixels, or a soft sky would have steps. A whole
// number stays what it is.
fn spread(at: vec2<u32>) -> f32 {
    let q = at.x ^ at.y;
    let m = ((q & 4u) >> 2u) | ((at.y & 4u) >> 1u) | ((q & 2u) << 1u) | ((at.y & 2u) << 2u)
        | ((q & 1u) << 4u) | ((at.y & 1u) << 5u);
    return (f32(m) + 0.5) / 64.0;
}

// `v` counts steps of 8 bits. The number to write.
fn stored_as(v: f32, at: vec2<u32>) -> u32 {
    if ((plane.how & 1u) == 1u) {
        return u32(clamp(floor(v * 4.0 + 0.5), 0.0, 1023.0)) << select(0u, 6u, (plane.how & 8u) == 8u);
    }
    return u32(clamp(floor(v + spread(at)), 0.0, 255.0));
}

@compute @workgroup_size(8, 8)
fn cs_plane(@builtin(global_invocation_id) id: vec3<u32>) {
    if (id.x >= plane.stride || id.y >= plane.rows) {
        return;
    }
    if (plane.what == 4u) {
        between[id.y * plane.stride + id.x] = pack2x16snorm(across(vec2<i32>(id.xy)));
        return;
    }
    let ten = (plane.how & 1u) == 1u;
    // How many numbers a word has, and how many bits each.
    let n = select(4u, 2u, ten);
    let bits = select(8u, 16u, ten);
    let place = plane.at + id.y * plane.stride + id.x;
    var one = 0u;
    var two = 0u;
    if (plane.what == 2u) {
        // U and V in turns: half as many places.
        for (var i = 0u; i < n; i = i + 2u) {
            let at = vec2<u32>((id.x * n + i) / 2u, id.y);
            let c = 128.0 + 224.0 * chroma(vec2<i32>(at));
            one = one | (stored_as(c.x, at) << (i * bits)) | (stored_as(c.y, at) << ((i + 1u) * bits));
        }
        words[place] = one;
        return;
    }
    for (var i = 0u; i < n; i = i + 1u) {
        let at = vec2<u32>(id.x * n + i, id.y);
        if (plane.what == 1u) {
            let c = 128.0 + 224.0 * chroma(vec2<i32>(at));
            one = one | (stored_as(c.x, at) << (i * bits));
            two = two | (stored_as(c.y, at) << (i * bits));
        } else if (plane.what == 3u) {
            let most = select(255.0, 1023.0, ten);
            one = one | (u32(floor(color_at(vec2<i32>(at)).a * most + 0.5)) << (i * bits));
        } else {
            let y = 16.0 + 219.0 * luma(color_at(vec2<i32>(at)).rgb);
            one = one | (stored_as(y, at) << (i * bits));
        }
    }
    words[place] = one;
    if (plane.what == 1u) {
        words[plane.second + id.y * plane.stride + id.x] = two;
    }
}
