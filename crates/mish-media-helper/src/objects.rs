// SPDX-License-Identifier: GPL-3.0-only
//! What an OpenEXR file has besides one picture: objects as Cryptomatte keeps them, and layers.
//!
//! FFmpeg gives one picture of such a file. The rest is read here, without it.

use crate::source::Source;
use crate::video::Fail;
use exr::block::UncompressedBlock;
use exr::block::reader::ChunksReader;
use exr::meta::attribute::{AttributeValue, SampleType, Text};
use exr::meta::header::Header;
use mish_media::frame::{ColorDesc, Family, FrameDesc, PlaneDesc, code};
use mish_media::objects::{Found, Wanted, written};
use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};

/// The objects of one frame take no more memory than that.
const MOST_BYTES: usize = 3 << 30;
/// Objects to a pixel that are read. Renderers write six.
const MOST_RANKS: usize = 32;
/// What the others keep of their colour once some are chosen.
const FAINT: f32 = 0.25;

/// A set of objects in a file.
struct Set {
    name: String,
    header: usize,
    /// The channels with the number of an object and with how much of a pixel it covers, the one
    /// that covers most first.
    ranks: Vec<[usize; 2]>,
    /// JSON: the name of each object with its number.
    names: Option<String>,
}

/// The number of an object, as the file has it, and how much of the pixel it covers.
type Part = [f32; 2];

/// The objects of one frame.
struct Frame {
    /// The file and its frame, and the set that was asked for.
    of: (u32, u64, String),
    size: [usize; 2],
    /// `ranks` parts for each pixel.
    parts: Vec<Part>,
    ranks: usize,
    names: HashMap<u32, String>,
    sets: Vec<String>,
}

/// Keeps the last frame: objects are chosen one after another, and each time it is shown again.
#[derive(Default)]
pub struct Objects {
    kept: Option<Frame>,
}

/// A picture of the objects for the main process.
pub struct Shown {
    pub desc: FrameDesc,
    pub bytes: Vec<u8>,
}

fn text(t: &Text) -> String {
    String::from_utf8_lossy(t.as_slice()).into_owned()
}

/// The reader of these files is not to take the helper with it, whatever is in one.
fn guarded<T>(f: impl FnOnce() -> Result<T, Fail>) -> Result<T, Fail> {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|_| Err(Fail::new("the file is broken")))
}

fn failed(e: &exr::error::Error) -> Fail {
    Fail::new(format!("OpenEXR: {e}"))
}

