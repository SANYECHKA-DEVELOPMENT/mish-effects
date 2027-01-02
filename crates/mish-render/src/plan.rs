// SPDX-License-Identifier: GPL-3.0-only
//! The render graph: what to draw for one frame, built on the CPU from the model.
//!
//! A [`CompPlan`] is a list of [`LayerPlan`]s, bottom layer first. Every node carries a key:
//! a hash of everything that decides its pixels, its inputs' keys included. Equal keys mean
//! equal pixels, which is what the cache and the "edit the top layer, reuse the rest" rule
//! rely on. Building a plan touches no GPU, so it is tested without one.

use crate::blend::{BlendMode, BlendParams};
use crate::effects::{self, Chain, EffectsPlan, MapPlan, Moments, Space, Step};
use crate::heard::Heard;
use crate::vector::{self, MaskPlan, Place, ShapePlan};
use crate::window::{LARGEST, Piece, Window};
use mish_anim::eval::value_at;
use mish_anim::time::{is_active, layer_time, source_seconds};
use mish_anim::transform::{Mat4, transform_at, world_matrix};
use mish_color::Conversion;
use mish_core::effect::Effect;
use mish_core::layer::{LayerKind, MatteMode, props};
use mish_core::project::{AlphaMode, BitDepth, FieldMode, Footage, ItemKind};
use mish_core::property::PropNode;
use mish_core::time::FLICKS_PER_SECOND;
use mish_core::value::Value;
use mish_core::{Comp, FrameRate, Id, Layer, Project, Time};
use mish_expr::Evaluator;
use mish_media::objects::{Wanted, ids_of};
use mish_vector::kurbo::{Affine as Map, Point, Rect};
use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// The space that letters with colours of their own are in.
const PICTURES: &str = "sRGB Encoded Rec.709 (sRGB)";
/// Largest number of motion blur samples (the shader's array size).
pub const MAX_SAMPLES: usize = 128;
/// A layer reads its source for at most so many samples of all pixels of the frame, unless
/// the composition asks for more: a graphics card that takes seconds is reset by the system.
const MOST_READ: f64 = (1u64 << 30) as f64;
/// Times at which it is looked how far a layer moves while the shutter is open.
const PROBES: usize = 9;
/// Layers whose movement is looked at in a frame. What is beyond counts as standing still.
const MAX_PROBED: usize = 20_000;
/// A nested composition is drawn at most this many times while the shutter is open.
const MAX_MOMENTS: usize = 16;
/// The picture of a layer for the effect of another may always have so many pixels a side.
const LEAST_MAP: f64 = 256.0;
/// How far, in render pixels, a layer and what is in it both move between those times.
const MOMENT_STEP: f64 = 2.0;
/// Nesting deeper than this is refused (validation forbids cycles; this bounds the work).
pub const MAX_DEPTH: usize = 64;
/// A frame of more layers than this is refused. Collapsed compositions in each other can
/// multiply to more than any machine would ever draw.
pub const MAX_LAYERS: usize = 100_000;

/// How the working space treats color.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum WorkingColor {
    /// No color management. With `linear`, colors are linearized from sRGB on the way in
    /// and encoded back on the way out, so blending happens in linear light.
    Unmanaged { linear: bool },
    /// OCIO: `space` of `config` is the working space; footage converts into it.
    Managed { config: String, space: String },
}

impl WorkingColor {
    pub fn of(project: &Project) -> WorkingColor {
        match &project.settings.working_space {
            Some(space) => WorkingColor::Managed {
                config: mish_color::ACES_2_0.to_owned(),
                space: space.clone(),
            },
            None => WorkingColor::Unmanaged {
                linear: project.settings.linear_blending,
            },
        }
    }
}

/// Quality settings of one render.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderSettings {
    /// Render at 1/`downsample` of the composition size (preview resolution). At least 1.
    pub downsample: u32,
    /// Honor motion blur (draft previews turn it off).
    pub motion_blur: bool,
    /// Draw guide layers (the viewer does, exports do not).
    pub guides: bool,
    /// Leave the composition's background out, so its alpha shows (the viewer's
    /// transparency grid and alpha channel).
    pub transparent: bool,
    /// Render only this part of the composition: left, top, width and height in
    /// composition pixels. The frame is then the size of [`region_pixels`].
    pub region: Option<[u32; 4]>,
    /// Compositions with a longer side than this are drawn in parts. Anything but
    /// [`LARGEST`] is for tests.
    pub largest: u32,
}

/// The render pixels a region of a composition covers at 1/`downsample`: left, top, width
/// and height. They lie on the grid of the whole frame, so they are the same pixels. A
/// region that misses the composition gives the whole frame.
pub fn region_pixels(size: [u32; 2], region: Option<[u32; 4]>, downsample: u32) -> [u32; 4] {
    let d = downsample.max(1);
    let whole = [0, 0, size[0].div_ceil(d).max(1), size[1].div_ceil(d).max(1)];
    let Some([x, y, w, h]) = region else {
        return whole;
    };
    let (right, bottom) = (
        x.saturating_add(w).min(size[0]),
        y.saturating_add(h).min(size[1]),
    );
    if x >= right || y >= bottom {
        return whole;
    }
    let (x0, y0) = (x / d, y / d);
    [x0, y0, right.div_ceil(d) - x0, bottom.div_ceil(d) - y0]
}

impl Default for RenderSettings {
    fn default() -> RenderSettings {
        RenderSettings {
            downsample: 1,
            motion_blur: true,
            guides: false,
            transparent: false,
            region: None,
            largest: LARGEST,
        }
    }
}

fn text_prop(layer: &Layer, name: &str, tau: Time) -> Option<mish_core::value::Value> {
    layer
        .props
        .get(&mish_core::property::path(&[props::TEXT, name]))
        .map(|p| mish_anim::eval::value_at(p, tau))
}

/// A Text property of a layer at layer time `tau`, the default one if it is not stored.
pub(crate) fn text_value(layer: &Layer, name: &str, tau: Time) -> Option<mish_core::value::Value> {
    text_prop(layer, name, tau).or_else(|| mish_core::layer::text_default(name))
}

/// How a text layer is set at layer time `tau`, from its Text properties; a property it
/// lacks takes the default a new text layer gets.
pub fn text_style(layer: &Layer, tau: Time) -> mish_text::Style {
    let num = |n: &str| match text_value(layer, n, tau) {
        Some(mish_core::value::Value::Scalar(v)) => v,
        _ => 0.0,
    };
    let justify = match text_prop(layer, props::JUSTIFY, tau) {
        Some(mish_core::value::Value::Enum(j)) => j,
        _ => 0,
    };
    let font = match text_prop(layer, props::FONT, tau) {
        Some(mish_core::value::Value::Text(f)) => f,
        _ => mish_text::DEFAULT_FONT.to_owned(),
    };
    let pair = |n: &str| match text_prop(layer, n, tau) {
        Some(mish_core::value::Value::Vec2(v)) => v,
        _ => [0.0; 2],
    };
    let ([x, y], [mut w, h]) = (pair(props::BOX_POSITION), pair(props::BOX_SIZE));
    // On a path there is no box.
    let on = layer.text_path.map(|p| p.mask);
    let on_path = on.is_some_and(|mask| layer.masks.iter().any(|m| m.id == mask));
    if on_path {
        w = 0.0;
    }
    let down = text_prop(layer, props::WRITING, tau) == Some(mish_core::value::Value::Enum(1));
    let mut style = mish_text::Style {
        font,
        size: num(props::FONT_SIZE).max(0.0),
        tracking: num(props::TRACKING),
        justify: mish_text::Justify::from_index(justify),
        leading: num(props::LEADING).max(0.0),
        baseline_shift: num(props::BASELINE_SHIFT),
        stretch: [props::CHAR_WIDTH, props::CHAR_HEIGHT].map(|n| num(n).max(0.0) / 100.0),
        look: look_of(layer, tau),
        indent: [props::INDENT_LEFT, props::INDENT_RIGHT, props::INDENT_FIRST].map(num),
        space: [props::SPACE_BEFORE, props::SPACE_AFTER].map(num),
        frame: (w > 0.0).then_some([x, y, w, h.max(0.0)]),
        vertical: down && !on_path,
        parts: Vec::new(),
    };
    if let LayerKind::Text { letters, .. } = &layer.kind {
        let parts = letters.spans().iter().map(|s| part_of(s, &style));
        style.parts = parts.collect();
    }
    style
}

/// How the letters of a layer are written that have nothing else for themselves.
fn look_of(layer: &Layer, tau: Time) -> mish_text::Look {
    use mish_core::value::Value;
    let choice = |n: &str| match text_prop(layer, n, tau) {
        Some(Value::Enum(i)) => i,
        _ => 0,
    };
    let group = layer.props.0.get(props::TEXT);
    let names = match group {
        Some(PropNode::Group(g)) => g.0.keys(),
        _ => return mish_text::Look::default(),
    };
    let axis = |name: &String| {
        let tag = mish_core::layer::axis_tag(name)?
            .as_bytes()
            .try_into()
            .ok()?;
        match text_prop(layer, name, tau) {
            Some(Value::Scalar(at)) => Some((tag, at)),
            _ => None,
        }
    };
    mish_text::Look {
        case: mish_text::Case::from_index(choice(props::LETTER_CASE)),
        place: mish_text::Place::from_index(choice(props::LETTER_POSITION)),
        features: match text_prop(layer, props::FONT_FEATURES, tau) {
            Some(Value::Text(t)) => t,
            _ => String::new(),
        },
        axes: names.filter_map(axis).collect(),
    }
}

/// Letters with values of their own; what they do not have they take from the whole text.
fn part_of(s: &mish_core::letters::Span, whole: &mish_text::Style) -> mish_text::Part {
    use mish_core::value::Value;
    let num = |n: &str, or: f64| match s.own.get(n) {
        Some(Value::Scalar(v)) => *v,
        _ => or,
    };
    let part = |n: &str, or: f64| match s.own.get(n) {
        Some(Value::Scalar(v)) => v.max(0.0) / 100.0,
        _ => or,
    };
    let [w, h] = whole.stretch;
    let choice = |n: &str| match s.own.get(n) {
        Some(Value::Enum(i)) => Some(*i),
        _ => None,
    };
    let mut look = whole.look.clone();
    if let Some(i) = choice(props::LETTER_CASE) {
        look.case = mish_text::Case::from_index(i);
    }
    if let Some(i) = choice(props::LETTER_POSITION) {
        look.place = mish_text::Place::from_index(i);
    }
    if let Some(Value::Text(t)) = s.own.get(props::FONT_FEATURES) {
        look.features.clone_from(t);
    }
    for (name, v) in &s.own {
        let tag = mish_core::layer::axis_tag(name).and_then(|t| t.as_bytes().try_into().ok());
        if let (Some(tag), Value::Scalar(at)) = (tag, v) {
            look.axes.retain(|(t, _)| *t != tag);
            look.axes.push((tag, *at));
        }
    }
    mish_text::Part {
        text: s.from..s.to,
        font: match s.own.get(props::FONT) {
            Some(Value::Text(f)) => f.clone(),
            _ => whole.font.clone(),
        },
        size: num(props::FONT_SIZE, whole.size).max(0.0),
        tracking: num(props::TRACKING, whole.tracking),
        baseline_shift: num(props::BASELINE_SHIFT, whole.baseline_shift),
        stretch: [part(props::CHAR_WIDTH, w), part(props::CHAR_HEIGHT, h)],
        look,
    }
}

/// Working pixel format chosen by the project's bit depth.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Depth {
    Eight,
    Sixteen,
    ThirtyTwo,
}

impl From<BitDepth> for Depth {
    fn from(b: BitDepth) -> Depth {
        match b {
            BitDepth::Eight => Depth::Eight,
            BitDepth::Sixteen => Depth::Sixteen,
            BitDepth::ThirtyTwo => Depth::ThirtyTwo,
        }
    }
}

