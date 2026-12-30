// SPDX-License-Identifier: GPL-3.0-only
//! A rendered picture with objects, as programs for 3D write it.
//!
//! 64 × 48 pixels with a border of 4 that nothing was written for. On the left is [`LEFT`], on
//! the right [`RIGHT`], and the two columns in the middle belong to both, a quarter and three.

use exr::prelude::*;
use mish_media::objects::id_of;
use std::path::Path;

pub const WIDE: usize = 64;
pub const HIGH: usize = 48;
pub const BORDER: usize = 4;
pub const LEFT: &str = "Ball, big";
pub const RIGHT: &str = "Куб";
pub const MATERIAL: &str = "Glass";

#[derive(Clone, Copy, Debug)]
pub struct Made {
    /// The picture is in the channels R, G and B, and not in a layer with a name.
    pub plain: bool,
    /// The names of the objects are in the file.
    pub named: bool,
    /// The picture and the objects are in parts of their own, and the picture in this one.
    pub parts: Option<usize>,
    pub compression: Compression,
}

impl Default for Made {
    fn default() -> Made {
        Made {
            plain: false,
            named: true,
            parts: None,
            compression: Compression::ZIP16,
        }
    }
}

/// How much of the column the object on the left covers.
fn left(x: usize) -> f32 {
    match x {
        ..31 => 1.0,
        31 | 32 => 0.25,
        _ => 0.0,
    }
}

pub fn write(path: &Path, made: Made) {
    let size = Vec2(WIDE - 2 * BORDER, HIGH - 2 * BORDER);
    let channel = |name: String, value: &dyn Fn(usize) -> f32| {
        let row: Vec<f32> = (0..size.0).map(|x| value(x + BORDER)).collect();
        AnyChannel::new(name.as_str(), FlatSamples::F32(row.repeat(size.1)))
    };
    let view = if made.plain { "" } else { "View." };
    let picture = if made.plain { "" } else { "View.Combined." };
    let id = |name: &str| f32::from_bits(id_of(name));
    let colors = vec![
        channel(format!("{picture}R"), &left),
        channel(format!("{picture}G"), &|x| 1.0 - left(x)),
        channel(format!("{picture}B"), &|_| 0.0),
        channel(format!("{picture}A"), &|_| 1.0),
    ];
    // The one that covers most is the first.
    let first = |x| if left(x) > 0.5 { LEFT } else { RIGHT };
    let second = |x| if left(x) == 0.25 { id(LEFT) } else { 0.0 };
    let object = format!("{view}CryptoObject");
    let objects = vec![
        channel(format!("{object}00.r"), &|x| id(first(x))),
        channel(format!("{object}00.g"), &|x| left(x).max(1.0 - left(x))),
        channel(format!("{object}00.b"), &second),
        channel(format!("{object}00.a"), &|x| left(x).min(1.0 - left(x))),
        channel(format!("{object}01.r"), &|_| 0.0),
        channel(format!("{object}01.g"), &|_| 0.0),
        channel(format!("{object}01.b"), &|_| 0.0),
        channel(format!("{object}01.a"), &|_| 0.0),
    ];
    let material = format!("{view}CryptoMaterial");
    let materials = vec![
        channel(format!("{material}00.R"), &|_| id(MATERIAL)),
        channel(format!("{material}00.G"), &|_| 1.0),
        channel(format!("{material}00.B"), &|_| 0.0),
        channel(format!("{material}00.A"), &|_| 0.0),
    ];
    let about = |key: &str, set: &str, names: &[&str]| {
        let all: Vec<_> = names
            .iter()
            .map(|n| format!("\"{n}\":\"{:08x}\"", id_of(n)))
            .collect();
        let mut out = vec![
            (format!("cryptomatte/{key}/name"), set.to_owned()),
            (format!("cryptomatte/{key}/hash"), "MurmurHash3_32".into()),
        ];
        if made.named {
            let all = format!("{{{}}}", all.join(","));
            out.push((format!("cryptomatte/{key}/manifest"), all));
        }
        out
    };
    let mut told = about("1234567", &object, &[LEFT, RIGHT]);
    told.extend(about("89abcde", &material, &[MATERIAL]));
    let layer = |name: Option<&str>, channels: Vec<AnyChannel<FlatSamples>>| {
        let mut own = LayerAttributes {
            layer_name: name.map(Text::from),
            layer_position: Vec2(BORDER as i32, BORDER as i32),
            ..LayerAttributes::default()
        };
        for (key, value) in &told {
            let bytes = value.as_bytes().iter().copied().collect();
            let value = AttributeValue::Text(Text::from_bytes_unchecked(bytes));
            own.other.insert(Text::from(key.as_str()), value);
        }
        let encoding = Encoding {
            compression: made.compression,
            ..Encoding::SMALL_LOSSLESS
        };
        Layer::new(size, own, encoding, AnyChannels::sort(channels.into()))
    };
    let layers = if let Some(at) = made.parts {
        let mut all = vec![
            layer(Some("materials"), materials),
            layer(Some("objects"), objects),
        ];
        all.insert(at, layer(Some("picture"), colors));
        all
    } else {
        vec![layer(
            None,
            colors.into_iter().chain(objects).chain(materials).collect(),
        )]
    };
    let window = IntegerBounds::from_dimensions(Vec2(WIDE, HIGH));
    let image = Image::from_layers(ImageAttributes::new(window), layers);
    image.write().to_file(path).expect("a file");
}
