// SPDX-License-Identifier: GPL-3.0-only
//! An OpenEXR file with the finished picture and, beside it, every layer of the composition as it
//! is drawn alone: with its effects, masks, matte and place, over nothing.

use exr::prelude::{
    AnyChannel, AnyChannels, Encoding, FlatSamples, Image, Layer as Part, LayerAttributes,
    SmallVec, Text, WritableImage,
};
use mish_core::project::ItemKind;
use mish_core::{Comp, Id, Project};
use std::collections::BTreeSet;
use std::path::Path;

/// A layer by the name that it has in the file.
pub struct Named {
    pub id: Id,
    pub name: String,
}

/// The layers that show something of their own, the highest first, as they are switched on. One
/// that only changes what is below it is in the finished picture, and nowhere else.
pub fn named(c: &Comp) -> Vec<Named> {
    let any_solo = c.layers.values().any(|l| l.switches.solo);
    let (mut out, mut taken) = (Vec::new(), BTreeSet::new());
    for (id, l) in c.layers_in_order() {
        let seen = l.switches.visible && !l.switches.guide && (!any_solo || l.switches.solo);
        let draws = l.kind.is_visual() && !l.switches.adjustment;
        if !seen || !draws {
            continue;
        }
        let base = plain(&l.name);
        let mut name = base.clone();
        let mut n = 2;
        while !taken.insert(name.clone()) {
            name = format!("{base}_{n}");
            n += 1;
        }
        out.push(Named { id, name });
    }
    out
}

/// A dot would begin a layer inside the layer, and programs differ on what else a name may have
/// besides letters and digits.
fn plain(name: &str) -> String {
    let one = |c: char| if c.is_alphanumeric() { c } else { '_' };
    let s: String = name.trim().chars().take(60).map(one).collect();
    let s = s.trim_matches('_');
    match s.chars().next() {
        None => "layer".to_owned(),
        Some(c) if c.is_numeric() => format!("layer_{s}"),
        Some(_) => s.to_owned(),
    }
}

/// The project with nothing of `comp` but this layer.
pub fn alone(project: &Project, comp: Id, layer: Id) -> Project {
    let mut p = project.clone();
    if let Some(ItemKind::Comp(c)) = p.items.get_mut(&comp).map(|i| &mut i.kind) {
        for (id, l) in c.layers.iter_mut() {
            l.switches.solo = *id == layer;
        }
    }
    p
}

/// Red, green and blue, multiplied by alpha, and alpha of a picture, by the name of its layer. The
/// finished one has none.
pub type Picture = (String, Vec<f32>);

pub fn write(to: &Path, [w, h]: [u32; 2], pictures: Vec<Picture>) -> Result<(), exr::error::Error> {
    let size = (w as usize, h as usize);
    let mut all: SmallVec<[AnyChannel<FlatSamples>; 4]> = SmallVec::new();
    for (name, px) in pictures {
        if px.len() != size.0 * size.1 * 4 {
            return Err(exr::error::Error::Invalid("size of a layer".into()));
        }
        for (k, c) in ["R", "G", "B", "A"].into_iter().enumerate() {
            let full = if name.is_empty() {
                c.to_owned()
            } else {
                format!("{name}.{c}")
            };
            // UTF-8, as OpenEXR asks for.
            let full = Text::from_slice_unchecked(full.as_bytes());
            let values = px.iter().skip(k).step_by(4).copied().collect();
            all.push(AnyChannel::new(full, FlatSamples::F32(values)));
        }
    }
    let part = Part::new(
        size,
        LayerAttributes::default(),
        Encoding::SMALL_LOSSLESS,
        AnyChannels::sort(all),
    );
    Image::from_layer(part).write().to_file(to)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_that_other_programs_read() {
        assert_eq!(plain("Title 1"), "Title_1");
        assert_eq!(plain("clip.v02.mov"), "clip_v02_mov");
        assert_eq!(plain("Заголовок (1)"), "Заголовок__1");
        assert_eq!(plain("***"), "layer");
        assert_eq!(plain("3D"), "layer_3D");
    }
}