/// Inverse affine transform from render pixels to source texels, one per motion blur
/// sample, with that sample's opacity and mip level.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    /// Rows of a 2×3 matrix: `src = [a b c; d e f] · [x y 1]`.
    pub inv: [f64; 6],
    pub opacity: f64,
    /// log2 of how many source texels one render pixel covers.
    pub lod: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum SourcePlan {
    /// A rectangle of one color, premultiplied, in working space; drawn analytically.
    Solid {
        color: [f64; 4],
        width: f64,
        height: f64,
    },
    /// A nested composition rendered into its own texture. Shared by all the layers that
    /// show it at the same time.
    Comp(Arc<CompPlan>),
    /// A nested composition too large for one texture: what the layer shows of it.
    Tiled(Box<TiledPlan>),
    /// A footage frame supplied by the caller's media source.
    Footage(FootagePlan),
    /// A collapsed composition whose layers are drawn in this composition's space.
    Group(Vec<LayerPlan>),
    /// The shapes of a shape layer, or the letters of a text layer.
    Shapes(Box<ShapePlan>),
    /// A layer with its masks and effects.
    Effects(Box<EffectsPlan>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct FootagePlan {
    pub item: Id,
    /// Hash of the file and how it is read: the same item may show another picture once
    /// its file, frame rate, fields, loops or proxy change.
    pub reading: u64,
    pub seconds: f64,
    pub alpha: AlphaMode,
    /// Conversion from the footage's color space into the working space, if any.
    pub conversion: Option<Conversion>,
    /// Linearize from sRGB (unmanaged, linear blending).
    pub linearize: bool,
    /// Not the picture, but the objects in it.
    pub objects: Option<Arc<Wanted>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LayerPlan {
    pub key: u64,
    pub layer: Id,
    /// The layer of the composition this plan is in. It differs for the layers of a
    /// collapsed composition: there it is the layer that holds them.
    pub row: Id,
    pub source: SourcePlan,
    pub samples: Vec<Sample>,
    /// What the layer's masks leave of it.
    pub masks: Option<Box<MaskPlan>>,
    /// Adjustment layer: the source decides coverage, the color comes from below.
    pub adjustment: bool,
    /// What an adjustment layer does to the picture below it.
    pub effects: Option<Box<EffectsPlan>>,
    pub blend: BlendParams,
    /// The track matte's own plan; its blending mode is ignored.
    pub matte: Option<Box<LayerPlan>>,
}

/// The part of a large nested composition that is in sight, in pieces.
#[derive(Clone, Debug, PartialEq)]
pub struct TiledPlan {
    pub key: u64,
    pub window: Window,
    pub pieces: Vec<(Piece, Arc<CompPlan>)>,
}

impl CompPlan {
    /// The frames of footage that it shows, by item and time in the file, each once.
    pub fn footage(&self) -> Vec<(Id, f64)> {
        let mut out = FootageOf::default();
        out.comp(self);
        out.all
    }
}

/// Gathers frames of footage. Many layers may share a composition, and effects that read other
/// moments share most of them: each is gone through once, or it would take for ever.
#[derive(Default)]
struct FootageOf {
    all: Vec<(Id, f64)>,
    frames: HashSet<(Id, u64)>,
    comps: HashSet<u64>,
}

impl FootageOf {
    fn comp(&mut self, c: &CompPlan) {
        if self.comps.insert(c.key) {
            self.layers(&c.ops);
        }
    }

    fn effects(&mut self, e: &EffectsPlan) {
        let maps = e.steps.iter().filter_map(|s| s.map.as_ref());
        let moments = e.steps.iter().flat_map(|s| &s.moments).map(|(_, c)| c);
        let others = maps.map(|m| &m.comp).chain(moments);
        for c in e.input.iter().chain(others) {
            self.comp(c);
        }
    }

    fn layers(&mut self, ops: &[LayerPlan]) {
        for op in ops {
            match &op.source {
                SourcePlan::Footage(f) => {
                    if f.objects.is_none() && self.frames.insert((f.item, f.seconds.to_bits())) {
                        self.all.push((f.item, f.seconds));
                    }
                }
                SourcePlan::Comp(c) => self.comp(c),
                SourcePlan::Tiled(t) => {
                    for (_, c) in &t.pieces {
                        self.comp(c);
                    }
                }
                SourcePlan::Group(ops) => self.layers(ops),
                SourcePlan::Effects(e) => self.effects(e),
                SourcePlan::Solid { .. } | SourcePlan::Shapes(_) => {}
            }
            if let Some(e) = &op.effects {
                self.effects(e);
            }
            if let Some(m) = &op.matte {
                self.layers(std::slice::from_ref(m));
            }
        }
    }
}

impl TiledPlan {
    pub fn work(&self) -> f64 {
        self.pieces.iter().map(|(_, c)| c.work() + c.pixels()).sum()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CompPlan {
    pub key: u64,
    pub comp: Id,
    /// Size in render pixels.
    pub width: u32,
    pub height: u32,
    /// Premultiplied background; transparent for nested compositions.
    pub background: [f64; 4],
    /// Bottom layer first.
    pub ops: Vec<LayerPlan>,
    pub depth: Depth,
    /// See [`CompPlan::work`]. Kept: worked out again by every layer that shows the
    /// composition, it would take for ever where they are nested.
    work: f64,
}

impl CompPlan {
    pub(crate) fn new(
        key: u64,
        comp: Id,
        [width, height]: [u32; 2],
        background: [f64; 4],
        ops: Vec<LayerPlan>,
        depth: Depth,
    ) -> CompPlan {
        let mut p = CompPlan {
            key,
            comp,
            width,
            height,
            background,
            ops,
            depth,
            work: 0.0,
        };
        p.work = p.prefix_work().last().copied().unwrap_or(0.0);
        p
    }

    /// Key of the composite after the first `n` ops, for the prefix cache.
    pub fn prefix_keys(&self) -> Vec<u64> {
        let mut h = Key::new();
        h.u64(0x5052_4546_4958);
        h.u64(self.width.into());
        h.u64(self.height.into());
        h.f64s(&self.background);
        h.u64(self.depth as u64);
        let mut keys = vec![h.finish()];
        for op in &self.ops {
            h.u64(op.key);
            keys.push(h.finish());
        }
        keys
    }

    /// Key of the finished composite.
    pub fn picture_key(&self) -> u64 {
        *self.prefix_keys().last().unwrap_or(&self.key)
    }

    fn pixels(&self) -> f64 {
        f64::from(self.width) * f64::from(self.height)
    }

    /// About how much work the composite after each number of ops is, in pixels drawn.
    /// Only for comparing pictures: what to keep in a cache.
    pub fn prefix_work(&self) -> Vec<f64> {
        let px = self.pixels();
        let mut sum = px;
        let mut all = vec![sum];
        for op in &self.ops {
            sum += op.work(px);
            all.push(sum);
        }
        all
    }

    /// About how much work the whole composition is.
    pub fn work(&self) -> f64 {
        self.work
    }
}

/// Decoding a frame and bringing it to the graphics card, in passes over its pixels.
const DECODING: f64 = 8.0;
/// Drawing a shape, a mask or a line of text and bringing it to the graphics card.
const DRAWING: f64 = 3.0;

/// The work of drawing some shapes or masks as one picture.
pub(crate) fn drawing_work(width: u32, height: u32, shapes: usize) -> f64 {
    DRAWING * f64::from(width) * f64::from(height) * shapes.max(1) as f64
}

impl LayerPlan {
    /// `px`: the pixels of the picture it is drawn into.
    fn work(&self, px: f64) -> f64 {
        let source = match &self.source {
            SourcePlan::Solid { .. } => 0.0,
            // Its mip levels are a third more.
            SourcePlan::Comp(c) => c.work() + c.pixels() * 4.0 / 3.0,
            SourcePlan::Tiled(t) => t.work(),
            SourcePlan::Footage(_) => DECODING * px,
            SourcePlan::Group(ops) => ops.iter().map(|o| o.work(px)).sum(),
            SourcePlan::Shapes(s) => DRAWING * px * s.items.len() as f64,
            SourcePlan::Effects(e) => e.work(),
        };
        let source = source + self.effects.as_ref().map_or(0.0, |e| e.work());
        let masks = self.masks.as_ref().map_or(0.0, |_| DRAWING * px);
        let matte = self.matte.as_ref().map_or(0.0, |m| m.work(px));
        // Every sample of motion blur is drawn, then all are blended.
        source + masks + matte + px * (self.samples.len() as f64 + 1.0)
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum PlanError {
    #[error("no composition {0}")]
    NoComp(Id),
    #[error("compositions are nested deeper than {MAX_DEPTH}")]
    TooDeep,
    #[error("the frame has more than {MAX_LAYERS} layers with those in its compositions")]
    TooManyLayers,
    #[error("downsample must be at least 1")]
    BadDownsample,
}

/// FNV-1a over the bytes of the values fed in. Stable across runs and platforms.
#[derive(Clone, Debug)]
pub struct Key(u64);

impl Key {
    pub fn new() -> Key {
        Key(0xcbf2_9ce4_8422_2325)
    }
    pub fn bytes(&mut self, b: &[u8]) {
        for x in b {
            self.0 ^= u64::from(*x);
            self.0 = self.0.wrapping_mul(0x0100_0000_01b3);
        }
    }
    pub fn u64(&mut self, v: u64) {
        self.bytes(&v.to_le_bytes());
    }
    pub fn f64s(&mut self, v: &[f64]) {
        for x in v {
            // Normalize -0.0 so equal pixels give equal keys.
            let x = if *x == 0.0 { 0.0 } else { *x };
            self.u64(x.to_bits());
        }
    }
    pub fn str(&mut self, s: &str) {
        self.u64(s.len() as u64);
        self.bytes(s.as_bytes());
    }
    pub fn finish(&self) -> u64 {
        self.0
    }
}

impl Default for Key {
    fn default() -> Key {
        Key::new()
    }
}

/// 2D affine `[a b c; d e f]`.
type Affine = [f64; 6];

const AFFINE_ID: Affine = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0];

fn affine_of(m: &Mat4) -> Affine {
    // Layers are flat: z = 0 in layer space, and the 2D renderer drops depth.
    [m[0][0], m[0][1], m[0][3], m[1][0], m[1][1], m[1][3]]
}

pub(crate) fn compose(a: &Affine, b: &Affine) -> Affine {
    [
        a[0] * b[0] + a[1] * b[3],
        a[0] * b[1] + a[1] * b[4],
        a[0] * b[2] + a[1] * b[5] + a[2],
        a[3] * b[0] + a[4] * b[3],
        a[3] * b[1] + a[4] * b[4],
        a[3] * b[2] + a[4] * b[5] + a[5],
    ]
}

pub(crate) fn invert(m: &Affine) -> Option<Affine> {
    let det = m[0] * m[4] - m[1] * m[3];
    if !det.is_finite() || det.abs() < 1e-12 {
        return None;
    }
    let (a, b, d, e) = (m[4] / det, -m[1] / det, -m[3] / det, m[0] / det);
    Some([a, b, -(a * m[2] + b * m[5]), d, e, -(d * m[2] + e * m[5])])
}

fn map_of(m: &Affine) -> Map {
    Map::new([m[0], m[3], m[1], m[4], m[2], m[5]])
}

fn affine_from(m: Map) -> Affine {
    let c = m.as_coeffs();
    [c[0], c[2], c[4], c[1], c[3], c[5]]
}

fn scale_affine_xy(sx: f64, sy: f64) -> Affine {
    [sx, 0.0, 0.0, 0.0, sy, 0.0]
}

/// One sample of an enclosing collapsed layer (or of the root): how this composition's
/// pixels map to render pixels, what opacity is inherited, and the time inside it.
#[derive(Clone, Copy, Debug)]
struct Outer {
    to_render: Affine,
    opacity: f64,
    t: Time,
    /// The render target's corner in the whole frame, in render pixels.
    origin: [u32; 2],
    /// Size of the render target.
    view: [u32; 2],
}

/// How long the shutter is open.
#[derive(Clone, Copy, Debug)]
struct Shutter {
    t: Time,
    /// Flicks from `t` to where it opens, and from there to where it closes.
    open: f64,
    span: f64,
    /// Samples there are at least.
    samples: usize,
}

impl Shutter {
    /// The middles of `n` equal parts.
    fn times(&self, n: usize) -> impl Iterator<Item = Time> + '_ {
        (0..n).map(move |i| {
            let off = self.open + self.span * (i as f64 + 0.5) / n as f64;
            Time(self.t.0.saturating_add(off.round() as i64))
        })
    }
}

#[derive(Clone, Debug)]
enum Blur {
    None,
    /// Each layer takes as many samples as its movement needs.
    Shutter(Shutter),
    /// In a collapsed composition: those of the layer that holds it.
    Samples(Vec<Outer>),
}

/// What the layers of a composition are drawn into.
#[derive(Clone, Debug)]
struct Frame {
    /// At the time of the frame, for all that has no motion blur.
    now: Outer,
    blur: Blur,
    /// It is one of several pictures made while the shutter is open.
    moment: bool,
    /// What is under all layers. None in a collapsed composition, where layers of others are.
    ground: Option<[f64; 4]>,
}

impl Shutter {
    fn moved(self, by: i64) -> Shutter {
        Shutter {
            t: Time(self.t.0.saturating_add(by)),
            ..self
        }
    }
}

impl Frame {
    /// The same at another time of the composition.
    fn at(&self, t: Time) -> Frame {
        let by = t.0.saturating_sub(self.now.t.0);
        let moved = |o: &Outer| Outer {
            t: Time(o.t.0.saturating_add(by)),
            ..*o
        };
        Frame {
            now: moved(&self.now),
            blur: match &self.blur {
                Blur::None => Blur::None,
                Blur::Shutter(s) => Blur::Shutter(s.moved(by)),
                Blur::Samples(all) => Blur::Samples(all.iter().map(moved).collect()),
            },
            ..self.clone()
        }
    }

    /// All that tells it from others.
    fn key(&self, k: &mut Key) {
        let one = |k: &mut Key, o: &Outer| {
            k.f64s(&o.to_render);
            k.f64s(&[o.opacity]);
            k.u64(o.t.0 as u64);
            for v in o.origin.iter().chain(&o.view) {
                k.u64((*v).into());
            }
        };
        one(k, &self.now);
        match &self.blur {
            Blur::None => k.u64(0),
            Blur::Shutter(s) => {
                k.u64(1);
                k.u64(s.t.0 as u64);
                k.f64s(&[s.open, s.span]);
                k.u64(s.samples as u64);
            }
            Blur::Samples(all) => {
                k.u64(2);
                for o in all {
                    one(k, o);
                }
            }
        }
        k.u64(self.moment.into());
    }
}

/// From a layer to render pixels, its opacity, and the time of its composition.
type Placed = (Affine, f64, Time);

/// Where a layer is.
struct Motion<'a> {
    /// The composition it is in, and what that is drawn into.
    at: Here<'a>,
    frame: &'a Frame,
    /// At the time of the frame.
    now: Placed,
    /// While the shutter is open; just `now` without motion blur.
    all: Vec<Placed>,
    /// See [`Frame::moment`].
    moment: bool,
}

/// A composition at a time, the part of it if not all is drawn, and the part of an
/// enclosing shutter that it is drawn for, if it has not its own.
type Shown = (Id, Time, Option<[u32; 4]>, Option<(Time, Time)>);

/// A composition with its number. Its layers have plain values where they have expressions,
/// those of the time that is planned.
type Here<'a> = (Id, &'a Comp);

/// The plan of a nested composition, and how many levels are in it.
type Planned = (Arc<CompPlan>, usize);

struct Ctx<'a> {
    project: &'a Project,
    settings: &'a RenderSettings,
    color: WorkingColor,
    depth: Depth,
    /// Nested compositions planned so far by their time.
    planned: RefCell<HashMap<Shown, Planned>>,
    /// The deepest level reached since `nested_comp` last looked.
    deepest: Cell<usize>,
    layers: Cell<usize>,
    /// How far around the composition that is planned its adjustment layers look, in render
    /// pixels.
    reach: Cell<f64>,
    /// How far the layers of a composition move between two times.
    moves: RefCell<HashMap<(Id, Time, Time), f64>>,
    /// Layers whose movement may still be looked at.
    probes: Cell<usize>,
    /// What works out the expressions, if there are any.
    expressions: Option<RefCell<&'a mut Evaluator>>,
    /// Compositions with the values of their expressions, by time.
    plain: RefCell<HashMap<(Id, Time), Comp>>,
    /// Layers planned for the effects of others, and how many levels are in them.
    maps: RefCell<HashMap<u64, Read>>,
    /// What the layers whose effects read other moments fill then. A picture of any size has the
    /// same.
    fills: RefCell<HashMap<Filled, Option<effects::Bounds>>>,
    /// Which layers the effects of a layer read, by composition and time.
    readers: RefCell<HashMap<(Id, Time), Readers>>,
}

/// The plan of a layer for the effects of others, if there is anything of it, and how many levels
/// are in it.
type Read = (Option<Arc<CompPlan>>, usize);

/// A layer of a composition with some of its effects, and when.
type Filled = (Id, Id, Vec<Id>, Time);

/// Which layers the effects of a layer read.
type Readers = HashMap<Id, Vec<Id>>;

/// What expressions ask about effects and sizes.
#[must_use]
pub fn host() -> mish_expr::Host {
    mish_expr::Host {
        params: Some(|kind| {
            let all = mish_effects::find(kind).map_or(&[][..], |d| d.params);
            all.iter().map(|p| p.id).collect()
        }),
        switch: Some(|kind, param| {
            let of = mish_effects::find(kind).and_then(|d| d.param(param));
            of.is_some_and(|p| matches!(p.kind, mish_effects::ParamKind::Switch { .. }))
        }),
        rect: Some(|project, layer, tau| {
            // NOTE: letters and shapes are as large as their keyframes make them: a size that
            // asks for the expressions of the same layer could go round in circles.
            let own = match &layer.kind {
                LayerKind::Text { .. } => {
                    let now = mish_anim::text::shown(layer, tau);
                    let LayerKind::Text { text, .. } = &now.kind else {
                        return None;
                    };
                    vector::still_bounds(&now, text, tau)?
                }
                LayerKind::Shape => {
                    let b = vector::shape_bounds(layer, tau)?;
                    [b.x0, b.y0, b.x1, b.y1]
                }
                _ => {
                    let b = area_of_layer(project, layer, tau, 1.0)?;
                    [b.x0, b.y0, b.x1, b.y1]
                }
            };
            let [l, t, r, b] = own;
            Some([l, t, r - l, b - t])
        }),
    }
}

/// What is wrong with the expressions of the frames that this thread has planned, a line for
/// each. It is empty when all is well.
#[must_use]
pub fn expression_problems(project: &Project) -> Vec<String> {
    mish_expr::problems(project, host())
}

/// Build the plan of `comp` at composition time `t`.
///
/// It waits for expressions, if there are any: not for the thread of a window.
pub fn plan(
    project: &Project,
    comp: Id,
    t: Time,
    settings: &RenderSettings,
) -> Result<CompPlan, PlanError> {
    if settings.downsample == 0 {
        return Err(PlanError::BadDownsample);
    }
    let own = settings.clone();
    let made = mish_expr::with(project, host(), move |project, e| {
        plan_with(project, comp, t, &own, Some(e))
    });
    made.unwrap_or_else(|| plan_with(project, comp, t, settings, None))
}

fn plan_with(
    project: &Project,
    comp: Id,
    t: Time,
    settings: &RenderSettings,
    expressions: Option<&mut Evaluator>,
) -> Result<CompPlan, PlanError> {
    let ctx = Ctx {
        project,
        settings,
        color: WorkingColor::of(project),
        depth: project.settings.bit_depth.into(),
        planned: RefCell::default(),
        deepest: Cell::new(0),
        layers: Cell::new(0),
        reach: Cell::new(0.0),
        moves: RefCell::default(),
        probes: Cell::new(MAX_PROBED),
        expressions: expressions.map(RefCell::new),
        plain: RefCell::default(),
        maps: RefCell::default(),
        fills: RefCell::default(),
        readers: RefCell::default(),
    };
    plan_comp(&ctx, (comp, t, settings.region, None), true, 0)
}

fn time_from_seconds(s: f64) -> Time {
    let f = (s * mish_core::time::FLICKS_PER_SECOND as f64).round();
    Time(f.clamp(i64::MIN as f64, i64::MAX as f64) as i64)
}

fn working_color(ctx: &Ctx<'_>, rgb: [f64; 3]) -> [f64; 3] {
    match ctx.color {
        WorkingColor::Unmanaged { linear: true } => rgb.map(mish_color::srgb_to_linear),
        _ => rgb,
    }
}

impl Ctx<'_> {
    /// A composition as it is at a time of its own.
    fn at(&self, id: Id, t: Time) -> Result<Cow<'_, Comp>, PlanError> {
        let comp = self.project.comp(id).ok_or(PlanError::NoComp(id))?;
        let Some(e) = &self.expressions else {
            return Ok(Cow::Borrowed(comp));
        };
        if let Some(known) = self.plain.borrow().get(&(id, t)) {
            return Ok(Cow::Owned(known.clone()));
        }
        Ok(match e.borrow_mut().comp(id, comp, t) {
            Some(now) => {
                self.plain.borrow_mut().insert((id, t), now.clone());
                Cow::Owned(now)
            }
            None => Cow::Borrowed(comp),
        })
    }

    /// The time in the source of a layer, which its expression may turn.
    fn source_time(&self, comp: Id, id: Id, layer: &Layer, t: Time) -> Time {
        let own = self.project.comp(comp).and_then(|c| c.layers.get(&id));
        time_from_seconds(match (&self.expressions, own) {
            (Some(e), Some(own)) => e.borrow_mut().source_seconds(comp, id, own, t),
            _ => source_seconds(layer, t),
        })
    }

    fn comp(&self, id: Id, size: [u32; 2], background: [f64; 4], ops: Vec<LayerPlan>) -> CompPlan {
        let mut k = Key::new();
        k.u64(id.0);
        k.u64(size[0].into());
        k.u64(size[1].into());
        k.f64s(&background);
        k.u64(self.depth as u64);
        for op in &ops {
            k.u64(op.key);
        }
        CompPlan::new(k.finish(), id, size, background, ops, self.depth)
    }

    /// Normal blending into a picture whose corner is at `origin` of the frame.
    fn plain(&self, origin: [u32; 2]) -> BlendParams {
        let mut blend = BlendParams::new(BlendMode::Normal);
        blend.clamp = self.depth != Depth::ThirtyTwo;
        blend.quantize8 = self.depth == Depth::Eight;
        blend.origin = origin;
        blend
    }

    /// Refuses what is nested too deep.
    fn enter(&self, depth: usize) -> Result<(), PlanError> {
        if depth > MAX_DEPTH {
            return Err(PlanError::TooDeep);
        }
        self.deepest.set(self.deepest.get().max(depth));
        Ok(())
    }
}

