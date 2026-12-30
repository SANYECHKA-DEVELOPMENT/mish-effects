// SPDX-License-Identifier: GPL-3.0-only
//! Which keyframes something is about: those that a row shows, those in a rectangle drawn over
//! the rows, and those that a drag with Shift sticks to. Also what a drag shows of itself.

use super::moving::Orig;
use super::*;
use std::collections::BTreeMap;

/// Half of what a keyframe takes on screen: a rectangle that touches it has it.
const HALF: f32 = 5.0;

/// The keyframes a row shows: those of its property, or of everything it keeps closed.
fn shown<'a>(
    st: &TimelineState,
    l: &'a Layer,
    row: &RowItem,
    own: &'a [groups::Named],
) -> Vec<(&'a Vec<String>, &'a Property)> {
    let found = |(_, p): &'a groups::Named| Some((p, l.props.get(p)?));
    match row.kind {
        RowKind::Prop(i) => own.get(i).and_then(found).into_iter().collect(),
        RowKind::Layer if !st.expanded.contains(&row.layer) => {
            own.iter().filter_map(found).collect()
        }
        RowKind::Item(item) if !st.open.contains(&(row.layer, item)) => {
            let inside = items::inside(l, item);
            let of = |(_, p): &&groups::Named| Item::of(p).is_some_and(|i| inside.contains(&i));
            own.iter().filter(of).filter_map(found).collect()
        }
        _ => Vec::new(),
    }
}

/// The keyframes of what a row keeps closed, as small marks: one for each frame that has some.
pub(super) fn marks(
    ui: &Ui,
    st: &TimelineState,
    geo: &Geo,
    comp: &Comp,
    (row, l, own): (&RowItem, &Layer, &[groups::Named]),
    area: Rect,
    color: Color32,
) {
    let fr = comp.settings.frame_rate;
    let picked = st.keys.iter().filter(|r| r.layer == row.layer);
    let picked: HashSet<(&Vec<String>, Time)> = picked.map(|r| (&r.path, r.time)).collect();
    let mut frames = BTreeMap::new();
    for (path, prop) in shown(st, l, row, own) {
        for (k, reached) in prop.keys.iter().zip(mish_anim::key_times(prop)) {
            let mark = frames.entry(fr.time_to_frame(comp_time(l, reached)));
            let mark = mark.or_insert(key_mark::Small {
                selected: false,
                found: true,
            });
            mark.selected |= picked.contains(&(path, k.time));
            // One that was set by hand is not to be missed among them.
            mark.found &= k.found;
        }
    }
    let p = widgets::palette(ui);
    let painter = ui.painter().with_clip_rect(area.intersect(geo.time));
    for (f, mark) in frames {
        let at = pos2(geo.x_of(f as f64), area.center().y);
        key_mark::small(&painter, at, color, mark, &p);
    }
}

/// The keyframes that these rows show, each with the row and the frame it is drawn at.
fn drawn(
    comp: &Comp,
    st: &TimelineState,
    rows: &[RowItem],
    range: std::ops::Range<usize>,
    mut f: impl FnMut(usize, &Layer, KeyRef, i64),
) {
    let fr = comp.settings.frame_rate;
    let mut own: Option<(Id, Vec<groups::Named>)> = None;
    let range = range.start.min(rows.len())..range.end.min(rows.len());
    for (i, row) in rows.iter().enumerate().take(range.end).skip(range.start) {
        let Some(l) = comp.layers.get(&row.layer) else {
            continue;
        };
        let known = own.take().filter(|(id, _)| *id == row.layer);
        let (_, props) = own.insert(known.unwrap_or_else(|| (row.layer, all_props(l))));
        for (path, prop) in shown(st, l, row, props) {
            for (k, reached) in prop.keys.iter().zip(mish_anim::key_times(prop)) {
                let key = KeyRef {
                    layer: row.layer,
                    path: path.clone(),
                    time: k.time,
                };
                f(i, l, key, fr.time_to_frame(comp_time(l, reached)));
            }
        }
    }
}

/// The rectangle that is being drawn: where it began, in frames and in points from the first
/// row, and what was selected before and stays so.
#[derive(Clone, Debug)]
pub(super) struct Marquee {
    from: (f64, f32),
    kept: BTreeSet<KeyRef>,
    before: BTreeSet<KeyRef>,
}

/// The ground under the bars and keyframes: a drag on it draws a rectangle that selects
/// keyframes, a click selects none.
pub(super) fn ground(ui: &mut Ui, st: &mut TimelineState, geo: &Geo, cx: &Ctx<'_>) {
    let resp = ui.interact(
        geo.time,
        egui::Id::unique(("tl-ground", cx.comp_id)),
        Sense::CLICK | Sense::DRAG,
    );
    if resp.hovered() || resp.dragged() {
        widgets::explain(ui.ctx(), "hint-ground");
    }
    let add = ui.input(|i| i.modifiers.shift || i.modifiers.command);
    if resp.clicked() && !add {
        st.keys.clear();
    }
    if resp.drag_started_by(egui::PointerButton::Primary)
        && st.drag.is_none()
        && let Some(q) = ui.input(|i| i.pointer.press_origin())
    {
        let kept = if add {
            st.keys.clone()
        } else {
            BTreeSet::new()
        };
        st.drag = Some(Drag::Marquee(Marquee {
            from: (geo.frame_at(q.x), q.y - geo.body.top() + st.scroll),
            kept,
            before: st.keys.clone(),
        }));
    }
}

