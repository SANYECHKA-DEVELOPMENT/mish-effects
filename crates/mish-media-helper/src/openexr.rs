// SPDX-License-Identifier: GPL-3.0-only
//! The layers of OpenEXR files, read without FFmpeg.
//!
//! FFmpeg gives one picture of such a file: red, green and blue of its first part, or of a layer
//! of that part by name. Everything else is read here: layers of later parts, and channels that
//! are no colours, such as depth, as grey.

use crate::source::Source;
use crate::video::Fail;
use exr::block::UncompressedBlock;
use exr::block::reader::{ChunksReader, Reader};
use exr::meta::attribute::{SampleType, Text};
use exr::meta::header::Header;

use ff::format::Pixel;
use ffmpeg_next as ff;
use half::f16;
use mish_core::project::MAX_LAYERS;
use std::collections::{BTreeMap, HashSet};
use std::io::{Read, Seek};
use std::panic::{AssertUnwindSafe, catch_unwind};

/// A picture takes no more memory than that.
const MOST_BYTES: usize = 3 << 30;
/// What an OpenEXR file begins with.
const MAGIC: [u8; 4] = [0x76, 0x2f, 0x31, 0x01];

/// The value of an attribute or a name. It may be damaged.
pub fn text(t: &Text) -> String {
    String::from_utf8_lossy(t.as_slice()).into_owned()
}

/// The reader of these files is not to take the helper with it, whatever is in one.
pub fn guarded<T>(f: impl FnOnce() -> Result<T, Fail>) -> Result<T, Fail> {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|_| Err(Fail::new("the file is broken")))
}

pub fn failed(e: &exr::error::Error) -> Fail {
    Fail::new(format!("OpenEXR: {e}"))
}

/// The name of a channel without its colour, and which colour that is.
pub fn split(name: &str) -> (&str, Option<usize>) {
    let (base, last) = name.rsplit_once('.').unwrap_or(("", name));
    let which = match last.to_ascii_lowercase().as_str() {
        "r" | "red" => Some(0),
        "g" | "green" => Some(1),
        "b" | "blue" => Some(2),
        "a" | "alpha" => Some(3),
        _ => None,
    };
    (base, which)
}

/// The size of the picture that a part is in, and where in it the part begins: it may leave it.
pub fn place(h: &Header) -> ([usize; 2], [i64; 2]) {
    let (at, window) = (
        h.own_attributes.layer_position,
        h.shared_attributes.display_window,
    );
    let corner = [
        i64::from(at.x()) - i64::from(window.position.x()),
        i64::from(at.y()) - i64::from(window.position.y()),
    ];
    ([window.size.x(), window.size.y()], corner)
}

/// A run of samples of one channel, as they are in the file.
pub struct Line<'a> {
    pub channel: usize,
    /// In the picture, and it may lie beside it.
    pub at: [i64; 2],
    pub bytes: &'a [u8],
}

/// Gives every line of one part in its whole size to `take`.
pub fn lines<R: Read + Seek>(
    reader: Reader<R>,
    part: usize,
    mut take: impl FnMut(&Line<'_>),
) -> Result<(), Fail> {
    let header = reader.headers()[part].clone();
    let (_, [left, top]) = place(&header);
    let mut chunks = reader
        .filter_chunks(false, |_, tile, block| {
            block.layer == part && tile.level_index.x() == 0 && tile.level_index.y() == 0
        })
        .map_err(|e| failed(&e))?;
    let meta = chunks.meta_data().clone();
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get().min(8));
    loop {
        let mut some = Vec::new();
        for c in chunks.by_ref().take(threads) {
            some.push(c.map_err(|e| failed(&e))?);
        }
        if some.is_empty() {
            return Ok(());
        }
        let blocks = std::thread::scope(|s| {
            let each = some.into_iter().map(|c| {
                let meta = &meta;
                s.spawn(move || UncompressedBlock::decompress_chunk(c, meta, false))
            });
            let each: Vec<_> = each.collect();
            let ends = each.into_iter().map(|t| {
                t.join()
                    .map_err(|_| Fail::new("the file is broken"))?
                    .map_err(|e| failed(&e))
            });
            ends.collect::<Result<Vec<_>, Fail>>()
        })?;
        for line in blocks.iter().flat_map(|b| b.lines(&header.channels)) {
            let at = line.location.position;
            take(&Line {
                channel: line.location.channel,
                at: [at.x() as i64 + left, at.y() as i64 + top],
                bytes: line.value,
            });
        }
    }
}