/// The plan of a composition in a layer, made once for each time it is shown at.
fn nested_comp(ctx: &Ctx<'_>, of: Shown, depth: usize) -> Result<Arc<CompPlan>, PlanError> {
    let known = ctx.planned.borrow().get(&of).cloned();
    if let Some((plan, levels)) = known {
        // Here it may lie deeper than where it was planned.
        ctx.enter(depth + levels)?;
        return Ok(plan);
    }
    let outside = ctx.deepest.replace(depth);
    let plan = Arc::new(plan_comp(ctx, of, false, depth)?);
    let levels = ctx.deepest.get() - depth;
    ctx.deepest.set(outside.max(depth + levels));
    let entry = (plan.clone(), levels);
    ctx.planned.borrow_mut().insert(of, entry);
    Ok(plan)
}

fn plan_comp(
    ctx: &Ctx<'_>,
    (id, t, region, part): Shown,
    root: bool,
    depth: usize,
) -> Result<CompPlan, PlanError> {
    ctx.enter(depth)?;
    let comp = ctx.project.comp(id).ok_or(PlanError::NoComp(id))?;
    let size = [comp.settings.width, comp.settings.height];
    let rect = region_pixels(size, region, ctx.settings.downsample);
    let outside = ctx.reach.replace(0.0);
    let plan = plan_rect(ctx, (id, t, part), rect, root, depth);
    let reach = ctx.reach.replace(outside).ceil();
    let plan = plan?;
    let [_, _, w, h] = region_pixels(size, None, ctx.settings.downsample);
    let wider = with_margin(rect, reach, [w, h], ctx.settings.largest);
    if wider == rect {
        return Ok(plan);
    }
    // An adjustment layer looks at what is around the part: draw more, and take the part out.
    let more = plan_rect(ctx, (id, t, part), wider, root, depth);
    ctx.reach.set(outside);
    let mut part = LayerPlan {
        key: 0,
        layer: id,
        row: id,
        source: SourcePlan::Comp(Arc::new(more?)),
        samples: vec![Sample {
            inv: moved([0, 1].map(|i| f64::from(rect[i]) - f64::from(wider[i]))),
            opacity: 1.0,
            lod: 0.0,
        }],
        masks: None,
        adjustment: false,
        effects: None,
        blend: ctx.plain([rect[0], rect[1]]),
        matte: None,
    };
    part.rekey();
    Ok(ctx.comp(id, [rect[2], rect[3]], [0.0; 4], vec![part]))
}

/// `rect` with `reach` more on every side, as far as the frame goes and a texture allows.
fn with_margin(rect: [u32; 4], reach: f64, frame: [u32; 2], largest: u32) -> [u32; 4] {
    let mut out = rect;
    for i in 0..2 {
        let room = largest.saturating_sub(rect[i + 2]) / 2;
        let more = (reach as u32).min(room);
        let from = rect[i].saturating_sub(more);
        let to = rect[i].saturating_add(rect[i + 2]).saturating_add(more);
        out[i] = from;
        out[i + 2] = to.min(frame[i]).max(rect[i] + rect[i + 2]) - from;
    }
    out
}

/// The part `rect` of a composition: left, top, width and height in render pixels.
fn plan_rect(
    ctx: &Ctx<'_>,
    (id, t, part): (Id, Time, Option<(Time, Time)>),
    [left, top, width, height]: [u32; 4],
    root: bool,
    depth: usize,
) -> Result<CompPlan, PlanError> {
    let comp = &*ctx.at(id, t)?;
    let f = f64::from(ctx.settings.downsample);
    let to_render = [
        1.0 / f,
        0.0,
        -f64::from(left),
        0.0,
        1.0 / f,
        -f64::from(top),
    ];
    let background = if root && !ctx.settings.transparent {
        let [r, g, b] = working_color(ctx, comp.settings.background);
        [r, g, b, 1.0]
    } else {
        [0.0; 4]
    };
    let frame = Frame {
        now: Outer {
            to_render,
            opacity: 1.0,
            t,
            origin: [left, top],
            view: [width, height],
        },
        blur: shutter_of(ctx, comp, t, part).map_or(Blur::None, Blur::Shutter),
        moment: part.is_some(),
        ground: Some(background),
    };
    let ops = plan_layers(ctx, (id, comp), &frame, depth)?;
    Ok(ctx.comp(id, [width, height], background, ops))
}

/// The shutter of a composition around `t`, or the `part` of one that encloses it. None
/// without motion blur.
fn shutter_of(ctx: &Ctx<'_>, comp: &Comp, t: Time, part: Option<(Time, Time)>) -> Option<Shutter> {
    let mb = comp.settings.motion_blur;
    if !(ctx.settings.motion_blur && mb.enabled) {
        return None;
    }
    if let Some((from, to)) = part {
        return Some(Shutter {
            t: from,
            open: 0.0,
            span: to.0 as f64 - from.0 as f64,
            samples: 1,
        });
    }
    if mb.shutter_angle <= 0.0 {
        return None;
    }
    let rate = comp.settings.frame_rate;
    let frame = f64::from(rate.num()) / f64::from(rate.den());
    let flicks_per_frame = mish_core::time::FLICKS_PER_SECOND as f64 / frame;
    Some(Shutter {
        t,
        open: mb.shutter_phase / 360.0 * flicks_per_frame,
        span: mb.shutter_angle / 360.0 * flicks_per_frame,
        samples: (mb.samples as usize).clamp(2, MAX_SAMPLES),
    })
}

/// The layers of a composition that are drawn at `t`, the lowest first.
fn drawn_layers<'a>(
    ctx: &'a Ctx<'_>,
    comp: &'a Comp,
    t: Time,
) -> impl Iterator<Item = (Id, &'a Layer)> {
    let any_solo = comp.layers.values().any(|l| l.switches.solo);
    let ids: Vec<Id> = comp.layers_in_order().map(|(id, _)| id).collect();
    let all = ids.into_iter().rev();
    let all = all.filter_map(|id| comp.layers.get(&id).map(|l| (id, l)));
    all.filter(move |(_, l)| {
        l.switches.visible
            && (!any_solo || l.switches.solo)
            && (!l.switches.guide || ctx.settings.guides)
            && is_active(l, t)
    })
}

/// A layer's map, opacity and time in what encloses its composition.
fn placed(ctx: &Ctx<'_>, (at, comp): Here<'_>, id: Id, layer: &Layer, o: &Outer) -> Placed {
    // As the project has it: `comp` is that of another time.
    let own = ctx.project.comp(at);
    let (world, opacity) = match (&ctx.expressions, own) {
        (Some(e), Some(own)) => e.borrow_mut().place(at, own, id, o.t),
        _ => {
            let opacity = transform_at(layer, layer_time(layer, o.t)).opacity;
            (world_matrix(comp, id, o.t), opacity)
        }
    };
    let m = compose(&o.to_render, &affine_of(&world));
    let opacity = (opacity / 100.0).clamp(0.0, 1.0);
    (m, opacity * o.opacity, o.t)
}

