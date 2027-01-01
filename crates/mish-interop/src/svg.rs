// SPDX-License-Identifier: GPL-3.0-only
//! An SVG file as shape layers.
//!
//! The file is read by `usvg`: it resolves styles, units, `use` and the view box, and gives
//! every figure as a path with its paint. Here that tree becomes what a shape layer holds: a
//! group for a group, and for every figure a group with its paths, its stroke and its fill.
//!
//! A shape layer cannot cut a group of shapes by a path, and a group there is transparent part
//! by part, not as a whole. So what is clipped, what is transparent as a whole and what is
//! blended in another way gets a layer of its own, with the clip as its masks; the layers are
//! given in the order of the file and go into one composition. What has no counterpart at all
//! is left out and counted in [`Drawing::left_out`].

mod paint;
#[cfg(test)]
mod tests;

use imbl::Vector;
use mish_core::drawing::{Mask, MaskMode, Shape, ShapeKind};
use mish_core::layer::{BlendMode, props};
use mish_core::project::MAX_COMP_SIDE;
use mish_core::property::path as prop_path;
use mish_core::value::{BezierPath, Value};
use mish_core::{Command, CompSettings, Id, Layer, LayerKind, PropGroup, Property, Time};
use mish_vector::geometry::to_beziers;
use mish_vector::kurbo::{Affine, Rect};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};

/// A file larger than this is not read.
pub const MAX_BYTES: usize = 64 << 20;
/// A drawing with more shapes than this, groups and paints counted, is not carried over: no
/// timeline could show them.
pub const MAX_SHAPES: usize = 100_000;
/// About as many layers as a drawing becomes at most: once half as many things have one of
/// their own, the next ones get none, and what lies between them makes the other half.
pub const MAX_LAYERS: usize = 256;
/// Groups are kept as groups this deep; what is deeper is put straight into the last of them.
/// Shapes nest 32 deep at most (`mish_core::drawing::MAX_SHAPE_DEPTH`), and a figure takes
/// three levels of that.
const MAX_GROUPS: usize = 24;
/// Elements nested deeper than this are a broken file.
const MAX_XML_DEPTH: u32 = 128;
/// A clip of more outlines than this is not kept: each of them is a mask of the layer.
const MAX_CLIP_OUTLINES: usize = 64;
/// How many points of clips are gone through, and kept, in one drawing. Every use of a clip
/// counts again, so a small file can ask for any number of them.
const MAX_CLIP_POINTS: usize = 1_000_000;
/// More elements and texts than this are not read. usvg stops at a million elements, but only
/// once all of them are in memory.
const MAX_NODES: u32 = 2_000_000;

/// What an SVG file draws.
#[derive(Clone, Debug, PartialEq)]
pub struct Drawing {
    /// Its width and height in pixels.
    pub size: [f64; 2],
    /// The topmost first, as a composition has them. Their places are those of the picture:
    /// a layer that is not moved lies right.
    pub layers: Vec<Drawn>,
    /// What the file has and a shape layer cannot hold.
    pub left_out: Vec<LeftOut>,
    /// How many ids it takes in a project: one for its composition and one for each layer,
    /// shape and mask.
    pub ids: u64,
}

impl Drawing {
    /// What puts it into a project: a composition `comp` called `name` with its layers. It is
    /// as large as the drawing, white behind it as a browser shows it, and otherwise as `like`
    /// says. All of [`Drawing::ids`] have to be free from `comp` on.
    pub fn commands(
        &self,
        comp: Id,
        name: &str,
        parent: Option<Id>,
        like: &CompSettings,
    ) -> Vec<Command> {
        let side = |s: f64| (s.ceil() as u32).clamp(1, MAX_COMP_SIDE);
        let settings = CompSettings {
            width: side(self.size[0]),
            height: side(self.size[1]),
            pixel_aspect: [1, 1],
            background: [1.0; 3],
            ..like.clone()
        };
        let mut out = vec![Command::AddComp {
            id: comp,
            name: clean(name),
            parent,
            settings,
        }];
        let layers = self.layers.iter().enumerate();
        out.extend(layers.map(|(index, l)| Command::AddLayer {
            comp,
            id: after(comp, l.id),
            index,
            layer: Box::new(l.layer(Time::ZERO, like.duration, comp)),
        }));
        out
    }
}

