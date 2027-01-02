// SPDX-License-Identifier: GPL-3.0-only
//! Text of an SVG file: as text layers where they set it just as the file does, and as
//! outlines elsewhere.

use super::draft::{Body, Carry, Draft, Part, Reader, Words};
use super::{What, paint};
use mish_core::layer::props;
use mish_core::letters::{Letters, Own};
use mish_core::value::Value;
use mish_text::{DEFAULT_FONT, FontFile, Kind, Matched, Slant};
use mish_vector::kurbo::{Affine, Point};
use std::collections::HashMap;
use std::ops::Range;
use std::sync::{Mutex, MutexGuard, PoisonError};
use usvg::{FontFamily, FontKey};

/// A font that usvg was given.
#[derive(Clone)]
struct Given {
    /// As projects store it.
    name: String,
    file: FontFile,
    /// It is the one that was asked for, in its style.
    right: bool,
}

/// Gives usvg the fonts that text layers use, and remembers which ones.
#[derive(Default)]
pub(super) struct Fonts(Mutex<Found>);

#[derive(Default)]
struct Found {
    all: Vec<Given>,
    asked: HashMap<usvg::Font, usize>,
}

impl Fonts {
    fn found(&self) -> MutexGuard<'_, Found> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The font for `font`, by its number.
    fn of(&self, font: &usvg::Font) -> Option<usize> {
        let mut found = self.found();
        if let Some(i) = found.asked.get(font) {
            return Some(*i);
        }
        let given = given(font)?;
        let i = found.keep(given);
        found.asked.insert(font.clone(), i);
        Some(i)
    }

    fn get(&self, i: usize) -> Option<Given> {
        self.found().all.get(i).cloned()
    }
}

impl Found {
    fn keep(&mut self, g: Given) -> usize {
        let same =
            |h: &Given| h.name == g.name && h.file.name() == g.file.name() && h.right == g.right;
        if let Some(i) = self.all.iter().position(same) {
            return i;
        }
        self.all.push(g);
        self.all.len() - 1
    }
}

/// The first of the families that is here, or the font of the program.
fn given(font: &usvg::Font) -> Option<Given> {
    use usvg::{FontStretch as W, FontStyle};
    let slant = match font.style() {
        FontStyle::Normal => Slant::Upright,
        FontStyle::Italic => Slant::Italic,
        FontStyle::Oblique => Slant::Oblique,
    };
    let width = match font.stretch() {
        W::UltraCondensed => 50.0,
        W::ExtraCondensed => 62.5,
        W::Condensed => 75.0,
        W::SemiCondensed => 87.5,
        W::Normal => 100.0,
        W::SemiExpanded => 112.5,
        W::Expanded => 125.0,
        W::ExtraExpanded => 150.0,
        W::UltraExpanded => 200.0,
    };
    let named = |name: &str| mish_text::matching(name, f32::from(font.weight()), width, slant);
    // The axes of the weight, the width and the slant are always there and say these again. Any
    // other one, or another weight than that of the style, is nothing that a layer can say.
    let own = font.variations().iter().all(|v| match &v.tag {
        b"wght" => v.value == f32::from(font.weight()),
        b"wdth" => (v.value - width).abs() < 0.1,
        b"ital" => slant == Slant::Italic && v.value == 1.0,
        b"slnt" => slant == Slant::Oblique && v.value == -12.0,
        _ => false,
    });
    let of = |m: Matched, right: bool| Given {
        right: right && m.exact && own,
        name: m.name,
        file: m.file,
    };
    for family in font.families() {
        let found = match family {
            FontFamily::Named(n) => named(n),
            FontFamily::Serif => mish_text::family_of(Kind::Serif).and_then(|n| named(&n)),
            FontFamily::SansSerif => mish_text::family_of(Kind::SansSerif).and_then(|n| named(&n)),
            FontFamily::Monospace => mish_text::family_of(Kind::Monospace).and_then(|n| named(&n)),
            FontFamily::Cursive => mish_text::family_of(Kind::Cursive).and_then(|n| named(&n)),
            FontFamily::Fantasy => mish_text::family_of(Kind::Fantasy).and_then(|n| named(&n)),
        };
        if let Some(m) = found {
            return Some(of(m, true));
        }
    }
    named(DEFAULT_FONT).map(|m| of(m, false))
}