/// What encloses the layers of a collapsed composition.
fn within(
    ctx: &Ctx<'_>,
    (comp, id, layer): (Id, Id, &Layer),
    (m, opacity, t): &Placed,
    stretch: f64,
    o: &Outer,
) -> Outer {
    Outer {
        to_render: compose(m, &scale_affine_xy(stretch, 1.0)),
        opacity: *opacity,
        t: ctx.source_time(comp, id, layer, *t),
        ..*o
    }
}

/// How far, in render pixels, the corners of what is in sight of `area` go on these maps.
fn way(maps: &[Placed], area: Rect, view: [u32; 2]) -> f64 {
    let maps: Vec<Map> = maps.iter().map(|(m, _, _)| map_of(m)).collect();
    let place = Place {
        to_render: maps,
        view: view.map(f64::from),
    };
    let Some(seen) = place.seen().map(|s| s.intersect(area)) else {
        return 0.0;
    };
    if !(seen.width() > 0.0 && seen.height() > 0.0) {
        return 0.0;
    }
    let corners = [
        (seen.x0, seen.y0),
        (seen.x1, seen.y0),
        (seen.x0, seen.y1),
        (seen.x1, seen.y1),
    ];
    let each = corners.map(|c| {
        let at: Vec<_> = place
            .to_render
            .iter()
            .map(|m| *m * Point::from(c))
            .collect();
        at.windows(2).map(|p| p[0].distance(p[1])).sum::<f64>()
    });
    let far = each.into_iter().fold(0.0, f64::max);
    if far.is_finite() { far } else { 0.0 }
}

/// How far a layer with motion blur moves over `probes`, in render pixels.
fn layer_way(ctx: &Ctx<'_>, here: Here<'_>, id: Id, layer: &Layer, probes: &[Outer]) -> f64 {
    let comp = here.1;
    let left = ctx.probes.get();
    if left == 0 {
        return 0.0;
    }
    ctx.probes.set(left - 1);
    let maps = probes.iter().map(|o| placed(ctx, here, id, layer, o));
    let maps: Vec<Placed> = maps.collect();
    let middle = &probes[probes.len() / 2];
    let par = comp.settings.pixel_ratio();
    let aspect = aspect_of(ctx, layer, par);
    if let (LayerKind::Comp { item }, true) = (&layer.kind, layer.switches.collapse) {
        let Some(nested) = ctx.project.comp(*item) else {
            return 0.0;
        };
        let inner = maps.iter().zip(probes);
        let inner: Vec<Outer> = inner
            .map(|(p, o)| within(ctx, (here.0, id, layer), p, aspect, o))
            .collect();
        let all = drawn_layers(ctx, nested, inner[inner.len() / 2].t);
        let all = all.filter(|(_, l)| l.switches.motion_blur);
        return all
            .map(|(id, l)| layer_way(ctx, (*item, nested), id, l, &inner))
            .fold(0.0, f64::max);
    }
    let area = area_of_layer(ctx.project, layer, layer_time(layer, middle.t), aspect);
    let s = &comp.settings;
    let area = area.unwrap_or(Rect::new(0.0, 0.0, s.width.into(), s.height.into()));
    // From the first probe to the last is a little less than from open to closed.
    let all = PROBES as f64 / (PROBES - 1) as f64;
    way(&maps, area, middle.view) * all
}

/// How far the layers of a composition with motion blur move in it, in render pixels.
fn comp_way(ctx: &Ctx<'_>, id: Id, from: Time, to: Time) -> f64 {
    let Some(comp) = ctx.project.comp(id) else {
        return 0.0;
    };
    let key = (id, from, to);
    if let Some(known) = ctx.moves.borrow().get(&key) {
        return *known;
    }
    let t = Time((from.0 / 2).saturating_add(to.0 / 2));
    let mut far = 0.0f64;
    if from != to
        && let Some(shutter) = shutter_of(ctx, comp, t, Some((from, to)))
    {
        let f = f64::from(ctx.settings.downsample);
        let size = [comp.settings.width, comp.settings.height];
        let [_, _, w, h] = region_pixels(size, None, ctx.settings.downsample);
        let probes: Vec<Outer> = shutter
            .times(PROBES)
            .map(|t| Outer {
                to_render: scale_affine_xy(1.0 / f, 1.0 / f),
                opacity: 1.0,
                t,
                origin: [0, 0],
                view: [w, h],
            })
            .collect();
        for (layer, l) in drawn_layers(ctx, comp, t).filter(|(_, l)| l.switches.motion_blur) {
            far = far.max(layer_way(ctx, (id, comp), layer, l, &probes));
            if let (LayerKind::Comp { item }, false) = (&l.kind, l.switches.collapse)
                && ctx.probes.get() > 0
            {
                let [from, to] = [from, to].map(|t| ctx.source_time(id, layer, l, t));
                far = far.max(comp_way(ctx, *item, from, to));
            }
        }
    }
    ctx.moves.borrow_mut().insert(key, far);
    far
}

/// Where a layer is while the shutter is open: more samples the farther it goes, one for
/// each pixel if it can be.
fn motion_of<'a>(
    ctx: &Ctx<'_>,
    here: Here<'a>,
    id: Id,
    layer: &Layer,
    frame: &'a Frame,
) -> Motion<'a> {
    let at = |o: &Outer| placed(ctx, here, id, layer, o);
    let now = at(&frame.now);
    let all = match &frame.blur {
        _ if !layer.switches.motion_blur => vec![now],
        Blur::None => vec![now],
        Blur::Samples(all) => all.iter().map(at).collect(),
        Blur::Shutter(s) => {
            let on = |n| s.times(n).map(|t| Outer { t, ..frame.now });
            let probes: Vec<Outer> = on(PROBES).collect();
            let far = layer_way(ctx, here, id, layer, &probes);
            let [w, h] = frame.now.view.map(f64::from);
            let most = (MOST_READ / (w * h)).min(MAX_SAMPLES as f64);
            let n = (far.ceil().min(most) as usize).max(s.samples);
            on(n).map(|o| at(&o)).collect()
        }
    };
    let mut m = Motion {
        at: here,
        frame,
        now,
        all,
        moment: frame.moment,
    };
    // One that stands still is read once. What is in a collapsed composition may still move.
    let collapsed = layer.switches.collapse && matches!(layer.kind, LayerKind::Comp { .. });
    let (map, opacity, _) = m.all[0];
    if !collapsed && m.all.iter().all(|p| p.0 == map && p.1 == opacity) {
        m.all = vec![(map, opacity, now.2)];
    }
    m
}

fn plan_layers(
    ctx: &Ctx<'_>,
    here: Here<'_>,
    frame: &Frame,
    depth: usize,
) -> Result<Vec<LayerPlan>, PlanError> {
    let mut ops = Vec::new();
    for (id, layer) in drawn_layers(ctx, here.1, frame.now.t) {
        for mut op in plan_layer(ctx, here, id, layer, frame, depth)? {
            op.row = id;
            ops.push(op);
        }
    }
    Ok(ops)
}

/// The plan of one layer; a collapsed composition with Normal blending gives its own
/// layers instead, so it may be several.
fn plan_layer(
    ctx: &Ctx<'_>,
    here: Here<'_>,
    id: Id,
    layer: &Layer,
    frame: &Frame,
    depth: usize,
) -> Result<Vec<LayerPlan>, PlanError> {
    // Collapsed compositions and chains of mattes come here without a `plan_comp`.
    ctx.enter(depth)?;
    ctx.layers.set(ctx.layers.get() + 1);
    if ctx.layers.get() > MAX_LAYERS {
        return Err(PlanError::TooManyLayers);
    }
    let f = f64::from(ctx.settings.downsample);
    let comp = here.1;
    let per = motion_of(ctx, here, id, layer, frame);

    let mut blend = BlendParams::new(layer.blend_mode);
    blend.preserve_transparency = layer.preserve_transparency;
    blend.clamp = ctx.depth != Depth::ThirtyTwo;
    blend.quantize8 = ctx.depth == Depth::Eight;
    blend.seed = id.0 as u32;
    blend.origin = frame.now.origin;
    if layer.blend_mode == BlendMode::DancingDissolve {
        let frame = comp.settings.frame_rate.time_to_frame(per.now.2);
        blend.seed ^= (frame as u32).wrapping_mul(0x2545_F491);
    }
    let matte = match layer.track_matte {
        Some(m) => {
            blend.matte = Some(m.mode);
            match comp.layers.get(&m.layer) {
                // The matte layer is drawn even when its own video is off, but only from
                // its in point to its out point. It has motion blur by its own switch.
                Some(ml) if is_active(ml, frame.now.t) => {
                    let mut plans = plan_layer(ctx, here, m.layer, ml, frame, depth + 1)?;
                    match plans.len() {
                        0 | 1 => plans.pop(),
                        // A collapsed composition: its layers together are the matte.
                        _ => Some(LayerPlan::group(m.layer, plans, blend)),
                    }
                    .map(Box::new)
                }
                _ => None,
            }
        }
        None => None,
    };
    if blend.matte.is_some() && matte.is_none() {
        // The matte layer draws nothing: an alpha or luma matte hides the whole layer, an
        // inverted one shows all of it.
        return match layer.track_matte.map(|m| m.mode) {
            Some(MatteMode::AlphaInverted | MatteMode::LumaInverted) => {
                let plain = BlendParams {
                    matte: None,
                    ..blend
                };
                let par = comp.settings.pixel_ratio();
                plan_layer_body(
                    ctx,
                    id,
                    layer,
                    &per,
                    plain,
                    None,
                    depth,
                    f,
                    par,
                    frame.now.view,
                )
            }
            _ => Ok(Vec::new()),
        };
    }
    let par = comp.settings.pixel_ratio();
    plan_layer_body(
        ctx,
        id,
        layer,
        &per,
        blend,
        matte,
        depth,
        f,
        par,
        frame.now.view,
    )
}

/// The samples of a picture whose pixels are `scale` large in the layer.
fn samples_of(per: &[Placed], scale: [f64; 2]) -> Vec<Sample> {
    per.iter()
        .filter_map(|(m, opacity, _)| {
            // Render pixels to source texels.
            let to_src = compose(
                &scale_affine_xy(1.0 / scale[0], 1.0 / scale[1]),
                &invert(m)?,
            );
            // Squeezed until nothing is left of it: numbers that the graphics card cannot
            // count with.
            if to_src.iter().any(|v| !v.is_finite() || v.abs() > 1e30) {
                return None;
            }
            let footprint = (to_src[0].hypot(to_src[3])).max(to_src[1].hypot(to_src[4]));
            Some(Sample {
                inv: to_src,
                opacity: *opacity,
                lod: footprint.max(1e-9).log2().max(0.0),
            })
        })
        .collect()
}

/// What `samples` show of a nested composition of `whole` render pixels, planned in
/// pieces, at a time or for a part of an enclosing shutter. `None` if it is out of sight.
fn plan_tiled(
    ctx: &Ctx<'_>,
    (id, t, shutter): (Id, Time, Option<(Time, Time)>),
    whole: [u32; 2],
    samples: &[Sample],
    view: [u32; 2],
    depth: usize,
) -> Result<Option<TiledPlan>, PlanError> {
    let largest = ctx.settings.largest;
    let Some(window) = Window::of(whole, samples, view, largest) else {
        return Ok(None);
    };
    let mut k = Key::new();
    k.str("tiled");
    let sides = window.whole.iter().chain(&window.size).chain(&window.rect);
    for v in sides {
        k.u64((*v).into());
    }
    let mut pieces = Vec::new();
    for p in window.pieces(crate::engine::piece_side(largest)) {
        let part = p.from.map(|v| v * ctx.settings.downsample);
        let plan = nested_comp(ctx, (id, t, Some(part), shutter), depth)?;
        k.u64(plan.key);
        pieces.push((p, plan));
    }
    Ok(Some(TiledPlan {
        key: k.finish(),
        window,
        pieces,
    }))
}

/// A map that only moves.
fn moved([x, y]: [f64; 2]) -> Affine {
    [1.0, 0.0, x, 0.0, 1.0, y]
}

/// The corner of a picture in the whole frame. A picture that has more around it than the
/// frame may begin before it.
fn corner_of(blend: &BlendParams) -> [i64; 2] {
    blend.origin.map(|v| i64::from(v as i32))
}

/// The samples of a picture that lies at `rect` of the frame, in a frame whose corner is
/// `corner`.
fn in_place(rect: effects::Pixels, corner: [i64; 2]) -> Vec<Sample> {
    vec![Sample {
        inv: moved([0, 1].map(|i| (corner[i] - rect[i]) as f64)),
        opacity: 1.0,
        lod: 0.0,
    }]
}

/// How wide the pixels of a layer's source are in the composition.
fn aspect_of(ctx: &Ctx<'_>, layer: &Layer, comp_par: f64) -> f64 {
    let own = match &layer.kind {
        LayerKind::Comp { item } => ctx.project.comp(*item).map(|c| c.settings.pixel_ratio()),
        LayerKind::Footage { item } => match ctx.project.items.get(item).map(|i| &i.kind) {
            Some(ItemKind::Footage(f)) => Some(f.pixel_ratio()),
            _ => None,
        },
        _ => None,
    };
    own.map_or(1.0, |own| own / comp_par)
}

/// What a layer fills in its own pixels without its masks and effects, if that is known.
fn area_of_layer(project: &Project, layer: &Layer, tau: Time, aspect: f64) -> Option<Rect> {
    let wide = |w: u32, h: u32| Rect::new(0.0, 0.0, f64::from(w) * aspect, f64::from(h));
    match &layer.kind {
        LayerKind::Solid { width, height, .. } => Some(wide(*width, *height)),
        LayerKind::Comp { item } => {
            let s = &project.comp(*item)?.settings;
            Some(wide(s.width, s.height))
        }
        LayerKind::Footage { item } => match &project.items.get(item)?.kind {
            ItemKind::Footage(f) => f.meta.as_ref().map(|m| wide(m.width, m.height)),
            _ => None,
        },
        LayerKind::Text { .. } => {
            let now = mish_anim::text::shown(layer, tau);
            let LayerKind::Text { text, .. } = &now.kind else {
                return None;
            };
            vector::text_bounds(&now, text, tau).map(|b| b.inflate(2.0, 2.0))
        }
        LayerKind::Shape => vector::shape_bounds(layer, tau).map(|b| b.inflate(2.0, 2.0)),
        _ => None,
    }
}