/// One shape layer of a drawing.
#[derive(Clone, Debug, PartialEq)]
pub struct Drawn {
    /// This and the ids of its shapes and masks count from that of the composition.
    pub id: Id,
    pub name: String,
    /// From 0 to 1.
    pub opacity: f64,
    pub blend: BlendMode,
    pub shapes: Vector<Shape>,
    pub masks: Vector<Mask>,
    /// `shapes.<id>.<name>` and `masks.<id>.<name>`.
    pub props: PropGroup,
}

impl Drawn {
    /// The layer it is in the composition `comp`, shown from `in_point` to `out_point`.
    pub fn layer(&self, in_point: Time, out_point: Time, comp: Id) -> Layer {
        let mut l = Layer::new(self.name.clone(), LayerKind::Shape, in_point, out_point);
        l.blend_mode = self.blend;
        l.shapes = self.shapes.iter().map(|s| numbered(s, comp)).collect();
        l.masks = self.masks.clone();
        for m in &mut l.masks {
            m.id = after(comp, m.id);
        }
        for (mut path, p) in self.props.walk() {
            // `shapes.<id>.<name>`.
            if let Some(id) = path.get_mut(1)
                && let Ok(own) = id.parse()
            {
                *id = after(comp, Id(own)).0.to_string();
            }
            l.props.insert(&path, p.clone());
        }
        let opacity = Property::new(Value::Scalar(self.opacity * 100.0));
        l.props
            .insert(&prop_path(&[props::TRANSFORM, props::OPACITY]), opacity);
        l
    }
}

/// An id of a drawing in a project where its composition is `comp`.
fn after(comp: Id, own: Id) -> Id {
    Id(comp.0.saturating_add(own.0))
}

/// A shape and all in it with the ids they have there.
fn numbered(s: &Shape, comp: Id) -> Shape {
    let mut s = s.clone();
    s.id = after(comp, s.id);
    if let ShapeKind::Group { items } = &mut s.kind {
        *items = items.iter().map(|s| numbered(s, comp)).collect();
    }
    s
}

/// Something a file has that did not come over, or not exactly.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum What {
    /// Text is left out: only outlines are read.
    Text,
    /// A picture of pixels inside the file, or one it points to.
    Picture,
    /// A fill or a line painted with a pattern is left out.
    Pattern,
    /// A mask of brightness or transparency: what it hides is drawn whole.
    Mask,
    /// A filter, a blur or a shadow for one: drawn without it.
    Filter,
    /// A group that is transparent as a whole became several layers, which are transparent
    /// each for itself.
    GroupOpacity,
    /// A group blended as a whole became several layers, which are blended each for itself.
    GroupBlend,
    /// Something blended with its group only is blended with what is under the group, too.
    Isolation,
    /// A radial gradient whose middle is not where its colours begin: they begin in the middle.
    FocalPoint,
    /// A gradient that repeats or turns back goes on in its last colour.
    Spread,
    /// A radial gradient that is not round, on a line: it is round there.
    StretchedLine,
    /// Dashes of more than two lengths: the first dash and gap are repeated.
    Dashes,
    /// A clip with holes, or of outlines that take each other away: all of them together clip.
    ClipWithHoles,
    /// A clip that could not be kept: what it cuts is drawn whole.
    Clip,
}

/// How often something was left out, and where first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftOut {
    pub what: What,
    pub times: usize,
    /// The name of the first thing it was found at; empty if that has none.
    pub at: String,
}

/// Names for what has none in the file.
#[derive(Clone, Copy, Debug)]
pub struct Names<'a> {
    pub layer: &'a str,
    pub group: &'a str,
    pub shape: &'a str,
    pub path: &'a str,
    pub fill: &'a str,
    pub stroke: &'a str,
    pub clip: &'a str,
}