impl usvg::FontResolver for Fonts {
    fn select_font(&self, font: &usvg::Font) -> Option<FontKey> {
        self.of(font).map(|i| FontKey(i as u64))
    }

    fn select_fallback(&self, c: char, font: &usvg::Font, used: &[FontKey]) -> Option<FontKey> {
        let own = self.of(font).and_then(|i| self.get(i))?;
        let file = mish_text::file_for(c.encode_utf8(&mut [0; 4]), &[&own.name])?;
        let mut found = self.found();
        let i = found.keep(Given {
            name: String::new(),
            file,
            right: false,
        });
        let key = FontKey(i as u64);
        (!used.contains(&key)).then_some(key)
    }

    fn load(&self, key: FontKey) -> Option<usvg::FontData> {
        let given = self.get(usize::try_from(key.0).ok()?)?;
        let index = given.file.index();
        Some(usvg::FontData::new(given.file, index))
    }
}

/// A glyph in its place, without those that show nothing.
struct Glyph {
    id: u32,
    at: Point,
    font: usize,
}

/// A line of text with what its letters have.
struct Line {
    text: String,
    spans: Vec<(Range<usize>, Own)>,
    justify: u32,
    /// Of the first font, its size and the join and the order of the line along the letters.
    size: f64,
    whole: [u32; 2],
    /// Where the text begins.
    at: Point,
    glyphs: Vec<(u32, Point)>,
}