fn half_frame(values: &[mish_effects::Values]) -> Time {
    Time(values.first().map_or(0, |v| v.clock().frame.0 / 2))
}

/// Where a point of an effect has been until layer time `tau`: every `step`, and at each keyframe. The
/// second number is how old the place is, 1 at the beginning. It goes back `seconds`, or to the
/// beginning of the layer if that is 0.
fn trail_of(
    layer: &Layer,
    tau: Time,
    (effect, point): (Id, &str),
    seconds: f64,
    step: Time,
) -> effects::Trail {
    /// Of a longer time the steps are longer.
    const MOST: i64 = 4000;
    let Some(prop) = layer.props.get(&Effect::prop(effect, point)) else {
        return Vec::new();
    };
    let begin = layer_time(layer, layer.in_point).0.min(tau.0);
    let from = match seconds {
        s if s > 0.0 => begin.max(tau.0.saturating_sub((s * FLICKS_PER_SECOND as f64) as i64)),
        _ => begin,
    };
    let whole = tau.0.saturating_sub(from);
    let step = step.0.max(1).max(whole / MOST);
    let mut times: Vec<i64> = (0..=whole / step).map(|i| tau.0 - i * step).collect();
    let keys = prop.keys.iter().map(|k| k.time.0);
    times.extend(
        keys.filter(|t| (from..=tau.0).contains(t))
            .take(MOST as usize),
    );
    times.push(from);
    times.sort_unstable();
    times.dedup();
    let one = |t: i64| match mish_anim::eval::value_at(prop, Time(t)) {
        Value::Vec2([x, y]) => {
            let age = (tau.0 - t) as f64 / whole.max(1) as f64;
            Some((Point::new(x, y), age))
        }
        _ => None,
    };
    times.into_iter().filter_map(one).collect()
}

/// The effects of a layer that do something, with their values in pixels of the layer.
fn effects_of(
    ctx: &Ctx<'_>,
    comp: &Comp,
    layer: &Layer,
    t: Time,
    area: Option<Rect>,
) -> Vec<mish_effects::Values> {
    let area = area.map(sides_of);
    let tau = layer_time(layer, t);
    let rate = comp.settings.frame_rate;
    let clock = mish_effects::Clock {
        now: t,
        span: [layer.in_point, layer.out_point],
        frame: Time(rate.frame_to_time(1).0 - rate.frame_to_time(0).0),
    };
    // All spaces that can be chosen to work in count light.
    let linear = !matches!(ctx.color, WorkingColor::Unmanaged { linear: false });
    effects::active(layer, tau, area, |c| working_color(ctx, c), linear, clock)
}

fn sides_of(a: Rect) -> effects::Bounds {
    [a.x0, a.y0, a.x1, a.y1]
}

/// Leaves of the effects of `layer` those above `effect` that are in `all`.
fn only_above(layer: &mut Layer, effect: Id, all: &Layer) {
    let above = layer.effects.iter().take_while(|e| e.id != effect);
    let kept = above.filter(|e| all.effects.iter().any(|o| o.id == e.id));
    layer.effects = kept.cloned().collect();
}

/// What a layer with its effects fills at the time `t`, in its own pixels, if that is known. An
/// effect may read a moment when a text was longer or a blur wider.
fn filled(
    ctx: &Ctx<'_>,
    here: Id,
    (id, layer): (Id, &Layer),
    t: Time,
    aspect: f64,
) -> Result<Option<effects::Bounds>, PlanError> {
    let effects = layer.effects.iter().map(|e| e.id).collect();
    let place = (here, id, effects, t);
    if let Some(a) = ctx.fills.borrow().get(&place) {
        return Ok(*a);
    }
    let comp = ctx.at(here, t)?;
    let Some(now) = comp.layers.get(&id).filter(|l| is_active(l, t)) else {
        return Ok(Some([0.0; 4]));
    };
    let mut now = now.clone();
    now.effects = now
        .effects
        .into_iter()
        .filter(|e| layer.effects.iter().any(|o| o.id == e.id))
        .collect();
    let own = area_of_layer(ctx.project, &now, layer_time(&now, t), aspect);
    let mut area = own.map(sides_of);
    for v in effects_of(ctx, &comp, &now, t, own) {
        let more = filled_before(ctx, here, (id, &now), &v, aspect)?;
        area = area.map(|a| (v.of().covers)(&v, more.map_or(a, |b| mish_effects::union(a, b))));
    }
    ctx.fills.borrow_mut().insert(place, area);
    Ok(area)
}

/// What the input of the effect `v` fills at the other moments that it reads.
fn filled_before(
    ctx: &Ctx<'_>,
    here: Id,
    (id, layer): (Id, &Layer),
    v: &mish_effects::Values,
    aspect: f64,
) -> Result<Option<effects::Bounds>, PlanError> {
    let mut all: Option<effects::Bounds> = None;
    let times = mish_effects::moments(v);
    let (Some(effect), false) = (v.effect(), times.is_empty()) else {
        return Ok(None);
    };
    let mut above = layer.clone();
    only_above(&mut above, effect, layer);
    for t in times {
        // Nowhere to be seen it adds nothing.
        let own = filled(ctx, here, (id, &above), t, aspect)?;
        let own = own.filter(|a| a[0] < a[2] && a[1] < a[3]);
        all = match (all, own) {
            (Some(a), Some(b)) => Some(mish_effects::union(a, b)),
            (a, b) => a.or(b),
        };
    }
    Ok(all)
}

/// The other moments that the effects of layer `id` read. `at` gives what the effect `Id` gets at a
/// time, on the pixels of this place.
fn moments_of(
    ctx: &Ctx<'_>,
    chain: &Chain,
    mut at: impl FnMut(Id, Time, effects::Pixels) -> Result<Option<Arc<CompPlan>>, PlanError>,
) -> Result<Vec<Moments>, PlanError> {
    let mut out = Vec::new();
    for (v, rect) in chain.values().iter().zip(chain.inputs()) {
        let mut own = Vec::new();
        for t in mish_effects::moments(v) {
            ctx.layers.set(ctx.layers.get() + 1);
            if ctx.layers.get() > MAX_LAYERS {
                return Err(PlanError::TooManyLayers);
            }
            let Some(effect) = v.effect() else {
                continue;
            };
            own.extend(at(effect, t, *rect)?.map(|c| (t, c)));
        }
        out.push(own);
    }
    Ok(out)
}

/// Plans what is asked for once for a `key`: effects that read effects that read other moments
/// would be planned without end.
fn planned_once(
    ctx: &Ctx<'_>,
    key: u64,
    depth: usize,
    make: impl FnOnce() -> Result<Option<Arc<CompPlan>>, PlanError>,
) -> Result<Option<Arc<CompPlan>>, PlanError> {
    ctx.enter(depth)?;
    let known = ctx.maps.borrow().get(&key).cloned();
    if let Some((comp, levels)) = known {
        // As in `nested_comp`.
        ctx.enter(depth + levels)?;
        return Ok(comp);
    }
    let outside = ctx.deepest.replace(depth);
    let comp = make()?;
    let levels = ctx.deepest.get() - depth;
    ctx.deepest.set(outside.max(depth + levels));
    ctx.maps.borrow_mut().insert(key, (comp.clone(), levels));
    Ok(comp)
}

/// Layer `id` at another time `t`, with the effects above `effect`, on the pixels of `rect`. `now` is
/// its place there.
#[allow(clippy::too_many_arguments)]
fn plan_moment(
    ctx: &Ctx<'_>,
    (id, layer): (Id, &Layer),
    per: &Motion<'_>,
    (effect, t): (Id, Time),
    now: Affine,
    opacity: f64,
    rect: effects::Pixels,
    depth: usize,
    (f, comp_par): (f64, f64),
) -> Result<Option<Arc<CompPlan>>, PlanError> {
    let comp = &*ctx.at(per.at.0, t)?;
    let Some(then) = comp.layers.get(&id).filter(|l| is_active(l, t)) else {
        return Ok(None);
    };
    let mut then = then.clone();
    then.switches.adjustment = false;
    only_above(&mut then, effect, layer);
    let size = effects::size_of(rect);
    let frame = per.frame.at(t);
    let mut k = Key::new();
    k.str("moment");
    k.u64(per.at.0.0);
    k.u64(id.0);
    for e in &then.effects {
        k.u64(e.id.0);
    }
    k.f64s(&now);
    k.f64s(&[opacity]);
    for v in rect {
        k.u64(v as u64);
    }
    frame.key(&mut k);
    planned_once(ctx, k.finish(), depth, || {
        let now = (now, opacity, t);
        let motion = Motion {
            at: (per.at.0, comp),
            frame: &frame,
            now,
            all: vec![now],
            moment: per.moment,
        };
        let plain = ctx.plain([rect[0], rect[1]].map(|v| v as i32 as u32));
        let ops = plan_layer_body(
            ctx, id, &then, &motion, plain, None, depth, f, comp_par, size,
        )?;
        Ok((!ops.is_empty()).then(|| Arc::new(ctx.comp(id, size, [0.0; 4], ops))))
    })
}

/// All that is below the adjustment layer `id` at another time `t`, with its effects above `effect`,
/// on the pixels of `rect`.
fn plan_moment_below(
    ctx: &Ctx<'_>,
    (id, layer): (Id, &Layer),
    per: &Motion<'_>,
    (effect, t): (Id, Time),
    corner: [i64; 2],
    rect: effects::Pixels,
    depth: usize,
) -> Result<Option<Arc<CompPlan>>, PlanError> {
    let comp = &*ctx.at(per.at.0, t)?;
    let then = comp.layers.get(&id).filter(|l| is_active(l, t));
    let (Some(then), Some(ground)) = (then, per.frame.ground) else {
        return Ok(None);
    };
    let mut then = then.clone();
    only_above(&mut then, effect, layer);
    let size = effects::size_of(rect);
    let start = [rect[0], rect[1]];
    let by = moved([0, 1].map(|i| (corner[i] - start[i]) as f64));
    let mut frame = per.frame.at(t);
    frame.now = Outer {
        to_render: compose(&by, &frame.now.to_render),
        origin: start.map(|v| v as i32 as u32),
        view: size,
        ..frame.now
    };
    let mut k = Key::new();
    k.str("below");
    k.u64(per.at.0.0);
    k.u64(id.0);
    for e in &then.effects {
        k.u64(e.id.0);
    }
    frame.key(&mut k);
    k.f64s(&per.now.0);
    // What is there looks around itself, too, and not after this layer but beside it.
    let around = ctx.reach.replace(0.0);
    let made = planned_once(ctx, k.finish(), depth, || {
        let mut ops = Vec::new();
        let below = drawn_layers(ctx, comp, t).take_while(|(l, _)| *l != id);
        for (l, own) in below {
            for mut op in plan_layer(ctx, (per.at.0, comp), l, own, &frame, depth)? {
                op.row = l;
                ops.push(op);
            }
        }
        let below = Arc::new(ctx.comp(per.at.0, size, ground, ops));
        if then.effects.is_empty() {
            return Ok(Some(below));
        }
        let now = (compose(&by, &per.now.0), 1.0, t);
        let motion = Motion {
            at: (per.at.0, comp),
            frame: &frame,
            now,
            all: vec![now],
            moment: per.moment,
        };
        let Some(e) = plan_adjustment(ctx, (id, &then), &motion, start, None, size, depth)? else {
            return Ok(Some(below));
        };
        let to = e.steps.last().map_or(e.from, |s| s.rect);
        let mut op = LayerPlan {
            key: 0,
            layer: id,
            row: id,
            source: SourcePlan::Effects(Box::new(e.over(below))),
            samples: in_place(to, start),
            masks: None,
            adjustment: false,
            effects: None,
            blend: ctx.plain(start.map(|v| v as i32 as u32)),
            matte: None,
        };
        op.rekey();
        Ok(Some(Arc::new(ctx.comp(id, size, [0.0; 4], vec![op]))))
    });
    ctx.reach.set(ctx.reach.get().max(around));
    made
}

/// The pictures of other layers that the effects of layer `id` read. `area` is what that one
/// fills.
fn maps_of(
    ctx: &Ctx<'_>,
    id: Id,
    per: &Motion<'_>,
    chain: &Chain,
    area: Option<Rect>,
    depth: usize,
) -> Result<Vec<Option<MapPlan>>, PlanError> {
    let mut out = Vec::new();
    for v in chain.values() {
        if let Some(chosen) = v.objects() {
            out.push(plan_objects(ctx, id, v, chosen, per, area));
            continue;
        }
        let Some(other) = Step::reads_layer(v) else {
            out.push(None);
            continue;
        };
        let map = plan_map(ctx, (id, other), v, per, &chain.map, area, depth + 1)?;
        out.push(map);
    }
    Ok(out)
}

