// SPDX-License-Identifier: GPL-3.0-only
//! Clips and masks. A clip of plain outlines is the masks of a layer, which can be animated; one
//! with holes, and a mask of the file, is a layer whose opacity or brightness cuts another one.

use super::draft::{Carry, Draft, Part, Reader, Step};
use super::{MAX_CLIP_OUTLINES, What, group, paint};
use mish_core::layer::MatteMode;
use mish_core::value::BezierPath;
use mish_vector::geometry::to_beziers;
use mish_vector::kurbo::{Affine, Rect};

/// What a clip is for masks.
enum Said {
    /// Nothing is left of what it cuts.
    Nothing,
    /// The outlines of each of its clips.
    Outlines(Vec<Vec<BezierPath>>),
    /// Masks cannot say it.
    Shapes,
}

impl Reader<'_> {
    /// Cut `parts` by the clip of their group. `full` leads from the space of the clip to that
    /// of the parts, and the place of `carry` from there to the picture.
    pub fn clip(
        &mut self,
        parts: &mut Vec<Part>,
        clip: &usvg::ClipPath,
        full: Affine,
        carry: Carry,
        depth: usize,
        name: &str,
    ) {
        if parts.is_empty() {
            return;
        }
        let place = carry.place;
        let Some(said) = self.said(clip, full) else {
            self.note(What::Clip, name);
            return;
        };
        let mut sets = match said {
            Said::Nothing => return parts.clear(),
            Said::Outlines(sets) => sets,
            Said::Shapes => return self.stencil(parts, clip, full, carry, depth, name),
        };
        // Many programs clip the whole picture by its own frame. The composition does that.
        sets.retain(|set| !paint::covers(set, place, self.canvas));
        if sets.is_empty() {
            return;
        }
        let fits = parts.iter().all(|p| match p {
            Part::Run(_) => sets.iter().filter(|s| s.len() > 1).count() <= 1,
            Part::Own(d) => Reader::masks_say(d, &sets),
        });
        if !fits {
            return self.stencil(parts, clip, full, carry, depth, name);
        }
        self.cut(parts, sets, name);
    }

    /// Every part gets all of the outlines.
    fn cut(&mut self, parts: &mut [Part], sets: Vec<Vec<BezierPath>>, name: &str) {
        let points: usize = sets.iter().flatten().map(|c| c.vertices.len()).sum();
        if self.own_left == 0 || !self.spend(points.saturating_mul(parts.len())) {
            self.note(What::Clip, name);
            return;
        }
        for draft in self.own(parts, name) {
            draft.clips.extend(sets.iter().cloned());
        }
    }

    /// Cut `parts` by a rectangle of the space that `full` leads from.
    pub fn crop(
        &mut self,
        parts: &mut Vec<Part>,
        frame: Rect,
        full: Affine,
        place: Affine,
        name: &str,
    ) {
        let sets = vec![vec![paint::boxed(frame, full)]];
        if parts.is_empty() || paint::covers(&sets[0], place, self.canvas) {
            return;
        }
        let fits = parts.iter().all(|p| match p {
            Part::Run(_) => true,
            Part::Own(d) => Reader::masks_say(d, &sets),
        });
        if !fits && self.one(parts, Step::Clip, place, name).is_none() {
            self.note(What::Clip, name);
            return;
        }
        self.cut(parts, sets, name);
    }

    /// Cut `parts` by the shapes of a clip, drawn as a layer.
    fn stencil(
        &mut self,
        parts: &mut Vec<Part>,
        clip: &usvg::ClipPath,
        full: Affine,
        carry: Carry,
        depth: usize,
        name: &str,
    ) {
        if self.own_left < 2 || !self.spend(group::weight(clip.root())) {
            self.note(What::Clip, name);
            return;
        }
        let inner = Carry {
            by: full * paint::affine(clip.transform()),
            opacity: 1.0,
            place: carry.place,
        };
        let mut cut = self.group(clip.root(), inner, depth, "");
        if let Some(next) = clip.clip_path() {
            self.clip(&mut cut, next, full, carry, depth, name);
        }
        self.matte(parts, cut, MatteMode::Alpha, carry.place, What::Clip, name);
    }

    /// Cut `parts` by the mask of their group, as [`Reader::clip`] does by a clip.
    pub fn mask(
        &mut self,
        parts: &mut Vec<Part>,
        mask: &usvg::Mask,
        full: Affine,
        carry: Carry,
        depth: usize,
        name: &str,
    ) {
        if parts.is_empty() {
            return;
        }
        if self.own_left < 2 || !self.spend(group::weight(mask.root())) {
            self.note(What::Mask, name);
            return;
        }
        let inner = Carry {
            by: full,
            opacity: 1.0,
            place: carry.place,
        };
        let mut cut = self.group(mask.root(), inner, depth, "");
        let frame = paint::rect(mask.rect().to_rect());
        self.crop(&mut cut, frame, full, carry.place, name);
        if let Some(next) = mask.mask() {
            self.mask(&mut cut, next, full, carry, depth, name);
        }
        let mode = match mask.kind() {
            usvg::MaskType::Luminance => MatteMode::Luma,
            usvg::MaskType::Alpha => MatteMode::Alpha,
        };
        if mode == MatteMode::Luma
            && mask.color_interpolation() == usvg::ColorInterpolation::LinearRGB
        {
            self.note(What::Light, name);
        }
        self.matte(parts, cut, mode, carry.place, What::Mask, name);
    }

    /// Show `parts` where `cut` is opaque or bright. If that cannot be, `what` is noted.
    pub fn matte(
        &mut self,
        parts: &mut Vec<Part>,
        mut cut: Vec<Part>,
        mode: MatteMode,
        place: Affine,
        what: What,
        name: &str,
    ) {
        if cut.is_empty() {
            parts.clear();
            return;
        }
        let Some(cut) = self
            .one(&mut cut, Step::Matte, place, "")
            .map(|d| d.clone())
        else {
            self.note(what, name);
            return;
        };
        match self.one(parts, Step::Matte, place, name) {
            Some(draft) => draft.matte = Some(Box::new((cut, mode))),
            None => self.note(what, name),
        }
    }

    /// The outlines of a clip and of those that cut it. None if they are too many.
    fn said(&mut self, clip: &usvg::ClipPath, full: Affine) -> Option<Said> {
        let mut sets = Vec::new();
        let mut next = Some(clip);
        while let Some(c) = next {
            let mut outlines = Vec::new();
            let by = full * paint::affine(c.transform());
            if !self.outlines(c.root(), by, &mut outlines)? {
                return Some(Said::Shapes);
            }
            // A clip of nothing hides everything.
            if outlines.is_empty() {
                return Some(Said::Nothing);
            }
            sets.push(outlines);
            next = c.clip_path();
        }
        Some(Said::Outlines(sets))
    }

    /// The outlines that a clip is made of, moved by `by`. False if masks cannot say them, and
    /// None if they are too many to go through.
    fn outlines(&mut self, g: &usvg::Group, by: Affine, out: &mut Vec<BezierPath>) -> Option<bool> {
        let by = by * paint::affine(g.transform());
        if g.clip_path().is_some() || g.mask().is_some() {
            return Some(false);
        }
        for node in g.children() {
            if !self.spend(1) {
                return None;
            }
            match node {
                usvg::Node::Group(child) => {
                    if !self.outlines(child, by, out)? {
                        return Some(false);
                    }
                }
                usvg::Node::Path(p) if p.is_visible() => {
                    if !self.spend(p.data().len()) {
                        return None;
                    }
                    let own = to_beziers(&paint::path(p.data()));
                    let own: Vec<_> = own.into_iter().filter_map(paint::closed).collect();
                    // Where outlines of one figure lie in each other there may be a hole.
                    if out.len() + own.len() > MAX_CLIP_OUTLINES || paint::overlap(&own) {
                        return Some(false);
                    }
                    out.extend(own.iter().map(|c| paint::moved(c, by)));
                }
                usvg::Node::Path(_) => {}
                usvg::Node::Image(_) | usvg::Node::Text(_) => return Some(false),
            }
        }
        Some(true)
    }

    /// Cut a part by the inside of a path that `by` moves, or by the line along it.
    pub fn within(
        &mut self,
        draft: Draft,
        p: &usvg::Path,
        line: bool,
        carry: Carry,
        name: &str,
    ) -> Vec<Part> {
        let mut parts = vec![Part::Own(Box::new(draft))];
        if !line {
            let own = to_beziers(&paint::path(p.data()));
            let own: Vec<_> = own.into_iter().filter_map(paint::closed).collect();
            if own.is_empty() {
                return Vec::new();
            }
            if own.len() <= MAX_CLIP_OUTLINES && !paint::overlap(&own) {
                let set = own.iter().map(|c| paint::moved(c, carry.by)).collect();
                if let [Part::Own(d)] = parts.as_slice()
                    && Reader::masks_say(d, std::slice::from_ref(&set))
                {
                    self.cut(&mut parts, vec![set], name);
                    return parts;
                }
            }
        }
        let cut = self.stamp(p, line, carry);
        self.matte(
            &mut parts,
            cut.map(Part::Run).into_iter().collect(),
            MatteMode::Alpha,
            carry.place,
            What::Clip,
            name,
        );
        parts
    }
}