impl Default for Names<'_> {
    fn default() -> Self {
        Names {
            layer: "Shapes",
            group: "Group",
            shape: "Shape",
            path: "Path",
            fill: "Fill",
            stroke: "Stroke",
            clip: "Clip",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    #[error("the file is larger than {} MB", MAX_BYTES >> 20)]
    TooLarge,
    #[error("a packed SVG is not read: unpack it first")]
    Packed,
    #[error("not an SVG file: {0}")]
    NotSvg(String),
    #[error("the picture has no size")]
    NoSize,
    #[error("the picture is larger than {MAX_COMP_SIDE} pixels on a side")]
    TooWide,
    #[error("more than {MAX_SHAPES} shapes")]
    TooManyShapes,
    #[error("nothing in it can be drawn")]
    Empty,
}

/// Read an SVG file.
pub fn read(data: &[u8], names: &Names<'_>) -> Result<Drawing, Error> {
    if data.len() > MAX_BYTES {
        return Err(Error::TooLarge);
    }
    // usvg would unpack it without a limit to what comes out.
    if data.starts_with(&[0x1f, 0x8b]) {
        return Err(Error::Packed);
    }
    let options = usvg::Options {
        max_depth: MAX_XML_DEPTH,
        ..usvg::Options::default()
    };
    // Pictures are not carried over, so none is read, neither from the file nor from the disk:
    // a file from somebody else must not make the program open others.
    let pictures = AtomicUsize::new(0);
    let resolvers = usvg::Resolvers {
        image_href: usvg::ImageHrefResolver {
            resolve_data: Box::new(|_, _, _, _| {
                pictures.fetch_add(1, Ordering::Relaxed);
                None
            }),
            resolve_string: Box::new(|_, _, _| {
                pictures.fetch_add(1, Ordering::Relaxed);
                None
            }),
        },
        ..usvg::Resolvers::default()
    };
    let doc = parse(data)?;
    let tree = usvg::Tree::from_xmltree(&doc, &options, &resolvers).map_err(|e| match e {
        usvg::Error::InvalidSize => Error::NoSize,
        e => Error::NotSvg(e.to_string()),
    })?;
    let texts = texts(&doc);
    drop(doc);
    let size = [
        paint::wide(tree.size().width()),
        paint::wide(tree.size().height()),
    ];
    if !(size[0] > 0.0 && size[1] > 0.0) {
        return Err(Error::NoSize);
    }
    if size.iter().any(|s| *s > f64::from(MAX_COMP_SIDE)) {
        return Err(Error::TooWide);
    }
    let mut r = Reader {
        names,
        next: 1,
        shapes: 0,
        own_left: MAX_LAYERS / 2,
        clip_points: MAX_CLIP_POINTS,
        canvas: Rect::new(0.0, 0.0, size[0], size[1]),
        left_out: BTreeMap::new(),
        unnamed: 0,
    };
    for _ in 0..pictures.load(Ordering::Relaxed) {
        r.note(What::Picture, "");
    }
    for name in texts {
        r.note(What::Text, &name);
    }
    let mut parts = r.group(tree.root(), Carry::default(), 0, "");
    // The picture is by itself: nothing in it blends with the page it is on.
    r.isolate(&mut parts, None);
    if r.shapes > MAX_SHAPES {
        return Err(Error::TooManyShapes);
    }
    if parts.is_empty() {
        return Err(Error::Empty);
    }
    let several = parts.len() > 1;
    let mut layers = Vec::with_capacity(parts.len());
    for (i, part) in parts.into_iter().enumerate() {
        let draft = match part {
            Part::Run(run) => Draft::of(run, ""),
            Part::Own(draft) => draft,
        };
        layers.push(r.drawn(draft, several.then_some(i + 1)));
    }
    // The last of the file is the topmost.
    layers.reverse();
    let all = layers.iter().flat_map(|l| l.props.walk());
    if all.into_iter().any(|(_, p)| !p.value.is_valid()) {
        return Err(Error::NotSvg("a number in it is too large".to_owned()));
    }
    let ids = r.next;
    let left_out = r.left_out.into_iter();
    let left_out = left_out.map(|(what, (times, at))| LeftOut { what, times, at });
    Ok(Drawing {
        size,
        layers,
        left_out: left_out.collect(),
        ids,
    })
}

/// Shapes in the order of the file, the lowest first, with their properties.
#[derive(Default)]
struct Run {
    shapes: Vec<Shape>,
    props: Vec<(Id, &'static str, Property)>,
    /// How many fills and strokes are among them.
    brushes: usize,
}

impl Run {
    fn append(&mut self, mut other: Run) {
        self.shapes.append(&mut other.shapes);
        self.props.append(&mut other.props);
        self.brushes += other.brushes;
    }
}

/// What needs a layer of its own.
struct Draft {
    run: Run,
    /// Each is the outlines of one clip, which clip together; the clips cut one another.
    clips: Vec<Vec<BezierPath>>,
    opacity: f64,
    blend: BlendMode,
    /// It is known that it blends with more than it should.
    leaks: bool,
    name: String,
}

impl Draft {
    fn of(run: Run, name: &str) -> Draft {
        Draft {
            run,
            clips: Vec::new(),
            opacity: 1.0,
            blend: BlendMode::Normal,
            leaks: false,
            name: name.to_owned(),
        }
    }
}

enum Part {
    Run(Run),
    Own(Draft),
}

/// What groups that were not kept as groups leave to the figures in them.
#[derive(Clone, Copy)]
struct Carry {
    by: Affine,
    opacity: f64,
    /// From the group that was kept last to the picture.
    place: Affine,
}

impl Default for Carry {
    fn default() -> Self {
        Carry {
            by: Affine::IDENTITY,
            opacity: 1.0,
            place: Affine::IDENTITY,
        }
    }
}

struct Reader<'a> {
    names: &'a Names<'a>,
    next: u64,
    /// Shapes made so far, of every kind.
    shapes: usize,
    /// How many more things may get a layer of their own.
    own_left: usize,
    /// How many more points of clips may be gone through.
    clip_points: usize,
    canvas: Rect,
    left_out: BTreeMap<What, (usize, String)>,
    /// Figures without a name so far.
    unnamed: usize,
}

impl Reader<'_> {
    fn id(&mut self) -> Id {
        self.next += 1;
        Id(self.next - 1)
    }

    fn note(&mut self, what: What, at: &str) {
        let entry = self.left_out.entry(what).or_insert_with(|| (0, clean(at)));
        entry.0 += 1;
    }

    /// A shape of `kind` with `values` in place of those a new one has.
    fn shape(
        &mut self,
        run: &mut Run,
        name: &str,
        kind: ShapeKind,
        values: &[(&'static str, Value)],
    ) -> Shape {
        let id = self.id();
        self.shapes += 1;
        for (n, mut p) in kind.defaults() {
            if let Some((_, v)) = values.iter().find(|(k, _)| *k == n) {
                p.value = v.clone();
            }
            run.props.push((id, n, p));
        }
        Shape::new(id, clean(name), kind)
    }

    /// A group around `inside`, which is in the order of the file.
    fn wrap(&mut self, run: &mut Run, name: &str, by: Affine, opacity: f64) {
        let mut inside = std::mem::take(&mut run.shapes);
        // A shape layer has the topmost first.
        inside.reverse();
        let kind = ShapeKind::Group {
            items: inside.into_iter().collect(),
        };
        let mut values = paint::placed(by);
        values.push((props::OPACITY, Value::Scalar(opacity * 100.0)));
        let group = self.shape(run, name, kind, &values);
        run.shapes.push(group);
    }

    /// What a group draws, in the space that `carry` leads to. Several parts if something in
    /// it needs a layer of its own. `given` is the name of a group around it that holds
    /// nothing else.
    fn group(&mut self, g: &usvg::Group, carry: Carry, depth: usize, given: &str) -> Vec<Part> {
        let full = carry.by * paint::affine(g.transform());
        // Pressed flat, it draws nothing. Nor is there any use in going on past the limit.
        if !paint::turns_back(full) || self.shapes > MAX_SHAPES {
            return Vec::new();
        }
        let at = name_of(g);
        if g.mask().is_some() {
            self.note(What::Mask, at);
        }
        if !g.filters().is_empty() {
            self.note(What::Filter, at);
            // Some filters do not look at what they are on: they put something else in its
            // place. Without them there would be a box where nobody has ever seen one.
            if !g.filters().iter().all(|f| takes_what_it_is_on(f)) {
                return Vec::new();
            }
        }
        let kids = g.children();
        let named = !g.id().is_empty();
        // A figure alone in a group takes its name and its place: one group, not two.
        let lone = lone(g);
        let title = if named { g.id() } else { given };
        let keep =
            depth < MAX_GROUPS && !lone && (named || (kids.len() > 1 && full != Affine::IDENTITY));
        let opacity = paint::part(g.opacity());
        // One fill or stroke is as transparent as its group; more of them are not, where they
        // lie over each other, and only a layer is transparent as a whole.
        let whole = opacity < 1.0 && brushes(g, 2) > 1 && self.own_left > 0;
        let inner = Carry {
            by: if keep { Affine::IDENTITY } else { full },
            opacity: match (whole, keep) {
                (true, _) => 1.0,
                (false, true) => 1.0,
                (false, false) => carry.opacity * opacity,
            },
            place: if keep {
                carry.place * full
            } else {
                carry.place
            },
        };
        let mut parts: Vec<Part> = Vec::new();
        let push = |parts: &mut Vec<Part>, part: Part| match (parts.last_mut(), part) {
            (Some(Part::Run(a)), Part::Run(b)) => a.append(b),
            (_, part) => parts.push(part),
        };
        for node in kids {
            if self.shapes > MAX_SHAPES {
                break;
            }
            match node {
                usvg::Node::Group(child) => {
                    let given = if lone { title } else { "" };
                    for part in self.group(child, inner, depth + usize::from(keep), given) {
                        push(&mut parts, part);
                    }
                }
                usvg::Node::Path(p) => {
                    let name = if lone { title } else { p.id() };
                    if let Some(run) = self.figure(p, inner, name) {
                        push(&mut parts, Part::Run(run));
                    }
                }
                // No picture and no font is ever read, so neither is in the tree: they were
                // counted when the file was read.
                usvg::Node::Image(_) | usvg::Node::Text(_) => {}
            }
        }
        if keep {
            let name = if named { g.id() } else { self.names.group };
            let own = if whole { 1.0 } else { carry.opacity * opacity };
            for part in &mut parts {
                match part {
                    Part::Run(run) => self.wrap(run, name, full, own),
                    Part::Own(draft) => {
                        self.wrap(&mut draft.run, name, full, own);
                        for path in draft.clips.iter_mut().flatten() {
                            *path = paint::moved(path, full);
                        }
                    }
                }
            }
        }
        if parts.is_empty() {
            return parts;
        }
        if g.should_isolate() {
            self.isolate(&mut parts, Some(at));
        }
        if whole {
            if parts.len() > 1 {
                self.note(What::GroupOpacity, at);
            }
            for draft in self.own(&mut parts, at) {
                draft.opacity *= opacity;
            }
        } else if opacity < 1.0 && brushes(g, 2) > 1 {
            // No layer left for it: its parts are transparent each for itself.
            self.note(What::GroupOpacity, at);
        }
        if g.blend_mode() != usvg::BlendMode::Normal {
            let mode = paint::blend(g.blend_mode());
            if self.own_left == 0 || parts.len() > 1 {
                self.note(What::GroupBlend, at);
            }
            if self.own_left > 0 {
                for draft in self.own(&mut parts, at) {
                    draft.blend = mode;
                }
            }
        }
        if let Some(clip) = g.clip_path() {
            self.clip(&mut parts, clip, full, carry.place, at);
        }
        parts
    }

    /// What `parts` are blended with ends at their group, or with the picture if they are all
    /// of it. The lowest has nothing under it there, so it is as it is. The others would need
    /// the group as a picture of its own; `at` is its name.
    fn isolate(&mut self, parts: &mut [Part], at: Option<&str>) {
        for (i, part) in parts.iter_mut().enumerate() {
            let Part::Own(draft) = part else { continue };
            if draft.blend == BlendMode::Normal {
                continue;
            }
            if i == 0 {
                draft.blend = BlendMode::Normal;
            } else if let Some(at) = at
                && !draft.leaks
            {
                draft.leaks = true;
                self.note(
                    What::Isolation,
                    if at.is_empty() { &draft.name } else { at },
                );
            }
        }
    }

    /// Every part as one with a layer of its own.
    fn own<'p>(&mut self, parts: &'p mut [Part], name: &str) -> Vec<&'p mut Draft> {
        let mut out = Vec::with_capacity(parts.len());
        for part in parts {
            if let Part::Run(run) = part {
                self.own_left = self.own_left.saturating_sub(1);
                *part = Part::Own(Draft::of(std::mem::take(run), name));
            }
            if let Part::Own(draft) = part {
                if draft.name.is_empty() {
                    draft.name = name.to_owned();
                }
                out.push(draft);
            }
        }
        out
    }

    /// Cut `parts` by the clip of their group. `full` leads from the space of the clip to that
    /// of the parts, and `place` from there to the picture.
    fn clip(
        &mut self,
        parts: &mut Vec<Part>,
        clip: &usvg::ClipPath,
        full: Affine,
        place: Affine,
        name: &str,
    ) {
        let mut sets = Vec::new();
        let mut next = Some(clip);
        while let Some(c) = next {
            let mut outlines = Vec::new();
            let by = full * paint::affine(c.transform());
            if !self.outlines(c.root(), by, name, &mut outlines) {
                self.note(What::Clip, name);
                return;
            }
            // A clip of nothing hides everything.
            if outlines.is_empty() {
                parts.clear();
                return;
            }
            sets.push(outlines);
            next = c.clip_path();
        }
        // Many programs clip the whole picture by its own frame. The composition does that.
        sets.retain(|set| !paint::covers(set, place, self.canvas));
        if sets.is_empty() {
            return;
        }
        // Every part gets all of them.
        let points: usize = sets.iter().flatten().map(|c| c.vertices.len()).sum();
        if self.own_left == 0 || !self.spend(points.saturating_mul(parts.len())) {
            self.note(What::Clip, name);
            return;
        }
        for draft in self.own(parts, name) {
            draft.clips.extend(sets.iter().cloned());
        }
    }

    /// Whether `points` more points of clips may be gone through.
    fn spend(&mut self, points: usize) -> bool {
        let left = self.clip_points.checked_sub(points);
        self.clip_points = left.unwrap_or(0);
        left.is_some()
    }

    /// The outlines that a clip is made of, moved by `by`. False if they are too many to keep.
    fn outlines(
        &mut self,
        g: &usvg::Group,
        by: Affine,
        at: &str,
        out: &mut Vec<BezierPath>,
    ) -> bool {
        let by = by * paint::affine(g.transform());
        if g.clip_path().is_some() {
            self.note(What::Clip, at);
        }
        for node in g.children() {
            if !self.spend(1) {
                return false;
            }
            match node {
                usvg::Node::Group(child) => {
                    if !self.outlines(child, by, at, out) {
                        return false;
                    }
                }
                usvg::Node::Path(p) if p.is_visible() => {
                    if !self.spend(p.data().len()) {
                        return false;
                    }
                    let own = to_beziers(&paint::path(p.data()));
                    let own: Vec<_> = own.into_iter().filter_map(paint::closed).collect();
                    if out.len() + own.len() > MAX_CLIP_OUTLINES {
                        return false;
                    }
                    if paint::overlap(&own) {
                        self.note(What::ClipWithHoles, at);
                    }
                    out.extend(own.iter().map(|c| paint::moved(c, by)));
                }
                usvg::Node::Path(_) | usvg::Node::Image(_) | usvg::Node::Text(_) => {}
            }
        }
        true
    }

    /// A figure as a group with its paths, its stroke and its fill.
    fn figure(&mut self, p: &usvg::Path, carry: Carry, name: &str) -> Option<Run> {
        if !p.is_visible() {
            return None;
        }
        let outlines = to_beziers(&paint::path(p.data()));
        if outlines.is_empty() {
            return None;
        }
        let fill = p.fill().and_then(|f| {
            let opacity = paint::part(f.opacity());
            paint::painted(self, f.paint(), opacity, p.id(), false)
        });
        let stroke = p.stroke().and_then(|s| {
            let opacity = paint::part(s.opacity());
            paint::painted(self, s.paint(), opacity, p.id(), true)
                .map(|painted| (painted, paint::line(self, s, p.id())))
        });
        if fill.is_none() && stroke.is_none() {
            return None;
        }
        let name = if name.is_empty() {
            self.unnamed += 1;
            format!("{} {}", self.names.shape, self.unnamed)
        } else {
            name.to_owned()
        };
        let mut run = Run::default();
        let names = self.names;
        let paths = |r: &mut Reader<'_>, run: &mut Run, by: Option<Affine>| -> Vec<Shape> {
            let one = |c: &BezierPath| {
                let c = by.map_or_else(|| c.clone(), |by| paint::moved(c, by));
                [(props::PATH, Value::Path(c))]
            };
            let made = outlines
                .iter()
                .map(|c| r.shape(run, names.path, ShapeKind::Path, &one(c)));
            made.collect()
        };
        let brush = |r: &mut Reader<'_>, run: &mut Run, name: &str, kind, values: &[_]| {
            run.brushes += 1;
            r.shape(run, name, kind, values)
        };
        let fill_kind = |f: &paint::Painted| ShapeKind::Fill {
            paint: f.kind,
            rule: match p.fill().map(usvg::Fill::rule) {
                Some(usvg::FillRule::EvenOdd) => mish_core::drawing::FillRule::EvenOdd,
                _ => mish_core::drawing::FillRule::NonZero,
            },
        };
        let fill_first = p.paint_order() == usvg::PaintOrder::FillAndStroke;
        let mut place = carry.by;
        // From the top: the paths, and below them what paints them.
        let mut items: Vec<Shape> = Vec::new();
        match (&fill, &stroke) {
            // A gradient that is round only in a space of its own: the paths go there with
            // it. A stroke would be pulled out of shape there, so it has the paths once more.
            (Some(f), Some((s, line))) if f.stretch.is_some() => {
                let by = f.stretch.unwrap_or_default();
                let mut inner = Run::default();
                let mut in_it = paths(self, &mut inner, Some(by.inverse()));
                in_it.push(brush(self, &mut inner, names.fill, fill_kind(f), &f.values));
                inner.shapes = in_it.into_iter().rev().collect();
                self.wrap(&mut inner, names.fill, by, 1.0);
                let mut outer = Run::default();
                let mut in_it = paths(self, &mut outer, None);
                let kind = line.kind(s.kind);
                let values = [s.values.clone(), line.values.clone()].concat();
                in_it.push(brush(self, &mut outer, names.stroke, kind, &values));
                outer.shapes = in_it.into_iter().rev().collect();
                self.wrap(&mut outer, names.stroke, Affine::IDENTITY, 1.0);
                let (top, bottom) = if fill_first {
                    (outer, inner)
                } else {
                    (inner, outer)
                };
                for part in [top, bottom] {
                    items.extend(part.shapes.iter().cloned());
                    run.append(Run {
                        shapes: Vec::new(),
                        ..part
                    });
                }
            }
            _ => {
                let stretch = fill.as_ref().and_then(|f| f.stretch);
                if let Some(by) = stretch {
                    place = carry.by * by;
                }
                items = paths(self, &mut run, stretch.map(|by| by.inverse()));
                let fill = fill
                    .as_ref()
                    .map(|f| brush(self, &mut run, names.fill, fill_kind(f), &f.values));
                let stroke = stroke.as_ref().map(|(s, line)| {
                    let values = [s.values.clone(), line.values.clone()].concat();
                    brush(self, &mut run, names.stroke, line.kind(s.kind), &values)
                });
                // The one that is drawn last is the upper one.
                let (upper, lower) = if fill_first {
                    (stroke, fill)
                } else {
                    (fill, stroke)
                };
                items.extend(upper);
                items.extend(lower);
            }
        }
        // `wrap` takes the order of the file.
        items.reverse();
        run.shapes = items;
        self.wrap(&mut run, &name, place, carry.opacity);
        Some(run)
    }

    /// A layer of the drawing: the shapes as a list from the top, the clips as masks.
    fn drawn(&mut self, draft: Draft, number: Option<usize>) -> Drawn {
        let id = self.id();
        let mut props = PropGroup::default();
        for (shape, name, p) in draft.run.props {
            props.insert(&Shape::prop(shape, name), p);
        }
        let mut masks = Vector::new();
        // Masks join one after another: several outlines can be added together only before
        // anything is cut from them. So one clip of several outlines comes first; a second
        // such clip cannot be said with masks.
        let mut clips = draft.clips;
        clips.sort_by_key(|set| std::cmp::Reverse(set.len()));
        for (i, set) in clips.into_iter().enumerate() {
            if i > 0 && set.len() > 1 {
                self.note(What::Clip, &draft.name);
                continue;
            }
            for path in set {
                let mask = self.id();
                let n = masks.len() + 1;
                let mut m = Mask::new(mask, format!("{} {n}", self.names.clip));
                if i > 0 {
                    m.mode = MaskMode::Intersect;
                }
                for (path, p) in Mask::props(path).walk() {
                    let name = path.last().map_or("", String::as_str);
                    props.insert(&Mask::prop(mask, name), p.clone());
                }
                masks.push_back(m);
            }
        }
        let name = match (draft.name.is_empty(), number) {
            (false, _) => clean(&draft.name),
            (true, Some(n)) => format!("{} {n}", clean(self.names.layer)),
            (true, None) => clean(self.names.layer),
        };
        Drawn {
            id,
            name,
            opacity: draft.opacity.clamp(0.0, 1.0),
            blend: draft.blend,
            shapes: draft.run.shapes.into_iter().rev().collect(),
            masks,
            props,
        }
    }
}