/// The objects that an effect of layer `id` wants to see, stretched over the layer.
fn plan_objects(
    ctx: &Ctx<'_>,
    id: Id,
    values: &mish_effects::Values,
    chosen: mish_effects::Chosen<'_>,
    per: &Motion<'_>,
    area: Option<Rect>,
) -> Option<MapPlan> {
    let (comp, t) = (per.at.1, per.now.2);
    let layer = comp.layers.get(&chosen.layer.unwrap_or(id))?;
    let LayerKind::Footage { item } = &layer.kind else {
        return None;
    };
    let ItemKind::Footage(fp) = &ctx.project.items.get(item)?.kind else {
        return None;
    };
    let m = fp.meta.as_ref().filter(|m| m.has_video)?;
    let area = area.filter(|a| a.width() > 0.0 && a.height() > 0.0)?;
    if !is_active(layer, t) {
        return None;
    }
    let colors = mish_effects::shows_colours(values);
    let mut reading = Key::new();
    reading.str(&format!("{fp:?}"));
    // How much of a pixel something covers is a number and no colour.
    let (conversion, linearize) = match &ctx.color {
        _ if !colors => (None, false),
        WorkingColor::Unmanaged { linear } => (None, *linear),
        WorkingColor::Managed { space, .. } if space == PICTURES => (None, false),
        WorkingColor::Managed { config, space } => {
            let conversion = Conversion::Spaces {
                config: config.clone(),
                from: PICTURES.to_owned(),
                to: space.clone(),
            };
            (Some(conversion), false)
        }
    };
    let frame = FootagePlan {
        item: *item,
        reading: reading.finish(),
        seconds: source_seconds(layer, t),
        alpha: AlphaMode::Ignore,
        conversion,
        linearize,
        objects: Some(Arc::new(Wanted {
            set: chosen.set.to_owned(),
            ids: ids_of(chosen.names),
            colors,
        })),
    };
    let whole = [m.width, m.height];
    // No finer than the composition is drawn.
    let k = made_of(ctx, whole).1 / f64::from(ctx.settings.downsample.max(1));
    let size = whole.map(|v| ((f64::from(v) * k).ceil() as u32).max(1));
    let ops = vec![frame_over(id, k, frame, 1.0)];
    let mut key = Key::new();
    key.str("objects");
    key.u64(ops[0].key);
    key.u64(size[0].into());
    key.u64(size[1].into());
    // Eight bits would round an edge.
    let made = CompPlan::new(key.finish(), id, size, [0.0; 4], ops, Depth::ThirtyTwo);
    let [w, h] = whole.map(|v| f64::from(v) * k);
    let to = compose(
        &scale_affine_xy(w / area.width(), h / area.height()),
        &moved([-area.x0, -area.y0]),
    );
    Some(MapPlan {
        comp: Arc::new(made),
        to,
    })
}

/// What each of these effects of layer `id` hears.
fn sounds_of(
    ctx: &Ctx<'_>,
    id: Id,
    per: &Motion<'_>,
    values: &[mish_effects::Values],
) -> Result<Vec<Vec<Heard>>, PlanError> {
    let mut out = Vec::new();
    for v in values {
        let mut own = Vec::new();
        if let Some(l) = mish_effects::heard(v) {
            let at = (per.at.0, l.layer.unwrap_or(id));
            hear(ctx, at, per.now.2, Heard::default(), 0, &mut own)?;
        }
        out.push(own);
    }
    Ok(out)
}

/// The footage that is heard of a layer at the time `t`: its own, or that of the layers in its
/// composition, as loud as they are. If the sound of the layer itself is on does not count: one
/// may be there for its picture alone. `so` is how it is heard from outside.
fn hear(
    ctx: &Ctx<'_>,
    (here, id): (Id, Id),
    t: Time,
    so: Heard,
    depth: usize,
    out: &mut Vec<Heard>,
) -> Result<(), PlanError> {
    ctx.enter(depth)?;
    ctx.layers.set(ctx.layers.get() + 1);
    if ctx.layers.get() > MAX_LAYERS {
        return Err(PlanError::TooManyLayers);
    }
    let comp = ctx.at(here, t)?;
    let Some(layer) = comp.layers.get(&id) else {
        return Ok(());
    };
    let of = match &layer.kind {
        LayerKind::Footage { item } | LayerKind::Comp { item } => *item,
        _ => return Ok(()),
    };
    let source = |t: i64| ctx.source_time(here, id, layer, Time(t)).as_seconds_f64();
    // How fast it goes, by where it is a two hundredth of a second before and after.
    let near = mish_core::time::FLICKS_PER_SECOND / 200;
    let speed = (source(t.0.saturating_add(near)) - source(t.0.saturating_sub(near))) * 100.0;
    let there = [layer.in_point, layer.out_point]
        .map(|end| Time(end.0.saturating_sub(t.0)).as_seconds_f64());
    let level = layer.props.get(&mish_core::property::path(&[
        props::AUDIO,
        props::AUDIO_LEVELS,
    ]));
    let level = level.map(|p| value_at(p, layer_time(layer, t)));
    let Some(so) = so.through(there, level.as_ref(), speed) else {
        return Ok(());
    };
    let now = source(t.0);
    match &layer.kind {
        LayerKind::Footage { .. } => {
            let Some(ItemKind::Footage(f)) = ctx.project.items.get(&of).map(|i| &i.kind) else {
                return Ok(());
            };
            out.push(so.of(of, f, now));
        }
        _ => {
            let inner = time_from_seconds(now);
            let nested = ctx.at(of, inner)?;
            let solo = nested.layers.values().any(|l| l.switches.solo);
            for (id, l) in nested.layers_in_order() {
                if l.switches.audio && (!solo || l.switches.solo) {
                    hear(ctx, (of, id), inner, so.clone(), depth + 1, out)?;
                }
            }
        }
    }
    Ok(())
}

/// The other layer that an effect of `layer` reads at layer time `tau`.
fn read_by(layer: &Layer, e: &Effect, tau: Time) -> Option<Id> {
    let d = mish_effects::find(&e.kind).filter(|_| e.enabled)?;
    d.param(mish_effects::PLACE.id)?;
    let is_layer = |p: &&mish_effects::Param| p.kind == mish_effects::ParamKind::Layer;
    let own = d.params.iter().find(is_layer)?;
    match value_at(layer.props.get(&Effect::prop(e.id, own.id))?, tau) {
        Value::Layer(other) => other,
        _ => None,
    }
}

/// If the effects of a layer read it again in the end, by way of others or not.
fn reads_itself(ctx: &Ctx<'_>, (at, comp): Here<'_>, id: Id, t: Time) -> bool {
    let mut all = ctx.readers.borrow_mut();
    let all = all.entry((at, t)).or_insert_with(|| {
        let of = |l: &Layer| {
            let tau = layer_time(l, t);
            let all = l.effects.iter().filter_map(|e| read_by(l, e, tau));
            all.collect::<Vec<_>>()
        };
        let all = comp.layers.iter().map(|(id, l)| (*id, of(l)));
        all.filter(|(_, l)| !l.is_empty()).collect()
    });
    let mut seen = HashSet::new();
    let mut next = vec![id];
    while let Some(l) = next.pop() {
        for o in all.get(&l).into_iter().flatten() {
            if *o == id {
                return true;
            }
            if seen.insert(*o) {
                next.push(*o);
            }
        }
    }
    false
}

/// The layer `other` alone, for an effect of layer `id` in the same composition. `map` leads from
/// that one to the picture of the effect. `None` if there is nothing of it at this time.
fn plan_map(
    ctx: &Ctx<'_>,
    (id, other): (Id, Id),
    values: &mish_effects::Values,
    per: &Motion<'_>,
    map: &Affine,
    area: Option<Rect>,
    depth: usize,
) -> Result<Option<MapPlan>, PlanError> {
    ctx.enter(depth)?;
    ctx.layers.set(ctx.layers.get() + 1);
    if ctx.layers.get() > MAX_LAYERS {
        return Err(PlanError::TooManyLayers);
    }
    let (here, frame) = (per.at, per.frame);
    let comp = here.1;
    // It is read even when its own video is off, as a track matte is.
    let all = (comp.layers.get(&id), comp.layers.get(&other));
    let (Some(own), Some(layer)) = all else {
        return Ok(None);
    };
    if !is_active(layer, frame.now.t) {
        return Ok(None);
    }
    let mut layer = layer.clone();
    // As it is, and not what it does to those below it.
    layer.switches.adjustment = false;
    // Layers in a circle: each is read without what it reads itself.
    if reads_itself(ctx, here, other, frame.now.t) {
        let tau = layer_time(&layer, frame.now.t);
        let all = layer.effects.iter();
        let kept = all.filter(|e| read_by(&layer, e, tau).is_none());
        layer.effects = kept.cloned().collect();
    }
    let f = f64::from(ctx.settings.downsample);
    let par = comp.settings.pixel_ratio();
    let (per, to, size, origin) = if values.choice(mish_effects::PLACE.id) == 1 {
        let to = placed(ctx, here, id, own, &frame.now).0;
        let per = motion_of(ctx, here, other, &layer, frame);
        (per, to, frame.now.view, frame.now.origin)
    } else {
        let aspect = aspect_of(ctx, &layer, par);
        let tau = layer_time(&layer, frame.now.t);
        let theirs = area_of_layer(ctx.project, &layer, tau, aspect);
        let (Some(area), Some(theirs)) = (area, theirs) else {
            return Ok(None);
        };
        let sides = [area.width(), area.height(), theirs.width(), theirs.height()];
        if !sides.iter().all(|v| v.is_finite() && *v > 0.0) {
            return Ok(None);
        }
        // As many pixels as this layer has in the picture of the effect, but not more than the
        // other one has: made larger it would be clear along its edges.
        // Nor much more than the whole composition, however large this layer is drawn; not than the
        // part of it that is drawn, or parts would have maps of their own.
        let whole = comp.settings.width.max(comp.settings.height);
        let most = (2.0 * f64::from(whole) / f).ceil().max(LEAST_MAP) as u32;
        let most = most.min(ctx.settings.largest);
        let has = match layer.kind {
            LayerKind::Text { .. } | LayerKind::Shape => [f64::INFINITY; 2],
            _ => [sides[2] / aspect / f, sides[3] / f].map(f64::floor),
        };
        let side = |i: usize, scale: f64| {
            let n = (sides[i] * scale).ceil().min(has[i]);
            let n = n.clamp(1.0, f64::from(most));
            if n.is_nan() { 1 } else { n as u32 }
        };
        let size = [side(0, map[0].hypot(map[3])), side(1, map[1].hypot(map[4]))];
        let [w, h] = size.map(f64::from);
        let over = |a: Rect| {
            let scale = scale_affine_xy(w / a.width(), h / a.height());
            compose(&scale, &moved([-a.x0, -a.y0]))
        };
        let now = (over(theirs), 1.0, frame.now.t);
        let per = Motion {
            at: here,
            frame,
            now,
            all: vec![now],
            moment: per.moment,
        };
        (per, over(area), size, [0, 0])
    };
    let place = |comp: Option<Arc<CompPlan>>| comp.map(|comp| MapPlan { comp, to });
    // Made once: layers that read layers that read layers would be planned without end.
    let mut k = Key::new();
    k.u64(here.0.0);
    k.u64(other.0);
    k.u64(size[0].into());
    k.u64(size[1].into());
    k.f64s(&per.now.0);
    frame.key(&mut k);
    let key = k.finish();
    let known = ctx.maps.borrow().get(&key).cloned();
    if let Some((comp, levels)) = known {
        // As in `nested_comp`.
        ctx.enter(depth + levels)?;
        return Ok(place(comp));
    }
    let outside = ctx.deepest.replace(depth);
    let plain = ctx.plain(origin);
    let ops = plan_layer_body(ctx, other, &layer, &per, plain, None, depth, f, par, size)?;
    let levels = ctx.deepest.get() - depth;
    ctx.deepest.set(outside.max(depth + levels));
    let comp = (!ops.is_empty()).then(|| Arc::new(ctx.comp(other, size, [0.0; 4], ops)));
    ctx.maps.borrow_mut().insert(key, (comp.clone(), levels));
    Ok(place(comp))
}