/// The name of a channel without its colour, and which colour that is.
fn split(name: &str) -> (&str, Option<usize>) {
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

/// The set and the level a channel is of: `CryptoObject02` is the third of `CryptoObject`.
fn level(base: &str) -> Option<(&str, usize)> {
    let at = base.len().checked_sub(2)?;
    let (name, n) = (base.get(..at)?, base.get(at..)?);
    let digits = n.bytes().all(|b| b.is_ascii_digit());
    (digits && !name.is_empty()).then_some(())?;
    Some((name, n.parse().ok()?))
}

/// What the file says of its sets, by their keys.
fn told(h: &Header) -> HashMap<String, HashMap<String, String>> {
    let mut out: HashMap<String, HashMap<String, String>> = HashMap::new();
    let all = h.own_attributes.other.iter();
    for (key, value) in all.chain(&h.shared_attributes.other) {
        let AttributeValue::Text(value) = value else {
            continue;
        };
        let key = text(key);
        let mut parts = key.splitn(3, '/');
        if parts.next() == Some("cryptomatte")
            && let (Some(id), Some(what)) = (parts.next(), parts.next())
        {
            let own = out.entry(id.to_owned()).or_default();
            own.insert(what.to_owned(), text(value));
        }
    }
    out
}

fn sets(headers: &[Header]) -> Vec<Set> {
    let all: Vec<_> = headers.iter().map(told).collect();
    let mut out: Vec<Set> = Vec::new();
    for (i, h) in headers.iter().enumerate().filter(|(_, h)| !h.deep) {
        let part = h.own_attributes.layer_name.as_ref().map(text);
        let mut found: HashMap<String, Vec<Option<[usize; 4]>>> = HashMap::new();
        for (c, channel) in h.channels.list.iter().enumerate() {
            let name = text(&channel.name);
            let (base, Some(color)) = split(&name) else {
                continue;
            };
            // In a file of many parts the name of the part may be all there is.
            let base = match (base, &part) {
                ("", Some(p)) => p,
                _ => base,
            };
            let Some((name, n)) = level(base).filter(|(_, n)| *n < MOST_RANKS / 2) else {
                continue;
            };
            if channel.sample_type != SampleType::F32 || channel.sampling.area() != 1 {
                continue;
            }
            let own = found.entry(name.to_owned()).or_default();
            if own.len() <= n {
                own.resize(n + 1, None);
            }
            own[n].get_or_insert([usize::MAX; 4])[color] = c;
        }
        for (name, levels) in found {
            let own = all.iter().flat_map(HashMap::values);
            let mut own = own.filter(|m| m.get("name").is_some_and(|n| *n == name));
            let own = own.next();
            // Some renderers write the channels and say nothing about them.
            if own.is_none() && !name.to_ascii_lowercase().contains("crypto") {
                continue;
            }
            let whole = levels.iter().map_while(|l| *l);
            let pairs = whole.flat_map(|[r, g, b, a]| [[r, g], [b, a]]);
            let ranks: Vec<_> = pairs.filter(|p| !p.contains(&usize::MAX)).collect();
            if !ranks.is_empty() {
                out.push(Set {
                    name,
                    header: i,
                    ranks,
                    names: own.and_then(|m| m.get("manifest").cloned()),
                });
            }
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out.dedup_by(|a, b| a.name == b.name);
    out
}

/// The names in a manifest, by number.
fn names(manifest: Option<&str>) -> HashMap<u32, String> {
    let all: Option<HashMap<String, String>> = manifest.and_then(|m| serde_json::from_str(m).ok());
    let number = |n: &str| u32::from_str_radix(n, 16).ok();
    all.into_iter()
        .flatten()
        // A name is one line in the list of the chosen ones.
        .filter(|(name, _)| !name.is_empty() && !name.contains(['\n', '\r']))
        .filter_map(|(name, n)| Some((number(&n)?, name)))
        .collect()
}

/// The place of a part in the picture, whose window it may leave.
fn corner(h: &Header) -> [i64; 2] {
    let (at, window) = (
        h.own_attributes.layer_position,
        h.shared_attributes.display_window.position,
    );
    [
        i64::from(at.x()) - i64::from(window.x()),
        i64::from(at.y()) - i64::from(window.y()),
    ]
}

fn read(source: &Source, of: (u32, u64, String)) -> Result<Frame, Fail> {
    let reader = exr::block::read(source.reader(), false).map_err(|e| failed(&e))?;
    let mut all = sets(reader.headers());
    let sets = all.iter().map(|s| s.name.clone()).collect();
    let at = match of.2.as_str() {
        "" => 0,
        name => all.iter().position(|s| s.name == name).unwrap_or(all.len()),
    };
    if at >= all.len() {
        // The file is as good as any other: it only has nothing to choose from.
        return Ok(Frame {
            of,
            size: [0; 2],
            parts: Vec::new(),
            ranks: 0,
            names: HashMap::new(),
            sets,
        });
    }
    let set = all.swap_remove(at);
    let header = reader.headers()[set.header].clone();
    let window = header.shared_attributes.display_window.size;
    let size = [window.x(), window.y()];
    let ranks = set.ranks.len();
    let bytes = size[0]
        .checked_mul(size[1])
        .and_then(|n| n.checked_mul(ranks * size_of::<Part>()));
    if bytes.is_none_or(|b| b > MOST_BYTES) || size.contains(&0) || size.iter().any(|n| *n > 65_536)
    {
        return Err(Fail::new("the objects of the picture take too much memory"));
    }
    let mut parts = vec![[0.0f32; 2]; size[0] * size[1] * ranks];
    let [left, top] = corner(&header);
    // What each channel is: the rank, and the number or the cover.
    let mut role = vec![None; header.channels.list.len()];
    for (r, pair) in set.ranks.iter().enumerate() {
        for (i, c) in pair.iter().enumerate() {
            role[*c] = Some((r, i));
        }
    }
    let own = set.header;
    let mut chunks = reader
        .filter_chunks(false, |_, tile, block| {
            block.layer == own && tile.level_index.x() == 0 && tile.level_index.y() == 0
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
            break;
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
            let Some(Some((rank, which))) = role.get(line.location.channel).copied() else {
                continue;
            };
            let y = line.location.position.y() as i64 + top;
            if !(0..size[1] as i64).contains(&y) {
                continue;
            }
            let row = y as usize * size[0];
            let from = line.location.position.x() as i64 + left;
            let (samples, _) = line.value.as_chunks::<4>();
            for (x, v) in (from..).zip(samples) {
                if (0..size[0] as i64).contains(&x) {
                    let at = (row + x as usize) * ranks + rank;
                    parts[at][which] = f32::from_ne_bytes(*v);
                }
            }
        }
    }
    Ok(Frame {
        of,
        size,
        parts,
        ranks,
        names: names(set.names.as_deref()),
        sets,
    })
}

/// How much of a pixel that is, whatever the file has there.
fn cover(v: f32) -> f32 {
    if v > 0.0 { v.min(1.0) } else { 0.0 }
}

/// A colour for an object, always the same one: neither dark nor grey.
fn color(id: u32) -> [f32; 3] {
    let mut h = id.wrapping_mul(0x9e37_79b1);
    h ^= h >> 15;
    let part = |by: u32| (h >> by & 0x3ff) as f32 / 1023.0;
    let (hue, value, full) = (
        part(0) * 6.0,
        0.55 + 0.45 * part(10),
        0.55 + 0.45 * part(20),
    );
    [5.0, 3.0, 1.0].map(|n| {
        let k = (n + hue) % 6.0;
        value - value * full * k.min(4.0 - k).clamp(0.0, 1.0)
    })
}

impl Frame {
    fn pixel(&self, i: usize) -> &[Part] {
        &self.parts[i * self.ranks..][..self.ranks]
    }

    fn show(&self, wanted: &Wanted) -> Result<Shown, Fail> {
        if self.ranks == 0 {
            return Err(Fail::new("the file has no such objects"));
        }
        let [w, h] = self.size;
        let n = w * h;
        let mut ids = wanted.ids.clone();
        ids.sort_unstable();
        let chosen = |p: &Part| ids.binary_search(&p[0].to_bits()).is_ok();
        let (family, planes) = if wanted.colors {
            (Family::Gbr, 3)
        } else {
            (Family::Gray, 1)
        };
        let mut bytes = vec![0u8; n * planes * 2];
        for i in 0..n {
            let mut sum = [0.0f32; 3];
            for p in self.pixel(i) {
                let part = cover(p[1]);
                if !wanted.colors {
                    sum[0] += if chosen(p) { part } else { 0.0 };
                } else if p[0].to_bits() != 0 {
                    let k = if ids.is_empty() || chosen(p) {
                        1.0
                    } else {
                        FAINT
                    };
                    let [r, g, b] = color(p[0].to_bits());
                    for (s, c) in sum.iter_mut().zip([g, b, r]) {
                        *s += c * part * k;
                    }
                }
            }
            for (k, s) in sum[..planes].iter().enumerate() {
                let v = (s.min(1.0) * 65535.0).round() as u16;
                bytes[(k * n + i) * 2..][..2].copy_from_slice(&v.to_le_bytes());
            }
        }
        let plane = |k: usize| PlaneDesc {
            offset: (k * n * 2) as u64,
            stride: (w * 2) as u64,
            width: w as u32,
            height: h as u32,
        };
        let desc = FrameDesc {
            width: w as u32,
            height: h as u32,
            pix_fmt: if wanted.colors {
                "gbrp16le"
            } else {
                "gray16le"
            }
            .into(),
            family,
            bits: 16,
            alpha: false,
            chroma_shift: [0; 2],
            planes: (0..planes).map(plane).collect(),
            color: ColorDesc {
                range: code::RANGE_FULL,
                matrix: code::MATRIX_IDENTITY,
                ..ColorDesc::default()
            },
            index: self.of.1,
            time: 0.0,
            interlaced: false,
            top_field_first: false,
        };
        Ok(Shown { desc, bytes })
    }

    fn at(&self, at: [f64; 2]) -> Found {
        let inside = at.iter().all(|v| (0.0..1.0).contains(v)) && self.ranks > 0;
        let object = inside.then(|| {
            let [x, y] = [0, 1].map(|i| (at[i] * self.size[i] as f64) as usize);
            let all = self.pixel(y * self.size[0] + x).iter();
            let seen = all.filter(|p| p[0].to_bits() != 0 && cover(p[1]) > 0.0);
            let most = seen.max_by(|a, b| cover(a[1]).total_cmp(&cover(b[1])))?;
            let id = most[0].to_bits();
            Some(self.names.get(&id).cloned().unwrap_or_else(|| written(id)))
        });
        Found {
            sets: self.sets.clone(),
            object: object.flatten(),
        }
    }
}

impl Objects {
    fn frame(&mut self, source: &Source, of: (u32, u64, String)) -> Result<&Frame, Fail> {
        if self.kept.as_ref().is_none_or(|f| f.of != of) {
            // Not two of them at once.
            self.kept = None;
            self.kept = Some(guarded(|| read(source, of))?);
        }
        self.kept.as_ref().ok_or_else(|| Fail::new("no objects"))
    }

    pub fn show(
        &mut self,
        source: &Source,
        (file, frame): (u32, u64),
        wanted: &Wanted,
    ) -> Result<Shown, Fail> {
        self.frame(source, (file, frame, wanted.set.clone()))?
            .show(wanted)
    }

    pub fn at(
        &mut self,
        source: &Source,
        (file, frame): (u32, u64),
        set: &str,
        at: [f64; 2],
    ) -> Result<Found, Fail> {
        Ok(self.frame(source, (file, frame, set.to_owned()))?.at(at))
    }

    pub fn close(&mut self, file: u32) {
        self.kept.take_if(|f| f.of.0 == file);
    }
}

/// Which layer of a file is its picture, and in which part, if FFmpeg would not find it: it
/// takes the channels R, G and B of the first part, and some programs give every layer a name.
pub fn picture_layer(source: &Source) -> Option<(String, usize)> {
    let headers = guarded(|| {
        let r = exr::block::read(source.reader(), false).map_err(|e| failed(&e))?;
        Ok(r.into_meta_data().headers)
    })
    .ok()?;
    let mut all: Vec<(u32, usize, String)> = Vec::new();
    for (i, h) in headers.iter().enumerate().filter(|(_, h)| !h.deep) {
        let mut layers: HashMap<String, [bool; 3]> = HashMap::new();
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