/// Whether anything in a filter is made of what the filter is on.
fn takes_what_it_is_on(f: &usvg::filter::Filter) -> bool {
    use usvg::filtra_types::Input;
    let own = |i: &Input| matches!(i, Input::SourceGraphic | Input::SourceAlpha);
    f.nodes().iter().any(|n| n.inputs.iter().any(own))
}

/// The name of a group, or of the one thing in it if that has one: an element that is clipped
/// or transparent comes in a group without a name.
fn name_of(g: &usvg::Group) -> &str {
    match g.children() {
        _ if !g.id().is_empty() => g.id(),
        [usvg::Node::Group(c)] => name_of(c),
        [usvg::Node::Path(p)] => p.id(),
        _ => "",
    }
}

/// Whether a group holds one figure and nothing else, maybe in groups that do the same, and
/// neither it nor they have a name or anything but a place and a transparency.
fn lone(g: &usvg::Group) -> bool {
    match g.children() {
        [usvg::Node::Path(p)] => p.id().is_empty(),
        [usvg::Node::Group(c)] => {
            let plain = c.clip_path().is_none()
                && c.mask().is_none()
                && c.filters().is_empty()
                && c.blend_mode() == usvg::BlendMode::Normal;
            c.id().is_empty() && plain && lone(c)
        }
        _ => false,
    }
}

