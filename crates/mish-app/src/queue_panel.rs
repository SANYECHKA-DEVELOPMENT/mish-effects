// SPDX-License-Identifier: GPL-3.0-only
//! The Render Queue panel: what will be written, where, how, and how far it is.

use crate::actions::{Action, Keymap};
use crate::i18n::{tr, trf};
use crate::icons::{self, Icon};
use crate::queue::{self, Preset, Queue, State};
use crate::why;
use crate::widgets::{self, ROW};
use egui::{CornerRadius, FontId, Rect, Sense, Ui, Vec2, pos2};
use mish_core::Project;

/// With `keymap` a composition is open that can be added. Gives the command that was asked for.
pub fn show(
    ui: &mut Ui,
    q: &mut Queue,
    project: Option<&Project>,
    keymap: Option<&Keymap>,
) -> Option<Action> {
    let p = widgets::palette(ui);
    ui.horizontal(|ui| {
        let ready = project.filter(|p| q.can_start(p));
        if q.rendering() {
            if ui.button(tr("rq-stop")).clicked() {
                q.stop();
            }
        } else {
            let render = egui::Button::new(egui::RichText::new(tr("rq-render")).color(
                if ready.is_some() {
                    egui::Color32::BLACK
                } else {
                    p.text_faint
                },
            ))
            .fill(if ready.is_some() { p.main } else { p.raised });
            if ui.add_enabled(ready.is_some(), render).clicked()
                && let Some(project) = ready
            {
                q.start(project);
            }
        }
    });
    ui.add_space(6.0);
    if q.items.is_empty() {
        let (title, hint) = (tr("rq-empty"), tr("rq-empty-hint"));
        if let Some(keymap) = keymap {
            return widgets::empty_with(
                ui,
                Icon::Layers,
                title,
                hint,
                keymap,
                &[Action::Export],
                Some(Action::Export),
            );
        }
        widgets::empty(ui, Icon::Layers, title, hint);
        return None;
    }
    let offered: Vec<Vec<Preset>> = Preset::GROUPS
        .iter()
        .map(|g| g.iter().copied().filter(|p| q.offers(*p)).collect())
        .collect();
    let mut remove = None;
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for item in &mut q.items {
                let more = item.state.is_queued() && item.preset.0.alpha();
                let rows = if more { 3.0 } else { 2.0 };
                let (rect, _) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), ROW * rows + 8.0),
                    Sense::hover(),
                );
                let painter = ui.painter().clone();
                painter.rect_filled(rect, CornerRadius::same(4), p.raised);
                // The format and the state have a column at the right, the frames one beside
                // it, and the names what is left.
                let left = rect.left() + 10.0;
                let column = rect.right() - 270.0_f32.min(rect.width() * 0.5);
                let line = |from: f32, to: f32, n: f32| {
                    let top = rect.top() + 4.0 + ROW * n;
                    Rect::from_min_max(pos2(from, top), pos2(to, top + ROW))
                };
                let frames = trf(
                    "rq-frames",
                    &[
                        ("from", item.range[0].into()),
                        ("to", (item.range[1] - 1).into()),
                    ],
                );
                let small = FontId::proportional(11.0);
                let frames = painter.layout_no_wrap(frames, small.clone(), p.text_dim);
                let wide = frames.size().x.max(110.0) + 16.0;
                // They give way to the name.
                let there = column - wide - left >= 120.0;
                let end = if there { column - wide } else { column } - 10.0;
                if there {
                    let y = line(left, end, 0.0).center().y - frames.size().y / 2.0;
                    painter.galley(pos2(column - wide, y), frames, p.text_dim);
                }
                let id = egui::Id::unique(("rq_name", item.id));
                widgets::name_in(ui, line(left, end, 0.0), id, &item.name, 13.0, p.text);
                let idle = matches!(
                    item.state,
                    State::Queued | State::Done(_) | State::Failed(_) | State::Stopped
                );
                // Preset, while it can still change.
                let preset_rect = line(column, rect.right() - 36.0, 0.0);
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(preset_rect));
                child.add_enabled_ui(item.state.is_queued(), |ui| {
                    let format = egui::ComboBox::from_id_salt(("rq_preset", item.id))
                        .selected_text(tr(item.preset.label_key()))
                        .width(preset_rect.width().min(210.0))
                        .truncate()
                        .height(420.0)
                        .show_ui(ui, |ui| {
                            for (n, group) in offered.iter().enumerate() {
                                if n > 0 {
                                    ui.separator();
                                }
                                for &pr in group {
                                    let chosen = item.preset == pr;
                                    let label = tr(pr.label_key());
                                    if ui.selectable_label(chosen, label).clicked() {
                                        item.set_preset(pr);
                                        item.out.set_extension(pr.extension());
                                    }
                                }
                            }
                        });
                    crate::focus::name(&format.response, tr("rq-format"));
                });
                if more {
                    let room = line(column, rect.right() - 36.0, 2.0);
                    let mut child = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(room)
                            .layout(egui::Layout::left_to_right(egui::Align::Center)),
                    );
                    let text = tr("rq-transparent");
                    let on = widgets::switch(&mut child, &mut item.transparent, text);
                    on.on_hover_text(tr("rq-transparent-hint"));
                    let beside = room.with_min_x(room.left() + widgets::SWITCH.x + 8.0);
                    let id = egui::Id::unique(("rq_transparent", item.id));
                    widgets::name_in(ui, beside, id, text, 11.0, p.text_dim);
                }
                // Output file: its name, the whole path on hover, click to choose another.
                let out_rect = line(left, column - 10.0, 1.0);
                let name = item
                    .out
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let r = ui
                    .interact(
                        out_rect,
                        egui::Id::unique(("rq_out", item.id)),
                        Sense::click(),
                    )
                    .on_hover_text(format!(
                        "{}\n{}",
                        item.out.display(),
                        tr("rq-change-output")
                    ));
                let color = if r.hovered() { p.text } else { p.text_dim };
                widgets::text_in(ui, out_rect, &name, FontId::monospace(12.0), color);
                if r.clicked()
                    && item.state.is_queued()
                    && let Some(path) = crate::files::pick_export(&item.name)
                {
                    item.set_preset(Preset::for_path(&path));
                    item.out = path;
                }
                // State: a progress bar while rendering, a line of text otherwise.
                let state_rect = line(column + 8.0, rect.right() - 36.0, 1.0);
                let state_id = egui::Id::unique(("rq_state", item.id));
                match &item.state {
                    State::Rendering { done, total } if *total > 0 => {
                        let bar = Rect::from_min_size(
                            pos2(state_rect.left(), state_rect.center().y - 3.0),
                            Vec2::new(state_rect.width() * 0.45, 6.0),
                        );
                        painter.rect_filled(bar, CornerRadius::same(3), p.base);
                        let k = (*done as f32 / *total as f32).clamp(0.0, 1.0);
                        painter.rect_filled(
                            Rect::from_min_size(bar.min, Vec2::new(bar.width() * k, bar.height())),
                            CornerRadius::same(3),
                            p.accent,
                        );
                        let counts = [("done", (*done).into()), ("total", (*total).into())];
                        let text = trf("rq-progress", &counts);
                        let room = state_rect.with_min_x(bar.right() + 8.0);
                        widgets::name_in(ui, room, state_id, &text, 11.0, p.text_dim);
                    }
                    state => {
                        let unfit = project.and_then(|p| item.unfit(p));
                        let mut more = Vec::new();
                        let (text, color) = match state {
                            State::Queued if let Some(unfit) = unfit => {
                                (why::unfit(unfit), p.error)
                            }
                            State::Queued => (tr("rq-queued").to_owned(), p.text_dim),
                            State::Rendering { .. } => (tr("rq-starting").to_owned(), p.text_dim),
                            State::Done(report) => {
                                more = queue::details(report);
                                let what = queue::told(report);
                                (trf("rq-done", &[("what", what.into())]), p.text)
                            }
                            State::Failed(why) => {
                                (trf("rq-failed", &[("why", why.told().into())]), p.error)
                            }
                            State::Stopped => (tr("rq-stopped").to_owned(), p.text_dim),
                        };
                        if more.is_empty() {
                            widgets::name_in(ui, state_rect, state_id, &text, 11.0, color);
                        } else {
                            widgets::text_in(ui, state_rect, &text, small, color);
                            more.insert(0, text);
                            ui.interact(state_rect, state_id, Sense::hover())
                                .on_hover_text(more.join("\n"));
                        }
                    }
                }
                // Remove, unless it is being rendered.
                if idle {
                    let x = Rect::from_center_size(
                        pos2(rect.right() - 18.0, rect.center().y),
                        Vec2::splat(20.0),
                    );
                    let resp = ui
                        .interact(x, egui::Id::unique(("rq_x", item.id)), Sense::click())
                        .on_hover_text(tr("rq-remove"));
                    icons::paint(
                        ui,
                        Icon::Close,
                        x.shrink(4.0),
                        if resp.hovered() { p.text } else { p.text_faint },
                    );
                    if resp.clicked() {
                        remove = Some(item.id);
                    }
                }
                ui.add_space(4.0);
            }
        });
    if let Some(id) = remove {
        q.remove(id);
    }
    None
}