/// The plan of a layer with effects. `None` if none of them does anything.
#[allow(clippy::too_many_arguments)]
fn plan_with_effects(
    ctx: &Ctx<'_>,
    id: Id,
    layer: &Layer,
    per: &Motion<'_>,
    out: (BlendParams, &Option<Box<LayerPlan>>),
    depth: usize,
    (f, comp_par): (f64, f64),
    view: [u32; 2],
) -> Result<Option<Vec<LayerPlan>>, PlanError> {
    if layer.effects.iter().all(|e| !e.enabled) || layer.switches.adjustment {
        return Ok(None);
    }
    let (blend, matte) = out;
    let center = per.now.2;
    let tau = layer_time(layer, center);
    let aspect = aspect_of(ctx, layer, comp_par);
    let area = area_of_layer(ctx.project, layer, tau, aspect);
    let values = effects_of(ctx, per.at.1, layer, center, area);
    if values.is_empty() {
        return Ok(None);
    }
    let mut also = Vec::new();
    for v in &values {
        let own = (id, layer);
        also.push(filled_before(ctx, per.at.0, own, v, aspect)?);
    }
    let largest = ctx.settings.largest;
    let corner = corner_of(&blend);
    let place = Place {
        to_render: per.all.iter().map(|(m, _, _)| map_of(m)).collect(),
        view: view.map(f64::from),
    };
    let collapsed = layer.switches.collapse && matches!(layer.kind, LayerKind::Comp { .. });
    let chain = if collapsed {
        // Its layers are drawn at the size they have in the frame, and so are the effects.
        let map = compose(&moved(corner.map(|v| v as f64)), &per.now.0);
        let [x, y] = corner;
        let seen = [x, y, x + i64::from(view[0]), y + i64::from(view[1])];
        Chain::new(
            &values,
            &[],
            Space::Frame(map),
            None,
            effects::area_of(seen),
            largest,
        )
    } else {
        let scale = match layer.kind {
            LayerKind::Text { .. } | LayerKind::Shape => place.scale(),
            _ => [1.0 / (f * aspect), 1.0 / f],
        };
        let Some(seen) = place.seen() else {
            return Ok(Some(Vec::new()));
        };
        // And what the filter reads around it.
        let samples = samples_of(&per.all, scale.map(|s| 1.0 / s));
        let coarsest = samples.iter().map(|s| s.lod).fold(0.0, f64::max);
        let around = 4.0 * (coarsest.ceil() + 1.0).exp2();
        let seen = seen.inflate(around / scale[0], around / scale[1]);
        // Letters and shapes can be drawn as large as one likes, and with them all that the
        // effects read around them. Far larger than the frame nobody sees the difference.
        let largest = match layer.kind {
            LayerKind::Text { .. } | LayerKind::Shape => {
                effects::near(largest, view.map(f64::from))
            }
            _ => largest,
        };
        let fills = area.map(|a| [a.x0, a.y0, a.x1, a.y1]);
        let seen = [seen.x0, seen.y0, seen.x1, seen.y1];
        Chain::new(&values, &also, Space::Own(scale), fills, seen, largest)
    };
    let Some(mut chain) = chain else {
        return Ok(Some(Vec::new()));
    };
    // The layer alone, on the picture for the first effect.
    let unread = chain.without_unread();
    let (from, to) = (chain.from(), chain.to());
    let start = [from[0], from[1]];
    // Its place on a picture whose corner is at `start`.
    let own_place = |start: [i64; 2]| {
        if collapsed {
            let m = moved([0, 1].map(|i| (corner[i] - start[i]) as f64));
            (compose(&m, &per.now.0), per.now.1)
        } else {
            (compose(&moved(start.map(|v| -(v as f64))), &chain.map), 1.0)
        }
    };
    let inner = if collapsed {
        let m = moved([0, 1].map(|i| (corner[i] - start[i]) as f64));
        let to = |(p, o, t): &Placed| (compose(&m, p), *o, *t);
        Motion {
            at: per.at,
            frame: per.frame,
            now: to(&per.now),
            all: per.all.iter().map(to).collect(),
            moment: per.moment,
        }
    } else {
        let (map, opacity) = own_place(start);
        let now = (map, opacity, center);
        Motion {
            at: per.at,
            frame: per.frame,
            now,
            all: vec![now],
            moment: per.moment,
        }
    };
    let size = effects::size_of(from);
    let plain = ctx.plain(start.map(|v| v as i32 as u32));
    let ops = if unread {
        Vec::new()
    } else {
        plan_layer_alone(
            ctx, id, layer, &inner, plain, None, depth, f, comp_par, size,
        )?
    };
    let samples = if collapsed {
        in_place(to, corner)
    } else {
        let [sx, _, _, _, sy, _] = chain.map;
        let mut all = samples_of(&per.all, [1.0 / sx, 1.0 / sy]);
        for s in &mut all {
            s.inv[2] -= to[0] as f64;
            s.inv[5] -= to[1] as f64;
        }
        all
    };
    if samples.iter().all(|s| s.opacity <= 0.0) {
        return Ok(Some(Vec::new()));
    }
    let input = Arc::new(ctx.comp(id, size, [0.0; 4], ops));
    let maps = maps_of(ctx, id, per, &chain, area, depth)?;
    let sounds = sounds_of(ctx, id, per, chain.values())?;
    let moments = moments_of(ctx, &chain, |effect, t, rect| {
        let (map, opacity) = own_place([rect[0], rect[1]]);
        let (of, deeper) = ((effect, t), depth + 1);
        let own = (id, layer);
        plan_moment(ctx, own, per, of, map, opacity, rect, deeper, (f, comp_par))
    })?;
    let mut p = LayerPlan {
        key: 0,
        layer: id,
        row: id,
        source: SourcePlan::Effects(Box::new(chain.plan(
            Some(input),
            from,
            maps,
            moments,
            sounds,
            &effects::Paths {
                masks: &|one| vector::mask_paths(layer, tau, one),
                trail: &|effect, point, seconds| {
                    trail_of(layer, tau, (effect, point), seconds, half_frame(&values))
                },
            },
        ))),
        samples,
        masks: None,
        adjustment: false,
        effects: None,
        blend,
        matte: matte.clone(),
    };
    p.rekey();
    Ok(Some(vec![p]))
}

#[allow(clippy::too_many_arguments)]
fn plan_layer_body(
    ctx: &Ctx<'_>,
    id: Id,
    layer: &Layer,
    per: &Motion<'_>,
    blend: BlendParams,
    matte: Option<Box<LayerPlan>>,
    depth: usize,
    f: f64,
    comp_par: f64,
    view: [u32; 2],
) -> Result<Vec<LayerPlan>, PlanError> {
    let out = (blend, &matte);
    if let Some(p) = plan_with_effects(ctx, id, layer, per, out, depth, (f, comp_par), view)? {
        return Ok(p);
    }
    plan_layer_alone(ctx, id, layer, per, blend, matte, depth, f, comp_par, view)
}

/// What an adjustment layer does to the frame below it, if anything.
fn plan_adjustment(
    ctx: &Ctx<'_>,
    (id, layer): (Id, &Layer),
    per: &Motion<'_>,
    corner: [i64; 2],
    area: Option<Rect>,
    view: [u32; 2],
    depth: usize,
) -> Result<Option<Box<EffectsPlan>>, PlanError> {
    let (m, _, center) = &per.now;
    let tau = layer_time(layer, *center);
    let mut values = effects_of(ctx, per.at.1, layer, *center, area);
    if per.frame.ground.is_none() {
        // NOTE: below a layer of a collapsed composition are also those of the ones around it, which
        // are not known here at another time.
        values.retain(|v| mish_effects::moments(v).is_empty());
    }
    if values.is_empty() {
        return Ok(None);
    }
    let map = compose(&moved(corner.map(|v| v as f64)), m);
    let [x, y] = corner;
    let frame = [x, y, x + i64::from(view[0]), y + i64::from(view[1])];
    let seen = effects::area_of(frame);
    let Some(chain) = Chain::new(
        &values,
        &[],
        Space::Below(map),
        None,
        seen,
        ctx.settings.largest,
    ) else {
        return Ok(None);
    };
    ctx.reach.set(ctx.reach.get() + chain.reach);
    let maps = maps_of(ctx, id, per, &chain, area, depth)?;
    let moments = moments_of(ctx, &chain, |effect, t, rect| {
        // The first effect gets the frame as it is.
        let rect = if Some(effect) == values.first().and_then(|v| v.effect()) {
            frame
        } else {
            rect
        };
        let (own, of) = ((id, layer), (effect, t));
        plan_moment_below(ctx, own, per, of, corner, rect, depth + 1)
    })?;
    let sounds = sounds_of(ctx, id, per, chain.values())?;
    let paths = effects::Paths {
        masks: &|one| vector::mask_paths(layer, tau, one),
        trail: &|effect, point, seconds| {
            trail_of(layer, tau, (effect, point), seconds, half_frame(&values))
        },
    };
    Ok(Some(Box::new(
        chain.plan(None, frame, maps, moments, sounds, &paths),
    )))
}

/// A nested composition that moves while things move in it, drawn at several times while the
/// shutter is open: two movements against each other cancel out, which two blurs one after
/// the other would not. `None` if either stands still, for then those are the same.
///
/// The parts are added up in 32 bits, whatever the depth of the project is.
fn plan_moments(
    ctx: &Ctx<'_>,
    (id, layer): (Id, &Layer),
    per: &Motion<'_>,
    (blend, matte): (BlendParams, &Option<Box<LayerPlan>>),
    depth: usize,
    (f, comp_par): (f64, f64),
    view: [u32; 2],
) -> Result<Option<LayerPlan>, PlanError> {
    let LayerKind::Comp { item } = &layer.kind else {
        return Ok(None);
    };
    let n = per.all.len();
    // Pictures within pictures would multiply.
    if n < 2 || per.moment || layer.switches.collapse || layer.switches.adjustment {
        return Ok(None);
    }
    let nested = ctx.project.comp(*item).ok_or(PlanError::NoComp(*item))?;
    let s = &nested.settings;
    let [_, _, w, h] = region_pixels([s.width, s.height], None, ctx.settings.downsample);
    let aspect = s.pixel_ratio() / comp_par;
    let area = Rect::new(0.0, 0.0, f64::from(s.width) * aspect, f64::from(s.height));
    let (first, last) = (per.all[0].2.0 as f64, per.all[n - 1].2.0 as f64);
    let step = (last - first) / (n - 1) as f64;
    // The time in the composition where sample `i` begins.
    let begin = |i: usize| {
        let t = Time((first + step * (i as f64 - 0.5)).round() as i64);
        ctx.source_time(per.at.0, id, layer, t)
    };
    let far = way(&per.all, area, view);
    if far < MOMENT_STEP {
        return Ok(None);
    }
    let far = far.min(comp_way(ctx, *item, begin(0), begin(n)));
    let count = ((far / MOMENT_STEP).ceil() as usize)
        .min(MAX_MOMENTS)
        .min(n);
    if count < 2 {
        return Ok(None);
    }
    let place = Place {
        to_render: per.all.iter().map(|(m, _, _)| map_of(m)).collect(),
        view: view.map(f64::from),
    };
    let masks = if layer.masks.is_empty() {
        None
    } else {
        let to_layer = Map::scale_non_uniform(f * aspect, f);
        let tau = layer_time(layer, per.now.2);
        vector::plan_masks(layer, tau, &place, Some(area), Some(to_layer)).map(Box::new)
    };
    let t = time_from_seconds(source_seconds(layer, per.now.2));
    let mut ops = Vec::new();
    for i in 0..count {
        let (from, to) = (n * i / count, n * (i + 1) / count);
        let mut samples = samples_of(&per.all[from..to], [f * aspect, f]);
        for s in &mut samples {
            s.opacity *= (to - from) as f64 / n as f64;
        }
        if samples.iter().all(|s| s.opacity <= 0.0) {
            continue;
        }
        let part = Some((begin(from), begin(to)));
        let source = if w.max(h) <= ctx.settings.largest {
            SourcePlan::Comp(nested_comp(ctx, (*item, t, None, part), depth + 1)?)
        } else {
            match plan_tiled(ctx, (*item, t, part), [w, h], &samples, view, depth + 1)? {
                Some(p) => SourcePlan::Tiled(Box::new(p)),
                // Out of sight for this part of the time.
                None => continue,
            }
        };
        let mut op = LayerPlan {
            key: 0,
            layer: id,
            row: id,
            source,
            samples,
            masks: masks.clone(),
            adjustment: false,
            effects: None,
            blend: BlendParams {
                origin: blend.origin,
                ..BlendParams::new(BlendMode::AlphaAdd)
            },
            matte: None,
        };
        op.blend.clamp = false;
        op.blend.quantize8 = false;
        op.rekey();
        ops.push(op);
    }
    let mut k = Key::new();
    k.str("moments");
    k.u64(view[0].into());
    k.u64(view[1].into());
    for op in &ops {
        k.u64(op.key);
    }
    let sum = CompPlan::new(k.finish(), id, view, [0.0; 4], ops, Depth::ThirtyTwo);
    let mut p = LayerPlan {
        key: 0,
        layer: id,
        row: id,
        source: SourcePlan::Comp(Arc::new(sum)),
        samples: vec![Sample {
            inv: AFFINE_ID,
            opacity: 1.0,
            lod: 0.0,
        }],
        masks: None,
        adjustment: false,
        effects: None,
        blend,
        matte: matte.clone(),
    };
    p.rekey();
    Ok(Some(p))
}