/// Channels that are shown as a picture.
#[derive(Clone, Debug, PartialEq)]
struct Layer {
    /// What it is called for the user, which no other in the file is.
    name: String,
    part: usize,
    /// The name its channels have in common.
    base: String,
    /// Red, green, blue and alpha. Of a channel alone all three colours are that one.
    channels: [Option<usize>; 4],
}

/// Names of channels that are three parts of one thing, and no colours.
const AXES: [[&str; 3]; 2] = [["x", "y", "z"], ["u", "v", "w"]];

/// The layers of one part, by their names in it.
fn of_part(h: &Header, numbers: &HashSet<String>) -> Vec<(String, String, [Option<usize>; 4])> {
    let part = h.own_attributes.layer_name.as_ref().map(text);
    let mut all: BTreeMap<String, Vec<(usize, String)>> = BTreeMap::new();
    for (i, c) in h.channels.list.iter().enumerate() {
        // Colour with fewer samples than brightness is put together by FFmpeg alone.
        if c.sampling.area() != 1 {
            continue;
        }
        let name = text(&c.name);
        let (base, last) = name.rsplit_once('.').unwrap_or(("", &name));
        let whole = if base.is_empty() {
            part.as_deref().unwrap_or_default()
        } else {
            base
        };
        // Numbers of objects look like noise; an effect shows them.
        if !numbers.contains(whole) {
            all.entry(base.to_owned()).or_default();
            if let Some(own) = all.get_mut(base) {
                own.push((i, last.to_owned()));
            }
        }
    }
    let mut out = Vec::new();
    for (base, own) in all {
        let named = |n: &str| {
            if base.is_empty() {
                n.to_owned()
            } else {
                format!("{base}.{n}")
            }
        };
        let mut colors = [None; 4];
        for (i, last) in &own {
            if let (_, Some(c)) = split(last) {
                colors[c].get_or_insert(*i);
            }
        }
        let mut used: Vec<usize> = Vec::new();
        if colors[..3].iter().all(Option::is_some) {
            used.extend(colors.iter().flatten());
            let what = if colors[3].is_some() { "RGBA" } else { "RGB" };
            let name = if base.is_empty() {
                what.to_owned()
            } else {
                base.clone()
            };
            out.push((name, base.clone(), colors));
        }
        for axes in AXES {
            let of = |n: &str| own.iter().find(|(_, last)| last.eq_ignore_ascii_case(n));
            let all = axes.map(|n| of(n).map(|(i, _)| *i));
            // Places on a surface have two.
            let enough =
                all[0].is_some() && all[1].is_some() && (all[2].is_some() || axes[0] == "u");
            if enough {
                used.extend(all.iter().flatten());
                let what = axes[..2 + usize::from(all[2].is_some())]
                    .concat()
                    .to_uppercase();
                let name = if base.is_empty() { what } else { base.clone() };
                out.push((name, base.clone(), [all[0], all[1], all[2], None]));
            }
        }
        for (i, last) in own.iter().filter(|(i, _)| !used.contains(i)) {
            out.push((
                named(last),
                base.clone(),
                [Some(*i), Some(*i), Some(*i), None],
            ));
        }
    }
    out
}