impl Reader<'_> {
    /// A text: its lines as text layers, or all of it as outlines.
    pub fn text(&mut self, t: &usvg::Text, carry: Carry, depth: usize, name: &str) -> Vec<Part> {
        if let Some(words) = self.lines(t)
            && self.own_left > words.len()
        {
            self.own_left -= words.len();
            let several = words.len() > 1;
            let one = |(words, at): (Words, Point)| {
                let first = words.text.lines().next().unwrap_or("");
                let title = match (name.is_empty(), several) {
                    (true, _) => first.to_owned(),
                    (false, false) => name.to_owned(),
                    (false, true) => format!("{name} – {first}"),
                };
                let place = carry.by * Affine::translate((at.x, at.y));
                let mut d = Draft::new(Body::Words(Box::new(words)), place, &title);
                d.opacity = carry.opacity;
                Part::Own(Box::new(d))
            };
            return words.into_iter().map(one).collect();
        }
        let spans = t.chunks().iter().flat_map(|c| c.spans());
        let mut missing = None;
        for s in spans {
            let found = self.fonts.of(s.font()).and_then(|i| self.fonts.get(i));
            if found.is_none_or(|f| !f.right) {
                missing = Some(s.font().families().first().map(|f| match f {
                    FontFamily::Named(name) => name.clone(),
                    other => other.to_string(),
                }));
                break;
            }
        }
        match missing {
            Some(font) => self.note(What::Font, &font.unwrap_or_default()),
            None => self.note(What::Text, name),
        }
        let named = match name.is_empty() {
            true => t.chunks().iter().map(|c| c.text()).collect::<String>(),
            false => name.to_owned(),
        };
        let mut parts = self.group(t.flattened(), carry_in(carry), depth, &named);
        for part in &mut parts {
            match part {
                Part::Run(run) => self.wrap(run, &named, carry.by, carry.opacity),
                Part::Own(d) => self.moved(d, &named, carry.by, carry.opacity),
            }
        }
        parts
    }

    /// The text as layers with the place of each, if they set every letter where the file has
    /// it. None if they do not.
    fn lines(&self, t: &usvg::Text) -> Option<Vec<(Words, Point)>> {
        let straight = t.writing_mode() == usvg::WritingMode::LeftToRight
            && t.rotate().iter().all(|r| *r == 0.0);
        if !straight {
            return None;
        }
        let mut theirs = Vec::new();
        for span in t.layouted() {
            let lines = [&span.underline, &span.overline, &span.line_through];
            if !span.visible || lines.iter().any(|l| l.is_some()) {
                return None;
            }
            for g in &span.positioned_glyphs {
                let at = g.transform();
                let even = (at.sx - at.sy).abs() <= 1e-4 * at.sx.abs();
                if at.kx != 0.0 || at.ky != 0.0 || !even {
                    return None;
                }
                if g.text.trim().is_empty() {
                    continue;
                }
                theirs.push(Glyph {
                    id: g.id.0,
                    at: Point::new(f64::from(at.tx), f64::from(at.ty)),
                    font: usize::try_from(g.font.0).ok()?,
                });
            }
        }
        let mut rest = theirs.as_slice();
        let mut lines: Vec<Line> = Vec::new();
        for c in t.chunks() {
            if !matches!(c.text_flow(), usvg::TextFlow::Linear) {
                return None;
            }
            if c.text().trim().is_empty() {
                continue;
            }
            let (line, used) = self.line(c, rest)?;
            rest = &rest[used..];
            lines.push(line);
        }
        if !rest.is_empty() || lines.is_empty() {
            return None;
        }
        Some(joined(lines))
    }

    /// One chunk of a text beside the glyphs that usvg has for it and for what comes after it.
    /// Gives how many of them are its own.
    fn line(&self, c: &usvg::TextChunk, theirs: &[Glyph]) -> Option<(Line, usize)> {
        // Spaces at the end would count where a line is centred, and nobody sees them.
        let text = c.text().trim_end().to_owned();
        let mut spans: Vec<(Range<usize>, Own)> = Vec::new();
        let mut fonts: Vec<(Range<usize>, usize)> = Vec::new();
        let mut first = None;
        for s in c.spans() {
            let range = s.start()..s.end().min(text.len());
            if range.is_empty() {
                continue;
            }
            let odd = s.small_caps()
                || s.word_spacing() != 0.0
                || s.text_length().is_some()
                || !text.is_char_boundary(range.end);
            if odd {
                return None;
            }
            let number = self.fonts.of(s.font())?;
            let font = self.fonts.get(number).filter(|f| f.right)?;
            let size = paint::wide(s.font_size().get());
            let color = |p: &usvg::Paint, o: usvg::Opacity| match p {
                usvg::Paint::Color(c) => {
                    let part = |v: u8| f64::from(v) / 255.0;
                    let rgb = [c.red, c.green, c.blue].map(part);
                    Some(Value::Color([rgb[0], rgb[1], rgb[2], paint::part(o)]))
                }
                _ => None,
            };
            let fill = s.fill()?;
            let mut own = Own::new();
            own.insert(props::FONT.to_owned(), Value::Text(font.name));
            own.insert(props::FONT_SIZE.to_owned(), Value::Scalar(size));
            own.insert(
                props::FILL_COLOR.to_owned(),
                color(fill.paint(), fill.opacity())?,
            );
            let spread = paint::tidy(paint::wide(s.letter_spacing()) / size * 1000.0);
            own.insert(props::TRACKING.to_owned(), Value::Scalar(spread));
            let mut whole = [0, 0];
            if let Some(line) = s.stroke() {
                if line.dasharray().is_some() {
                    return None;
                }
                let width = Value::Scalar(paint::wide(line.width().get()));
                own.insert(props::STROKE_WIDTH.to_owned(), width);
                let color = color(line.paint(), line.opacity())?;
                own.insert(props::STROKE_COLOR.to_owned(), color);
                let join = match line.linejoin() {
                    usvg::LineJoin::Miter | usvg::LineJoin::MiterClip => 0,
                    usvg::LineJoin::Round => 1,
                    usvg::LineJoin::Bevel => 2,
                };
                let above = s.paint_order() == usvg::PaintOrder::FillAndStroke;
                whole = [join, u32::from(above)];
            }
            if first.is_some_and(|(_, w)| w != whole) {
                return None;
            }
            first.get_or_insert((size, whole));
            fonts.push((range.clone(), number));
            spans.push((range, own));
        }
        let (size, whole) = first?;
        let justify = match c.anchor() {
            usvg::TextAnchor::Start => 0,
            usvg::TextAnchor::Middle => 1,
            usvg::TextAnchor::End => 2,
        };
        let laid = mish_text::layout(&text, &style(&spans, justify));
        let shown = |r: &Range<usize>| text.get(r.clone()).is_some_and(|t| !t.trim().is_empty());
        let ours: Vec<_> = laid.glyphs.iter().filter(|g| shown(&g.text)).collect();
        if ours.is_empty() || ours.len() > theirs.len() {
            return None;
        }
        let at = Point::new(theirs[0].at.x - ours[0].x, theirs[0].at.y - ours[0].y);
        let near = 0.01 * size;
        for (g, h) in ours.iter().zip(theirs) {
            let font = fonts.iter().find(|(r, _)| r.contains(&g.text.start));
            let off = (at.x + g.x - h.at.x).abs().max((at.y + g.y - h.at.y).abs());
            let same = g.glyph == h.id && g.scale == 1.0 && off <= near;
            if !same || font.is_none_or(|(_, n)| *n != h.font) {
                return None;
            }
        }
        let used = ours.len();
        let line = Line {
            glyphs: ours
                .iter()
                .map(|g| (g.glyph, Point::new(g.x, g.y)))
                .collect(),
            text,
            spans,
            justify,
            size,
            whole,
            at: Point::new(paint::tidy(at.x), paint::tidy(at.y)),
        };
        Some((line, used))
    }
}