/// The plan of a layer without its effects.
#[allow(clippy::too_many_arguments)]
fn plan_layer_alone(
    ctx: &Ctx<'_>,
    id: Id,
    layer: &Layer,
    per: &Motion<'_>,
    blend: BlendParams,
    matte: Option<Box<LayerPlan>>,
    depth: usize,
    f: f64,
    comp_par: f64,
    view: [u32; 2],
) -> Result<Vec<LayerPlan>, PlanError> {
    let out = (blend, &matte);
    if let Some(p) = plan_moments(ctx, (id, layer), per, out, depth, (f, comp_par), view)? {
        return Ok(vec![p]);
    }
    let center = per.now.2;
    // Horizontal stretch of source pixels in composition pixels (pixel aspect ratios).
    let mut aspect = 1.0;
    let place = Place {
        to_render: per.all.iter().map(|(m, _, _)| map_of(m)).collect(),
        view: view.map(f64::from),
    };
    // The maps of shapes come with their picture.
    let mut own_maps = None;
    // Where in the layer its picture is, if that is known.
    let mut area = None;
    let (source, src_scale) = match &layer.kind {
        LayerKind::Solid {
            color,
            width,
            height,
        } => {
            let [r, g, b] = working_color(ctx, [color[0], color[1], color[2]]);
            let a = color[3].clamp(0.0, 1.0);
            area = Some(Rect::new(0.0, 0.0, f64::from(*width), f64::from(*height)));
            (
                SourcePlan::Solid {
                    color: [r * a, g * a, b * a, a],
                    width: f64::from(*width),
                    height: f64::from(*height),
                },
                1.0,
            )
        }
        LayerKind::Comp { item } => {
            let simple = blend.mode == BlendMode::Normal
                && blend.matte.is_none()
                && !blend.preserve_transparency
                && !layer.switches.adjustment
                && layer.masks.is_empty();
            let nested = ctx.project.comp(*item).ok_or(PlanError::NoComp(*item))?;
            let stretch = nested.settings.pixel_ratio() / comp_par;
            if layer.switches.collapse {
                let to = Outer {
                    to_render: AFFINE_ID,
                    opacity: 1.0,
                    t: center,
                    origin: blend.origin,
                    view,
                };
                let of = (per.at.0, id, layer);
                let all = per.all.iter().map(|p| within(ctx, of, p, stretch, &to));
                let inner = Frame {
                    now: within(ctx, of, &per.now, stretch, &to),
                    blur: Blur::Samples(all.collect()),
                    moment: per.moment,
                    ground: None,
                };
                let now = ctx.at(*item, inner.now.t)?;
                let children = plan_layers(ctx, (*item, &now), &inner, depth + 1)?;
                if simple {
                    // Children blend straight into this composition.
                    return Ok(children);
                }
                (SourcePlan::Group(children), 0.0)
            } else {
                let t = time_from_seconds(source_seconds(layer, center));
                let s = &nested.settings;
                aspect = stretch;
                let wide = f64::from(s.width) * aspect;
                area = Some(Rect::new(0.0, 0.0, wide, f64::from(s.height)));
                let [_, _, w, h] =
                    region_pixels([s.width, s.height], None, ctx.settings.downsample);
                let source = if w.max(h) <= ctx.settings.largest {
                    SourcePlan::Comp(nested_comp(ctx, (*item, t, None, None), depth + 1)?)
                } else {
                    let samples = samples_of(&per.all, [f * aspect, f]);
                    match plan_tiled(ctx, (*item, t, None), [w, h], &samples, view, depth + 1)? {
                        Some(p) => SourcePlan::Tiled(Box::new(p)),
                        // Out of sight, but a matte or an adjustment still counts.
                        None => SourcePlan::Solid {
                            color: [0.0; 4],
                            width: 0.0,
                            height: 0.0,
                        },
                    }
                };
                (source, f)
            }
        }
        LayerKind::Footage { item } => {
            let Some(ItemKind::Footage(fp)) = ctx.project.items.get(item).map(|i| &i.kind) else {
                return Ok(Vec::new());
            };
            // Only heard, not seen.
            if fp.meta.as_ref().is_some_and(|m| !m.has_video) {
                return Ok(Vec::new());
            }
            aspect = fp.pixel_ratio() / comp_par;
            area = fp.meta.as_ref().map(|m| {
                let wide = f64::from(m.width) * aspect;
                Rect::new(0.0, 0.0, wide, f64::from(m.height))
            });
            let (conversion, linearize) = match (&ctx.color, &fp.color_space) {
                (WorkingColor::Managed { config, space }, Some(from)) if from != space => (
                    Some(Conversion::Spaces {
                        config: config.clone(),
                        from: from.clone(),
                        to: space.clone(),
                    }),
                    false,
                ),
                (WorkingColor::Unmanaged { linear: true }, _) => (None, true),
                _ => (None, false),
            };
            let reading = {
                let mut k = Key::new();
                k.str(&format!("{fp:?}"));
                k.finish()
            };
            let at = |seconds| FootagePlan {
                item: *item,
                reading,
                seconds,
                alpha: fp.alpha,
                conversion: conversion.clone(),
                linearize,
                objects: None,
            };
            let (mixed, slow) = if layer.switches.frame_blend {
                mixed_frames(layer, fp, center, per.at.1.settings.frame_rate)
            } else {
                (Vec::new(), false)
            };
            match &fp.meta {
                Some(m) if !mixed.is_empty() => {
                    let size = [m.width, m.height];
                    match mixed[..] {
                        // What goes by faster is mixed: there is no frame to be made.
                        [(a, _), (b, part)] if layer.switches.frame_motion && slow => {
                            plan_between(ctx, id, size, [at(a), at(b)], part)
                        }
                        _ => {
                            let frames = mixed.into_iter().map(|(s, part)| (at(s), part));
                            plan_mixed(ctx, id, size, frames)
                        }
                    }
                }
                _ => (SourcePlan::Footage(at(source_seconds(layer, center))), 1.0),
            }
        }
        LayerKind::Text { .. } => {
            let linear = matches!(ctx.color, WorkingColor::Unmanaged { linear: true });
            let tau = layer_time(layer, center);
            let conversion = match &ctx.color {
                WorkingColor::Managed { config, space } if space != PICTURES => {
                    Some(Conversion::Spaces {
                        config: config.clone(),
                        from: PICTURES.to_owned(),
                        to: space.clone(),
                    })
                }
                _ => None,
            };
            let now = mish_anim::text::shown(layer, tau);
            let LayerKind::Text { text, .. } = &now.kind else {
                return Ok(Vec::new());
            };
            let planned = vector::plan_text(&now, text, tau, &place, linear, conversion);
            let Some((plan, maps)) = planned else {
                return Ok(Vec::new());
            };
            own_maps = Some((plan.grid.to_px.inverse(), maps));
            (SourcePlan::Shapes(Box::new(plan)), 1.0)
        }
        LayerKind::Shape => {
            let linear = matches!(ctx.color, WorkingColor::Unmanaged { linear: true });
            let tau = layer_time(layer, center);
            let Some((plan, maps)) = vector::plan_shapes(layer, tau, &place, linear) else {
                return Ok(Vec::new());
            };
            own_maps = Some((plan.grid.to_px.inverse(), maps));
            (SourcePlan::Shapes(Box::new(plan)), 1.0)
        }
        // Nulls, cameras and lights never draw. 3D models arrive with their phase
        // (docs/PARITY.md).
        _ => return Ok(Vec::new()),
    };
    // From the source to the layer, for the masks.
    let to_layer = match &own_maps {
        Some((to_layer, _)) => Some(*to_layer),
        None if src_scale == 0.0 => None,
        None => Some(Map::scale_non_uniform(src_scale * aspect, src_scale)),
    };
    let masks = if layer.masks.is_empty() {
        None
    } else {
        let tau = layer_time(layer, center);
        vector::plan_masks(layer, tau, &place, area, to_layer).map(Box::new)
    };
    let samples: Vec<Sample> = if let Some((_, maps)) = &own_maps {
        let each = maps.iter().zip(&per.all);
        each.filter(|(m, _)| m.is_finite())
            .map(|(m, (_, opacity, _))| Sample {
                inv: affine_from(*m),
                opacity: *opacity,
                lod: 0.0,
            })
            .collect()
    } else if src_scale == 0.0 {
        // A group is already in render pixels.
        vec![Sample {
            inv: AFFINE_ID,
            opacity: 1.0,
            lod: 0.0,
        }]
    } else {
        samples_of(&per.all, [src_scale * aspect, src_scale])
    };
    if samples.is_empty() || samples.iter().all(|s| s.opacity <= 0.0) && !layer.switches.adjustment
    {
        return Ok(Vec::new());
    }
    let effects = if layer.switches.adjustment {
        plan_adjustment(ctx, (id, layer), per, corner_of(&blend), area, view, depth)?
    } else {
        None
    };
    let mut p = LayerPlan {
        key: 0,
        layer: id,
        row: id,
        source,
        samples,
        masks,
        adjustment: layer.switches.adjustment,
        effects,
        blend,
        matte,
    };
    p.rekey();
    Ok(vec![p])
}

/// Frames of a sped up video that are mixed at most.
const MIXED: usize = 8;

/// The frames that a video whose frames are blended shows at `t`, by their middle in seconds of
/// the file, and how much of each. Nothing if it is one frame alone. Says also if `t` lies between
/// two frames, and not over several.
fn mixed_frames(layer: &Layer, f: &Footage, t: Time, comp: FrameRate) -> (Vec<(f64, f64)>, bool) {
    let Some(m) = f.meta.as_ref().filter(|m| !m.still && m.frames > 1) else {
        return (Vec::new(), false);
    };
    // NOTE: of a file whose frames take different times only the mean rate is known here. There
    // two that are the same may be mixed, which is no worse than one of them.
    let rate = f.rate().unwrap_or(m.frame_rate).as_f64();
    let rate = if f.fields == FieldMode::Off || f.film().is_some() {
        rate
    } else {
        2.0 * rate
    };
    let at = |t: Time| source_seconds(layer, t) * rate;
    let frame = comp.frame_to_time(1).0 - comp.frame_to_time(0).0;
    let (now, next) = (at(t), at(Time(t.0.saturating_add(frame))));
    let step = (next - now).abs();
    if !(now.is_finite() && step.is_finite() && rate > 0.0) {
        return (Vec::new(), false);
    }
    let middle = |n: f64| (n + 0.5) / rate;
    // Up to there the two around it are still nearly all.
    if step >= 1.5 {
        // All that goes by until the next frame. Those before the beginning are not there.
        let count = (step.round() as usize).clamp(2, MIXED);
        let way = (next - now) / count as f64;
        let of = |i: usize| middle((now + way * i as f64 + 1e-3).floor().max(0.0));
        let all = (0..count).map(|i| (of(i), 1.0 / count as f64)).collect();
        return (all, false);
    }
    let first = (now + 1e-3).floor();
    let part = now - first;
    if part < 2e-3 || first < 0.0 {
        return (Vec::new(), false);
    }
    let two = vec![(middle(first), 1.0 - part), (middle(first + 1.0), part)];
    (two, true)
}

/// How large a picture is made of a video of `size`, and how many of its pixels there are to one
/// of the video.
fn made_of(ctx: &Ctx<'_>, size: [u32; 2]) -> ([u32; 2], f64) {
    let long = f64::from(size[0].max(size[1]).max(1));
    let k = (f64::from(ctx.settings.largest) / long).min(1.0);
    let size = size.map(|v| ((f64::from(v) * k).round() as u32).max(1));
    (size, k)
}

/// A frame of a video in a picture of its own.
fn frame_over(id: Id, k: f64, frame: FootagePlan, part: f64) -> LayerPlan {
    let mut op = LayerPlan {
        key: 0,
        layer: id,
        row: id,
        source: SourcePlan::Footage(frame),
        samples: samples_of(&[(AFFINE_ID, part, Time(0))], [k, k]),
        masks: None,
        adjustment: false,
        effects: None,
        blend: BlendParams::new(BlendMode::AlphaAdd),
        matte: None,
    };
    op.blend.clamp = false;
    op.blend.quantize8 = false;
    op.rekey();
    op
}

/// The frame that would be between these two, `part` of the way to the second, and how large a
/// pixel of it is in the video.
fn plan_between(
    ctx: &Ctx<'_>,
    id: Id,
    size: [u32; 2],
    frames: [FootagePlan; 2],
    part: f64,
) -> (SourcePlan, f64) {
    let (size, k) = made_of(ctx, size);
    let [first, next] = frames.map(|f| {
        let ops = vec![frame_over(id, k, f, 1.0)];
        Arc::new(ctx.comp(id, size, [0.0; 4], ops))
    });
    let linear = !matches!(ctx.color, WorkingColor::Unmanaged { linear: false });
    let plan = effects::between(first, next, part, linear);
    (SourcePlan::Effects(Box::new(plan)), 1.0 / k)
}

/// Frames of a video of `size` laid together, each with its part, and how large a pixel of that is
/// in the video.
fn plan_mixed(
    ctx: &Ctx<'_>,
    id: Id,
    size: [u32; 2],
    frames: impl Iterator<Item = (FootagePlan, f64)>,
) -> (SourcePlan, f64) {
    let (size, k) = made_of(ctx, size);
    let ops: Vec<_> = frames.map(|(f, part)| frame_over(id, k, f, part)).collect();
    let mut key = Key::new();
    key.str("mixed");
    for op in &ops {
        key.u64(op.key);
    }
    key.u64(size[0].into());
    key.u64(size[1].into());
    // Parts of eight bits would each be rounded.
    let sum = CompPlan::new(key.finish(), id, size, [0.0; 4], ops, Depth::ThirtyTwo);
    (SourcePlan::Comp(Arc::new(sum)), 1.0 / k)
}

impl LayerPlan {
    /// Several layers drawn together as one, for a layer that needs them as its matte.
    fn group(layer: Id, plans: Vec<LayerPlan>, like: BlendParams) -> LayerPlan {
        let mut p = LayerPlan {
            key: 0,
            layer,
            row: layer,
            source: SourcePlan::Group(plans),
            samples: vec![Sample {
                inv: AFFINE_ID,
                opacity: 1.0,
                lod: 0.0,
            }],
            masks: None,
            adjustment: false,
            effects: None,
            blend: BlendParams {
                mode: BlendMode::Normal,
                matte: None,
                preserve_transparency: false,
                ..like
            },
            matte: None,
        };
        p.rekey();
        p
    }

    fn rekey(&mut self) {
        let mut k = Key::new();
        k.u64(self.layer.0);
        source_key(&self.source, &mut k);
        for s in &self.samples {
            k.f64s(&s.inv);
            k.f64s(&[s.opacity, s.lod]);
        }
        k.u64(self.masks.as_ref().map_or(0, |m| m.full_key()));
        k.u64(u64::from(self.adjustment));
        if let Some(e) = &self.effects {
            k.u64(e.key);
        }
        k.u64(self.blend.mode.index().into());
        k.u64(self.blend.seed.into());
        if matches!(
            self.blend.mode,
            BlendMode::Dissolve | BlendMode::DancingDissolve
        ) {
            for v in self.blend.origin {
                k.u64(v.into());
            }
        }
        k.u64(u64::from(self.blend.preserve_transparency));
        k.u64(u64::from(self.blend.clamp) | u64::from(self.blend.quantize8) << 1);
        k.u64(self.blend.matte.map_or(9, |m| m as u64));
        if let Some(m) = &self.matte {
            k.u64(m.key);
        }
        self.key = k.finish();
    }
}

fn source_key(s: &SourcePlan, k: &mut Key) {
    match s {
        SourcePlan::Solid {
            color,
            width,
            height,
        } => {
            k.u64(1);
            k.f64s(color);
            k.f64s(&[*width, *height]);
        }
        SourcePlan::Comp(c) => {
            k.u64(2);
            k.u64(c.key);
        }
        SourcePlan::Tiled(t) => {
            k.u64(7);
            k.u64(t.key);
        }
        SourcePlan::Footage(f) => {
            k.u64(3);
            k.u64(f.item.0);
            k.u64(f.reading);
            k.f64s(&[f.seconds]);
            k.u64(f.alpha as u64);
            k.u64(u64::from(f.linearize));
            if let Some(w) = &f.objects {
                k.str("objects");
                k.str(&w.set);
                k.u64(w.colors.into());
                k.u64(w.ids.len() as u64);
                for id in &w.ids {
                    k.u64((*id).into());
                }
            }
            if let Some(c) = &f.conversion {
                k.str(&format!("{c:?}"));
            }
        }
        SourcePlan::Group(ops) => {
            k.u64(4);
            for o in ops {
                k.u64(o.key);
            }
        }
        SourcePlan::Shapes(s) => {
            k.u64(6);
            k.u64(s.key);
        }
        SourcePlan::Effects(e) => {
            k.u64(8);
            k.u64(e.key);
        }
    }
}