fn layers(headers: &[Header]) -> Vec<Layer> {
    let numbers = crate::objects::levels(headers);
    let mut out: Vec<Layer> = Vec::new();
    let mut taken = HashSet::new();
    for (part, h) in headers.iter().enumerate().filter(|(_, h)| !h.deep) {
        let own = h.own_attributes.layer_name.as_ref().map(text);
        let own = own.filter(|n| !n.is_empty());
        let own = own.unwrap_or_else(|| (part + 1).to_string());
        let found = of_part(h, &numbers);
        for (name, base, channels) in found {
            let full = match name.strip_prefix(&own) {
                _ if headers.len() == 1 => name,
                // Many programs say the name of the part once more in that of the channel.
                Some(rest) if rest.is_empty() || rest.starts_with('.') => name,
                _ if base.is_empty() && matches!(name.as_str(), "RGB" | "RGBA") => own.clone(),
                _ => format!("{own}.{name}"),
            };
            let line = |c: char| if c.is_control() { ' ' } else { c };
            let full: String = full.chars().map(line).collect();
            let mut one = full.clone();
            let mut n = 2;
            while !taken.insert(one.clone()) {
                one = format!("{full} ({n})");
                n += 1;
            }
            out.push(Layer {
                name: one,
                part,
                base,
                channels,
            });
            if out.len() == MAX_LAYERS {
                return out;
            }
        }
    }
    out
}

fn headers(source: &Source) -> Result<Vec<Header>, Fail> {
    guarded(|| {
        let r = exr::block::read(source.reader(), false).map_err(|e| failed(&e))?;
        Ok(r.into_meta_data().headers.into_iter().collect())
    })
}

fn is_exr(source: &Source) -> bool {
    let mut begins = [0; 4];
    source.reader().read_exact(&mut begins).is_ok() && begins == MAGIC
}

/// The layers that can be the picture of a file; none if it is of another kind.
pub fn names(source: &Source) -> Vec<String> {
    if !is_exr(source) {
        return Vec::new();
    }
    let all = headers(source).map(|h| layers(&h)).unwrap_or_default();
    all.into_iter().map(|l| l.name).collect()
}

/// Which layer of a file is its picture, and in which part, if FFmpeg would not find it: it
/// takes the channels R, G and B of the first part, and some programs give every layer a name.
fn usual(headers: &[Header]) -> Option<(String, usize)> {
    let mut all: Vec<(u32, usize, String)> = Vec::new();
    for (i, h) in headers.iter().enumerate().filter(|(_, h)| !h.deep) {
        let mut layers: BTreeMap<String, [bool; 3]> = BTreeMap::new();
        for c in &h.channels.list {
            let name = text(&c.name);
            if matches!(name.as_str(), "Y" | "y") {
                layers.insert(String::new(), [true; 3]);
            }
            if let (base, Some(which @ 0..3)) = split(&name) {
                layers.entry(base.to_owned()).or_default()[which] = true;
            }
        }
        let part = h.own_attributes.layer_name.as_ref().map(text);
        for (name, _) in layers.into_iter().filter(|(_, has)| *has == [true; 3]) {
            let full = format!("{}.{name}", part.as_deref().unwrap_or_default());
            let full = full.to_ascii_lowercase();
            let known = ["combined", "beauty", "rgba"];
            let rank = if full.contains("crypto") {
                3
            } else if known.iter().any(|k| full.contains(k)) {
                0
            } else if name.is_empty() {
                1
            } else {
                2
            };
            // What has no name at all comes before everything.
            if name.is_empty() && i == 0 && rank < 3 {
                return None;
            }
            all.push((rank, i, name));
        }
    }
    let (_, part, name) = all.into_iter().min()?;
    Some((name, part))
}

/// The layer that FFmpeg is to take for the picture, if it does not find it itself.
pub fn for_ffmpeg(source: &Source) -> Option<String> {
    let (name, part) = usual(&headers(source).ok()?)?;
    (part == 0).then_some(name)
}

/// A picture of an OpenEXR file, and the shape of its pixels.
pub struct Shown {
    pub frame: ff::frame::Video,
    pub aspect: f32,
}

