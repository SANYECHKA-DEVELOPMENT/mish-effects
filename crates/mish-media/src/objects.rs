// SPDX-License-Identifier: GPL-3.0-only
//! Objects in a rendered picture, as Cryptomatte keeps them in OpenEXR files: every pixel says
//! which objects are in it and how much of it each covers. An object is known by a number made
//! from its name.

use serde::{Deserialize, Serialize};

/// More objects than that are not chosen at once.
const MOST: usize = 10_000;

/// What to show of a frame's objects.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Wanted {
    /// Which of the file's sets, by its name: objects, materials. The first one if it is empty.
    pub set: String,
    /// The chosen objects, in order.
    pub ids: Vec<u32>,
    /// Every object in a colour of its own, instead of how much the chosen ones cover.
    pub colors: bool,
}

/// What is at a place of the picture.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Found {
    /// The sets of the file, by name.
    pub sets: Vec<String>,
    /// The name of the object that covers most of the pixel, or its number as [`written`] has it
    /// where the file has no names.
    pub object: Option<String>,
}

/// The number of an object. The bits of an `f32`, and always of one that is a usual number.
pub fn id_of(name: &str) -> u32 {
    let h = murmur3(name.as_bytes());
    match h >> 23 & 0xff {
        0 | 0xff => h ^ 1 << 23,
        _ => h,
    }
}

/// An object without a name.
pub fn written(id: u32) -> String {
    format!("<{id:08x}>")
}

/// The objects of a list, one in a line, each once and in order.
pub fn ids_of(names: &str) -> Vec<u32> {
    let one = |line: &str| {
        let number = line.strip_prefix('<').and_then(|l| l.strip_suffix('>'));
        let number = number.filter(|n| n.len() == 8);
        number
            .and_then(|n| u32::from_str_radix(n, 16).ok())
            .unwrap_or_else(|| id_of(line))
    };
    let lines = names.lines().filter(|l| !l.is_empty());
    let mut all: Vec<u32> = lines.take(MOST).map(one).collect();
    all.sort_unstable();
    all.dedup();
    all
}

/// The list with this object added, or without it if it was there.
pub fn toggled(names: &str, object: &str) -> String {
    let own = ids_of(object);
    let kept: Vec<&str> = names
        .lines()
        .filter(|l| !l.is_empty() && ids_of(l) != own)
        .collect();
    let was = names.lines().filter(|l| !l.is_empty()).count();
    let mut out = kept.join("\n");
    if kept.len() == was {
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(object);
    }
    out
}

/// MurmurHash3 with 32 bits and the seed 0, which the format asks for.
fn murmur3(data: &[u8]) -> u32 {
    let mixed = |k: u32| {
        k.wrapping_mul(0xcc9e_2d51)
            .rotate_left(15)
            .wrapping_mul(0x1b87_3593)
    };
    let (blocks, rest) = data.as_chunks::<4>();
    let mut h = 0u32;
    for b in blocks {
        h ^= mixed(u32::from_le_bytes(*b));
        h = h.rotate_left(13).wrapping_mul(5).wrapping_add(0xe654_6b64);
    }
    if !rest.is_empty() {
        let k = rest.iter().rev().fold(0, |k, b| k << 8 | u32::from(*b));
        h ^= mixed(k);
    }
    h ^= data.len() as u32;
    h = (h ^ h >> 16).wrapping_mul(0x85eb_ca6b);
    h = (h ^ h >> 13).wrapping_mul(0xc2b2_ae35);
    h ^ h >> 16
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hash_is_the_usual_one() {
        // Published values of MurmurHash3_x86_32 with the seed 0.
        for (text, hash) in [
            ("", 0),
            ("a", 0x3c25_69b2),
            ("abc", 0xb3dd_93fa),
            ("test", 0xba6b_d213),
            ("Hello, world!", 0xc036_3e43),
            ("The quick brown fox jumps over the lazy dog", 0x2e4f_f723),
        ] {
            assert_eq!(murmur3(text.as_bytes()), hash, "{text}");
        }
        for i in 0..100_000 {
            assert!(f32::from_bits(id_of(&format!("object {i}"))).is_normal());
        }
    }

    #[test]
    fn objects_are_added_and_taken_away() {
        let one = toggled("", "Bunny");
        assert_eq!(one, "Bunny");
        let two = toggled(&one, "a, b");
        assert_eq!(two, "Bunny\na, b");
        assert_eq!(ids_of(&two).len(), 2);
        assert_eq!(toggled(&two, "Bunny"), "a, b");
        // By its number it is the same object.
        assert_eq!(toggled(&two, &written(id_of("Bunny"))), "a, b");
        assert_eq!(ids_of("\n\nBunny\nBunny\n"), [id_of("Bunny")]);
        assert_eq!(ids_of(&written(7)), [7]);
    }
}