/// The file as XML, with limits to what a small one can grow to.
fn parse(data: &[u8]) -> Result<usvg::roxmltree::Document<'_>, Error> {
    let text = std::str::from_utf8(data).map_err(|e| Error::NotSvg(e.to_string()))?;
    // Illustrator names its namespaces by entities, so they have to be read. Each is put in
    // wherever it is named, and one made of others would grow with every step.
    let mut longest = 0;
    for entity in text.split("<!ENTITY").skip(1) {
        let odd = || Error::NotSvg("an entity in it is not a plain text".to_owned());
        let quote = entity.find(['"', '\'']).ok_or_else(odd)?;
        let (mark, value) = entity[quote..].split_at(1);
        let value = &value[..value.find(mark).ok_or_else(odd)?];
        if value.contains('&') {
            return Err(odd());
        }
        longest = longest.max(value.len());
    }
    let uses = text.bytes().filter(|b| *b == b'&').count();
    if longest.saturating_mul(uses) > MAX_BYTES {
        return Err(Error::TooLarge);
    }
    let options = usvg::roxmltree::ParsingOptions {
        allow_dtd: true,
        nodes_limit: MAX_NODES,
        ..usvg::roxmltree::ParsingOptions::default()
    };
    usvg::roxmltree::Document::parse_with_options(text, options)
        .map_err(|e| Error::NotSvg(e.to_string()))
}