/// The picture of an OpenEXR file where FFmpeg does not give it: the layer that is asked for, or
/// the usual one in a later part. `None` if it is for FFmpeg.
pub fn read(source: &Source, wanted: Option<&str>) -> Result<Option<Shown>, Fail> {
    if !is_exr(source) {
        return Ok(None);
    }
    let Ok(headers) = headers(source) else {
        // FFmpeg may know it, and says what is wrong if not.
        return Ok(None);
    };
    let all = layers(&headers);
    let found = if let Some(name) = wanted {
        let found = all.into_iter().find(|l| l.name == name);
        Some(found.ok_or_else(|| Fail::new(format!("the file has no layer {name}")))?)
    } else {
        let (base, part) = usual(&headers).unwrap_or_default();
        // NOTE: FFmpeg 9.1 gives black for later parts, and puts a picture whose window does not
        // begin at 0, 0 in the wrong place.
        let window = headers
            .first()
            .map(|h| h.shared_attributes.display_window.position);
        if part == 0 && window.is_none_or(|p| p.x() == 0 && p.y() == 0) {
            return Ok(None);
        }
        let colors = |l: &Layer| l.channels[0] != l.channels[1];
        let mut all = all.into_iter();
        let found = all.find(|l| l.part == part && l.base == base && colors(l));
        if found.is_none() && part > 0 {
            return Err(Fail::new("the picture of the file cannot be read"));
        }
        found
    };
    found.map(|l| guarded(|| picture(source, &l))).transpose()
}

fn picture(source: &Source, layer: &Layer) -> Result<Shown, Fail> {
    let reader = exr::block::read(source.reader(), false).map_err(|e| failed(&e))?;
    let header = reader.headers()[layer.part].clone();
    let ([w, h], _) = place(&header);
    let alpha = layer.channels[3].is_some();
    let planes = 3 + usize::from(alpha);
    let bytes = w.checked_mul(h).and_then(|n| n.checked_mul(planes * 4));
    if w == 0 || h == 0 || w > 65_536 || h > 65_536 || bytes.is_none_or(|b| b > MOST_BYTES) {
        return Err(Fail::new("the picture takes too much memory"));
    }
    let format = if alpha {
        Pixel::GBRAPF32LE
    } else {
        Pixel::GBRPF32LE
    };
    let mut frame = ff::frame::Video::new(format, w as u32, h as u32);
    if frame.planes() != planes {
        return Err(Fail::new("no memory for the picture"));
    }
    // As FFmpeg says of these files.
    frame.set_color_transfer_characteristic(ff::color::TransferCharacteristic::Linear);
    // Nothing is where the file has nothing.
    for p in 0..planes {
        frame.data_mut(p).fill(0);
    }
    // Green, blue, red and alpha, as the planes lie.
    let order = [1, 2, 0, 3].map(|c: usize| layer.channels[c]);
    let kinds: Vec<SampleType> = header.channels.list.iter().map(|c| c.sample_type).collect();
    lines(reader, layer.part, |line| {
        let [x0, y] = line.at;
        if !(0..h as i64).contains(&y) {
            return;
        }
        for (p, _) in order
            .iter()
            .enumerate()
            .filter(|(_, c)| **c == Some(line.channel))
        {
            let stride = frame.stride(p);
            let row = &mut frame.data_mut(p)[y as usize * stride..][..w * 4];
            let (out, _) = row.as_chunks_mut::<4>();
            let mut put = |i: usize, v: f32| {
                if let Ok(x) = usize::try_from(x0 + i as i64)
                    && let Some(o) = out.get_mut(x)
                {
                    *o = v.to_le_bytes();
                }
            };
            match kinds[line.channel] {
                SampleType::F16 => {
                    for (i, v) in line.bytes.as_chunks::<2>().0.iter().enumerate() {
                        put(i, f16::from_ne_bytes(*v).to_f32());
                    }
                }
                SampleType::F32 => {
                    for (i, v) in line.bytes.as_chunks::<4>().0.iter().enumerate() {
                        put(i, f32::from_ne_bytes(*v));
                    }
                }
                SampleType::U32 => {
                    for (i, v) in line.bytes.as_chunks::<4>().0.iter().enumerate() {
                        put(i, u32::from_ne_bytes(*v) as f32);
                    }
                }
            }
        }
    })?;
    Ok(Shown {
        frame,
        aspect: header.shared_attributes.pixel_aspect,
    })
}