impl Marquee {
    /// Take the rectangle to `q` and select what is in it. False if it was given up.
    pub fn go(
        &self,
        ui: &mut Ui,
        st: &mut TimelineState,
        geo: &Geo,
        comp: &Comp,
        q: egui::Pos2,
        rows: &[RowItem],
    ) -> bool {
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            st.keys = self.before.clone();
            return false;
        }
        let body = geo.body;
        let top = body.top() - st.scroll;
        let from = pos2(geo.x_of(self.from.0), top + self.from.1);
        let area = Rect::from_two_pos(from, q);
        let touched = area.expand(HALF);
        let row_at = |y: f32| ((y - top) / ROW).floor().max(0.0) as usize;
        st.keys = self.kept.clone();
        let range = row_at(touched.top())..row_at(touched.bottom()) + 1;
        let mut found = BTreeSet::new();
        drawn(comp, st, rows, range, |i, l, key, frame| {
            let at = pos2(geo.x_of(frame as f64), top + (i as f32 + 0.5) * ROW);
            if touched.contains(at) && !l.switches.lock {
                found.insert(key);
            }
        });
        st.keys.extend(found);

        let p = widgets::palette(ui);
        let painter = ui.painter().with_clip_rect(geo.time);
        painter.rect_filled(area, CornerRadius::ZERO, p.selected.gamma_multiply(0.35));
        painter.rect_stroke(
            area,
            CornerRadius::ZERO,
            Stroke::new(1.0, p.text_dim),
            egui::StrokeKind::Inside,
        );
        // Above and below the rows the list goes along, and not before.
        if !(body.top()..=body.bottom()).contains(&q.y) {
            let y = q.y + ROW * if q.y < body.top() { 1.0 } else { -1.0 };
            arrange::scroll_near_edge(ui, st, geo, y, rows.len());
        }
        true
    }
}

/// What a drag lines up with: the ends of the composition and of its layers, without those that
/// `gone` names because they go along, and the frames in `more`.
pub(super) fn ends(
    comp: &Comp,
    len: i64,
    gone: &dyn Fn(Id) -> bool,
    more: impl IntoIterator<Item = i64>,
) -> Vec<f64> {
    let fr = comp.settings.frame_rate;
    let layers = comp.layers.iter().filter(|(id, _)| !gone(**id));
    let layers = layers.flat_map(|(_, l)| [l.in_point, l.out_point]);
    let all = layers.map(|t| fr.time_to_frame(t)).chain([0, len]);
    all.chain(more).map(|f| f as f64).collect()
}

/// The frames of the work area's ends.
pub(super) fn work_area(comp: &Comp) -> [i64; 2] {
    comp.work_area
        .map(|t| comp.settings.frame_rate.time_to_frame(t))
}

/// What a drag with Shift sticks to as well: the keyframes in view and then the markers, without
/// those of layers that `gone` names. Of the properties in `moving` the picked ones go along with the drag, and
/// the others are looked for where they were when it began.
pub(super) fn sticky(
    st: &TimelineState,
    geo: &Geo,
    comp: &Comp,
    rows: &[RowItem],
    gone: &dyn Fn(Id) -> bool,
    moving: Option<(&Orig, &BTreeSet<KeyRef>)>,
) -> Vec<f64> {
    let fr = comp.settings.frame_rate;
    let (first, count) = visible_range(rows.len(), st.scroll, geo.body.height());
    let (orig, picked) = moving.unzip();
    let orig = orig.unwrap_or_default();
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    drawn(comp, st, rows, first..first + count, |_, _, key, frame| {
        let same = |(l, p, _): &(Id, Vec<String>, Property)| *l == key.layer && *p == key.path;
        if let Some(i) = orig.iter().position(same) {
            seen.insert(i);
        } else if !gone(key.layer) {
            out.push(frame as f64);
        }
    });
    for (layer, path, prop) in seen.into_iter().map(|i| &orig[i]) {
        let Some(l) = comp.layers.get(layer) else {
            continue;
        };
        let own = picked.into_iter().flatten();
        let own = own.filter(|r| r.layer == *layer && r.path == *path);
        let own: HashSet<Time> = own.map(|r| r.time).collect();
        let still = prop.keys.iter().filter(|k| !own.contains(&k.time));
        out.extend(still.map(|k| fr.time_to_frame(comp_time(l, k.time)) as f64));
    }
    out.extend(markers::frames(comp, gone));
    out
}

/// A drag was pulled to frame `f`: a line there says so.
pub(super) fn show_line(ui: &Ui, geo: &Geo, f: f64) {
    let x = geo.x_of(f);
    let painter = ui.painter().with_clip_rect(geo.time);
    let stroke = Stroke::new(1.0, widgets::palette(ui).text);
    painter.line_segment(
        [pos2(x, geo.time.top()), pos2(x, geo.time.bottom())],
        stroke,
    );
}

/// What a drag has come to, in a tag over the pointer.
pub(super) fn show_tag(ui: &Ui, geo: &Geo, q: egui::Pos2, text: String) {
    let p = widgets::palette(ui);
    let painter = ui.painter().with_clip_rect(geo.time);
    let text = painter.layout_no_wrap(text, FontId::monospace(11.0), p.text);
    let size = text.size() + Vec2::new(12.0, 6.0);
    let mut at = pos2(q.x + 12.0, q.y - size.y - 10.0);
    // Within what is seen, and not under the pointer.
    at.x =
        at.x.min(geo.time.right() - size.x - 2.0)
            .max(geo.time.left() + 2.0);
    if at.y < geo.time.top() + 2.0 {
        at.y = q.y + 18.0;
    }
    let tag = Rect::from_min_size(at, size);
    painter.rect_filled(tag, CornerRadius::same(2), p.panel);
    painter.rect_stroke(
        tag,
        CornerRadius::same(2),
        Stroke::new(1.0, p.line),
        egui::StrokeKind::Inside,
    );
    painter.galley(at + Vec2::new(6.0, 3.0), text, p.text);
}
