// SPDX-License-Identifier: GPL-3.0-only
// Color conversion pass: footage into the working space, the working space to output.
// The engine appends `fn mish_convert(px: vec4<f32>) -> vec4<f32>` (an OCIO function or
// the identity) after this text, and before it `fn source_pixel(p: vec2<i32>) -> vec4<f32>`:
// the pixel of a picture, or one put together from the planes of a decoded frame.

struct ConvU {
    // bit 0 input is straight alpha, bit 1 ignore input alpha, bit 2 decode sRGB,
    // bit 3 encode sRGB, bit 4 write straight alpha, bit 5 clamp to 0..1,
    // bit 6 the input is sRGB-encoded working values (exposure decodes them first),
    // bit 7 lay it over black, for a file without alpha (whole numbers only)
    flags: u32,
    // 0 all channels, 1 red, 2 green, 3 blue, 4 alpha
    channel: u32,
    // stops
    exposure: f32,
    // what 1 becomes in whole numbers
    most: f32,
};

@group(0) @binding(1) var<uniform> cu: ConvU;

fn srgb_to_linear(v: vec3<f32>) -> vec3<f32> {
    let a = abs(v);
    let lo = a / 12.92;
    let hi = pow((a + 0.055) / 1.055, vec3<f32>(2.4));
    return sign(v) * select(hi, lo, a <= vec3<f32>(0.04045));
}

fn linear_to_srgb(v: vec3<f32>) -> vec3<f32> {
    let a = abs(v);
    let lo = a * 12.92;
    let hi = 1.055 * pow(a, vec3<f32>(1.0 / 2.4)) - 0.055;
    return sign(v) * select(hi, lo, a <= vec3<f32>(0.0031308));
}

fn converted(pos: vec4<f32>) -> vec4<f32> {
    let c = source_pixel(vec2<i32>(pos.xy));
    var a = c.a;
    var s: vec3<f32>;
    if ((cu.flags & 2u) != 0u) {
        a = 1.0;
        s = c.rgb;
    } else if ((cu.flags & 1u) != 0u) {
        s = c.rgb;
    } else if (a > 0.0) {
        s = c.rgb / a;
    } else {
        s = vec3<f32>(0.0);
    }
    if ((cu.flags & 4u) != 0u) {
        s = srgb_to_linear(s);
    }
    if (cu.exposure != 0.0) {
        let k = exp2(cu.exposure);
        if ((cu.flags & 64u) != 0u) {
            s = linear_to_srgb(srgb_to_linear(s) * k);
        } else {
            s = s * k;
        }
    }
    s = mish_convert(vec4<f32>(s, 1.0)).rgb;
    if ((cu.flags & 8u) != 0u) {
        s = linear_to_srgb(s);
    }
    var o: vec4<f32>;
    if ((cu.flags & 16u) != 0u) {
        o = vec4<f32>(s, a);
    } else {
        o = vec4<f32>(s * a, a);
    }
    // One channel, as opaque grey.
    if (cu.channel != 0u) {
        var v = a;
        if (cu.channel == 1u) {
            v = s.r;
        } else if (cu.channel == 2u) {
            v = s.g;
        } else if (cu.channel == 3u) {
            v = s.b;
        }
        o = vec4<f32>(v, v, v, 1.0);
    }
    if ((cu.flags & 32u) != 0u) {
        o = clamp(o, vec4<f32>(0.0), vec4<f32>(1.0));
    }
    return o;
}

@fragment
fn fs_convert(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    return stored(converted(pos));
}

// For files that keep whole numbers, from 0 to `most`.
@fragment
fn fs_convert_whole(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<u32> {
    var o = clamp(converted(pos), vec4<f32>(0.0), vec4<f32>(1.0));
    if ((cu.flags & 128u) != 0u) {
        o = vec4<f32>(o.rgb * o.a, 1.0);
    }
    return vec4<u32>(floor(o * cu.most + 0.5));
}