/// The names of the texts in a file, empty for one without. No font is read, so a text is
/// not in the tree that usvg gives, and only the file says that it was there.
fn texts(doc: &usvg::roxmltree::Document<'_>) -> Vec<String> {
    let all = doc.descendants().filter(|n| {
        // usvg takes what has no namespace for SVG: so it is when copied from a page.
        let space = n.tag_name().namespace();
        let svg = space.is_none_or(|s| s == "http://www.w3.org/2000/svg");
        n.is_element() && svg && n.tag_name().name() == "text"
    });
    all.map(|n| n.attribute("id").unwrap_or("").to_owned())
        .collect()
}

/// How many fills and strokes a group draws with, counted up to `enough`.
fn brushes(g: &usvg::Group, enough: usize) -> usize {
    let mut n = 0;
    for node in g.children() {
        n += match node {
            usvg::Node::Group(child) => brushes(child, enough - n),
            usvg::Node::Path(p) if p.is_visible() => {
                usize::from(p.fill().is_some()) + usize::from(p.stroke().is_some())
            }
            _ => 0,
        };
        if n >= enough {
            break;
        }
    }
    n
}

/// A name the project takes: without what cannot be shown, and not endless.
fn clean(name: &str) -> String {
    let kept = name.chars().filter(|c| !c.is_control());
    kept.take(200).collect::<String>().trim().to_owned()
}