/// The groups of a text that became outlines are made in its own space.
fn carry_in(carry: Carry) -> Carry {
    Carry {
        by: Affine::IDENTITY,
        opacity: 1.0,
        place: carry.place * carry.by,
    }
}

/// How the program sets a text with these letters.
fn style(spans: &[(Range<usize>, Own)], justify: u32) -> mish_text::Style {
    let number = |own: &Own, name: &str| match own.get(name) {
        Some(Value::Scalar(v)) => *v,
        _ => 0.0,
    };
    let font = |own: &Own| match own.get(props::FONT) {
        Some(Value::Text(f)) => f.clone(),
        _ => DEFAULT_FONT.to_owned(),
    };
    let mut style = mish_text::Style {
        justify: mish_text::Justify::from_index(justify),
        ..mish_text::Style::default()
    };
    if let Some((_, own)) = spans.first() {
        style.font = font(own);
        style.size = number(own, props::FONT_SIZE);
        style.tracking = number(own, props::TRACKING);
    }
    for (range, own) in spans.iter().skip(1) {
        style.parts.push(mish_text::Part {
            text: range.clone(),
            font: font(own),
            size: number(own, props::FONT_SIZE),
            tracking: number(own, props::TRACKING),
            baseline_shift: 0.0,
            stretch: [1.0; 2],
            look: mish_text::Look::default(),
        });
    }
    style
}

/// Lines below each other as one text, as they were before the file was written: with the same
/// beginning, the same letters and the same distance.
fn joined(lines: Vec<Line>) -> Vec<(Words, Point)> {
    let mut out = Vec::new();
    let mut rest = lines.into_iter().peekable();
    while let Some(first) = rest.next() {
        let mut block = vec![first];
        let mut step = 0.0;
        while let Some(next) = rest.peek() {
            let (top, last) = (&block[0], &block[block.len() - 1]);
            let down = next.at.y - last.at.y;
            let near = 0.01 * top.size;
            let fits = (next.at.x - top.at.x).abs() <= near
                && next.justify == top.justify
                && next.whole == top.whole
                && next.size == top.size
                && down > 0.5 * top.size
                && down < 4.0 * top.size
                && (block.len() == 1 || (down - step).abs() <= near);
            if !fits || !one_font(&block, next) {
                break;
            }
            step = if block.len() == 1 { down } else { step };
            block.extend(rest.next());
        }
        let at = block[0].at;
        let all = words(&block, step);
        // Together they have to lie as they did alone.
        if block.len() > 1 && !lies_right(&block, &all, step) {
            out.extend(
                block
                    .iter()
                    .map(|l| (words(std::slice::from_ref(l), 0.0), l.at)),
            );
        } else {
            out.push((all, at));
        }
    }
    out
}

/// Whether everything in the lines has one font and size: others would move them apart.
fn one_font(block: &[Line], next: &Line) -> bool {
    let of = |own: &Own| [props::FONT, props::FONT_SIZE].map(|n| own.get(n).cloned());
    let Some((_, own)) = block[0].spans.first() else {
        return false;
    };
    let own = of(own);
    let all = block.iter().chain([next]).flat_map(|l| &l.spans);
    all.into_iter().all(|(_, o)| of(o) == own)
}

fn spans_of(block: &[Line]) -> (String, Vec<(Range<usize>, Own)>) {
    let (mut text, mut spans) = (String::new(), Vec::new());
    for l in block {
        if !text.is_empty() {
            text.push('\n');
        }
        let n = text.len();
        text.push_str(&l.text);
        spans.extend(
            l.spans
                .iter()
                .map(|(r, own)| (r.start + n..r.end + n, own.clone())),
        );
    }
    (text, spans)
}

fn words(block: &[Line], step: f64) -> Words {
    let (text, spans) = spans_of(block);
    let base = spans
        .first()
        .map(|(_, own)| own.clone())
        .unwrap_or_default();
    let mut letters = Letters::default();
    for (range, own) in &spans {
        for (name, v) in own {
            if base.get(name) != Some(v) {
                letters.set(range.clone(), name, Some(v));
            }
        }
        // A line along the letters that only the first of them have.
        if base.contains_key(props::STROKE_WIDTH) && !own.contains_key(props::STROKE_WIDTH) {
            letters.set(
                range.clone(),
                props::STROKE_WIDTH,
                Some(&Value::Scalar(0.0)),
            );
        }
    }
    let [join, order] = block[0].whole;
    let mut values = vec![
        (props::JUSTIFY, Value::Enum(block[0].justify)),
        (props::STROKE_JOIN, Value::Enum(join)),
        (props::STROKE_ORDER, Value::Enum(order)),
    ];
    if step > 0.0 {
        values.push((props::LEADING, Value::Scalar(paint::tidy(step))));
    }
    for name in [
        props::FONT,
        props::FONT_SIZE,
        props::FILL_COLOR,
        props::TRACKING,
        props::STROKE_COLOR,
        props::STROKE_WIDTH,
    ] {
        if let Some(v) = base.get(name) {
            values.push((name, v.clone()));
        }
    }
    Words {
        text,
        letters,
        values,
    }
}

fn lies_right(block: &[Line], all: &Words, step: f64) -> bool {
    let (_, spans) = spans_of(block);
    let mut style = style(&spans, block[0].justify);
    style.leading = step;
    let laid = mish_text::layout(&all.text, &style);
    let shown = |r: &Range<usize>| {
        all.text
            .get(r.clone())
            .is_some_and(|t| !t.trim().is_empty())
    };
    let ours = laid.glyphs.iter().filter(|g| shown(&g.text));
    let alone = block.iter().flat_map(|l| {
        let (dx, dy) = (l.at.x - block[0].at.x, l.at.y - block[0].at.y);
        let moved = move |(id, p): &(u32, Point)| (*id, Point::new(p.x + dx, p.y + dy));
        l.glyphs.iter().map(moved)
    });
    let alone: Vec<_> = alone.collect();
    let near = 0.02 * block[0].size;
    let ours: Vec<_> = ours.collect();
    ours.len() == alone.len()
        && ours.iter().zip(&alone).all(|(g, (id, p))| {
            g.glyph == *id && (g.x - p.x).abs() <= near && (g.y - p.y).abs() <= near
        })
}
