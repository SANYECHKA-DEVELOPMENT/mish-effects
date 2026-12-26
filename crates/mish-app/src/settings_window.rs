// SPDX-License-Identifier: GPL-3.0-only
//! The settings window: its pages on the left, and what they have on the right. Changes apply
//! at once, except for sizes that are dragged: those wait until the slider is let go, or it
//! would run away from under the pointer.

use crate::actions::Action;
use crate::cache_settings::Now;
use crate::dialogs::{
    Dialog, Outcome, ShortcutsState, frame, language_choice, scrolled, section, theme_choice,
    title, update_choice,
};
use crate::i18n::{self, Lang, tr, trf};
use crate::icons::{self, Icon};
use crate::settings::{
    Letters, SCALE_MIN, Settings, Surround, TEXT_MAX, TEXT_MIN, TEXT_POINTS, Tips, VERSION_MINUTES,
};
use crate::theme::MEDIUM;
use crate::widgets::Marks as _;
use crate::{font_picker, scale, theme, widgets};
use egui::{CornerRadius, FontFamily, FontId, RichText, Sense, Ui, Vec2};
use std::sync::mpsc;

const PAGES: f32 = 156.0;
const PAGE: f32 = 440.0;
const HEIGHT: f32 = 440.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    General,
    Look,
    Size,
    Projects,
    Cache,
}

impl Page {
    pub const ALL: [Page; 5] = [
        Page::General,
        Page::Look,
        Page::Size,
        Page::Projects,
        Page::Cache,
    ];

    pub fn name_key(self) -> &'static str {
        match self {
            Page::General => "settings-page-general",
            Page::Look => "settings-page-look",
            Page::Size => "settings-page-size",
            Page::Projects => "settings-page-projects",
            Page::Cache => "settings-page-cache",
        }
    }
}

/// The fonts that can be chosen: looking at all there are takes a moment.
#[derive(Debug, Default)]
struct Fonts {
    interface: Vec<String>,
    numbers: Vec<String>,
}

#[derive(Debug)]
enum Offer {
    Looking(mpsc::Receiver<Fonts>),
    Here(Fonts),
}

impl Offer {
    fn new(ctx: &egui::Context, lang: Lang) -> Offer {
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        let look = move || {
            let read = |f: &&String| theme::can_be_read(f, lang);
            let interface: Vec<String> =
                mish_text::families().iter().filter(read).cloned().collect();
            let even = |f: &&String| mish_text::digits_are_even(f);
            let numbers = interface.iter().filter(even).cloned().collect();
            let _ = tx.send(Fonts { interface, numbers });
            ctx.request_repaint();
        };
        match std::thread::Builder::new()
            .name("fonts to choose".into())
            .spawn(look)
        {
            Ok(_) => Offer::Looking(rx),
            Err(_) => Offer::Here(Fonts::default()),
        }
    }
}

/// The window while it is open.
#[derive(Debug, Default)]
pub struct State {
    pub page: Page,
    /// The scale that is being dragged.
    scale: Option<f32>,
    /// For this language.
    fonts: Option<(Lang, Offer)>,
}

impl State {
    pub fn at(page: Page) -> State {
        State {
            page,
            ..State::default()
        }
    }
}

/// `most` is the largest scale there is room for. `clear` is set when the cache is to be
/// emptied.
pub fn show(
    ctx: &egui::Context,
    st: &mut State,
    s: &mut Settings,
    most: f32,
    now: &Now,
    clear: &mut bool,
) -> Outcome {
    let mut out = Outcome::Stay;
    let resp = egui::Modal::new(egui::Id::unique("settings"))
        .frame(frame(ctx))
        .show(ctx, |ui| {
            let room = ctx.content_rect().size() - Vec2::new(48.0, 130.0);
            let page = PAGE.min(room.x - PAGES - 16.0).max(200.0);
            // The same height for all pages: the list on the left stays where it is.
            let height = HEIGHT.min(room.y).max(120.0);
            ui.set_width(PAGES + 16.0 + page);
            title(ui, tr("settings-title"));
            ui.add_space(8.0);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 16.0;
                ui.allocate_ui(Vec2::new(PAGES, height), |ui| {
                    ui.set_min_size(Vec2::new(PAGES, height));
                    ui.vertical(|ui| pages(ui, st));
                });
                ui.allocate_ui(Vec2::new(page, height), |ui| {
                    ui.set_min_size(Vec2::new(page, height));
                    scrolled(ui)
                        .id_salt(st.page.name_key())
                        .auto_shrink([false, false])
                        .max_height(height)
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                // The bar lies over the right end.
                                ui.set_max_width(page - 12.0);
                                ui.spacing_mut().item_spacing.x = 8.0;
                                match st.page {
                                    Page::General => general(ui, s, &mut out),
                                    Page::Look => look(ui, s),
                                    Page::Size => sizes(ui, st, s, most),
                                    Page::Projects => projects(ui, s),
                                    Page::Cache => {
                                        section(ui, tr("settings-cache"));
                                        *clear = crate::cache_settings::show(ui, &mut s.cache, now);
                                    }
                                }
                            });
                        });
                });
            });
            ui.add_space(12.0);
            crate::dialogs::last_row(ui, |ui| {
                if ui.button(tr("button-close")).clicked() {
                    out = Outcome::Close;
                }
            });
        });
    if matches!(out, Outcome::Stay) && resp.should_close() {
        out = Outcome::Close;
    }
    out
}

fn pages(ui: &mut Ui, st: &mut State) {
    let p = widgets::palette(ui);
    ui.spacing_mut().item_spacing.y = 2.0;
    for page in Page::ALL {
        let on = st.page == page;
        let name = tr(page.name_key());
        let (rect, r) = ui.allocate_exact_size(Vec2::new(PAGES, 28.0), Sense::click());
        r.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, on, name));
        let fill = if on {
            Some(p.selected)
        } else {
            r.hovered().then_some(p.hover)
        };
        if let Some(fill) = fill {
            ui.painter().rect_filled(rect, CornerRadius::same(4), fill);
        }
        let color = if on { p.text } else { p.text_dim };
        let room = rect.shrink2(Vec2::new(8.0, 0.0));
        if r.clicked() {
            st.page = page;
        }
        if widgets::text_in(ui, room, name, FontId::proportional(13.0), color) {
            r.on_hover_text(name);
        }
    }
}

fn hint(ui: &mut Ui, text: &str) {
    let color = widgets::palette(ui).text_faint;
    ui.label(RichText::new(text).size(11.0).color(color));
}

fn choices<T: Copy + PartialEq>(
    ui: &mut Ui,
    now: &mut T,
    all: impl IntoIterator<Item = T>,
    name: impl Fn(T) -> String,
) {
    ui.horizontal_wrapped(|ui| {
        for v in all {
            if ui.choice(*now == v, name(v)).clicked() {
                *now = v;
            }
        }
    });
}

fn general(ui: &mut Ui, s: &mut Settings, out: &mut Outcome) {
    section(ui, tr("settings-language"));
    language_choice(ui, s, true);
    section(ui, tr("settings-keyboard"));
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
        icons::paint(ui, Icon::Keyboard, r, widgets::palette(ui).text_dim);
        if ui.button(tr("settings-edit-shortcuts")).clicked() {
            *out = Outcome::Open(Dialog::Shortcuts(ShortcutsState::default()));
        }
    });
    section(ui, tr("settings-tips"));
    choices(ui, &mut s.tips, Tips::ALL, |t| tr(t.name_key()).to_owned());
    section(ui, tr("settings-updates"));
    update_choice(ui, s);
    ui.add_space(4.0);
    if ui.button(tr("update-check-now")).clicked() {
        *out = Outcome::Run(Action::CheckUpdates);
    }
}

fn look(ui: &mut Ui, s: &mut Settings) {
    section(ui, tr("settings-theme"));
    theme_choice(ui, s, true);
    section(ui, tr("settings-surround"));
    choices(ui, &mut s.surround, Surround::ALL, |v| {
        tr(v.name_key()).to_owned()
    });
    hint(ui, tr("settings-surround-hint"));
    section(ui, tr("settings-movement"));
    ui.check(&mut s.motion, tr("settings-motion"));
    ui.check(&mut s.scroll_bars, tr("settings-scroll-bars"));
}

/// A list with the size of the text, by half points, each written as large as it is.
fn text_size(ui: &mut Ui, name: &str, size: &mut f32) {
    let points = |v: f32| (v * TEXT_POINTS * 10.0).round() / 10.0;
    let now = points(*size);
    let [least, most] = [TEXT_MIN, TEXT_MAX].map(|v| (points(v) * 2.0) as u8);
    let slot = egui::Id::unique("text_size_opened");
    let width = ui.available_width();
    let list = widgets::as_wide(ui, width, |ui| {
        egui::ComboBox::from_id_salt("text_size")
            .selected_text(format!("{now} pt"))
            .width(width)
            .height(320.0)
            .show_ui(ui, |ui| {
                for n in least..=most {
                    let n = f32::from(n) / 2.0;
                    // All that is written is as large as the size says already.
                    let text = RichText::new(format!("{n} pt")).size(n / *size);
                    let entry = ui.selectable_label(n == now, text);
                    if n == now {
                        widgets::reveal(ui, slot, &entry);
                    }
                    if entry.clicked() {
                        *size = n / TEXT_POINTS;
                    }
                }
            })
    });
    if list.response.clicked() {
        widgets::opened(ui, slot);
    }
    crate::focus::name(&list.response, name);
}

/// The name of a setting over it, in one line however narrow its column is.
fn caption(ui: &mut Ui, name: &str) {
    ui.add_space(8.0);
    let font = FontId::new(11.0, FontFamily::Name(MEDIUM.into()));
    let whole = name.to_uppercase();
    let short = widgets::shortened(ui, &whole, &font, ui.available_width());
    let text = RichText::new(short).font(font);
    let text = text.color(widgets::palette(ui).text_faint);
    ui.add(egui::Label::new(text).truncate());
    ui.add_space(2.0);
}

/// A slider in percent. What it is dragged to is in `held` until it is let go.
fn percent(ui: &mut Ui, name: &str, held: &mut Option<f32>, value: &mut f32, range: [f32; 2]) {
    let mut n = (held.unwrap_or(*value) * 100.0).round();
    let slider = egui::Slider::new(&mut n, range[0] * 100.0..=range[1] * 100.0)
        .step_by(1.0)
        .max_decimals(0)
        .update_while_editing(false)
        .suffix(" %");
    // What the number behind it leaves, however large the letters are.
    let font = egui::TextStyle::Button.resolve(ui.style());
    let widest = ui
        .painter()
        .layout_no_wrap("400 %".into(), font, egui::Color32::WHITE);
    let space = ui.spacing();
    let number = widest.size().x + 2.0 * space.button_padding.x + space.item_spacing.x + 4.0;
    ui.spacing_mut().slider_width = (ui.available_width() - number).clamp(80.0, 240.0);
    let r = ui.add_enabled(range[1] > range[0], slider);
    crate::focus::name(&r, name);
    if r.dragged() {
        *held = Some(n / 100.0);
    } else if let Some(v) = held.take() {
        *value = v;
    } else if r.changed() {
        *value = n / 100.0;
    }
}

fn sizes(ui: &mut Ui, st: &mut State, s: &mut Settings, most: f32) {
    let lang = i18n::lang();
    if st.fonts.as_ref().is_none_or(|(l, _)| *l != lang) {
        st.fonts = Some((lang, Offer::new(ui.ctx(), lang)));
    }
    if let Some((_, o)) = &mut st.fonts
        && let Offer::Looking(rx) = o
        && let Ok(found) = rx.try_recv()
    {
        *o = Offer::Here(found);
    }

    // Both sizes side by side, as they go together; one under the other in a narrow window.
    let drawn = s.scale.min(most);
    let mut scale = drawn;
    let (room, list) = (ui.available_width(), 112.0);
    let gap = 20.0;
    let beside = room >= 340.0;
    let mut part = |ui: &mut Ui, first: bool, width: f32| {
        ui.vertical(|ui| {
            ui.set_width(width);
            // Large letters are as high as a row; with room around them the two would differ.
            ui.spacing_mut().button_padding.y = 0.0;
            let name = tr(if first {
                "settings-scale"
            } else {
                "settings-text-size"
            });
            caption(ui, name);
            if first {
                percent(ui, name, &mut st.scale, &mut scale, [SCALE_MIN, most]);
            } else {
                text_size(ui, name, &mut s.letters.size);
            }
        });
    };
    if beside {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            part(ui, true, room - gap - list);
            part(ui, false, list);
        });
    } else {
        part(ui, true, room);
        part(ui, false, list);
    }
    if scale != drawn {
        s.scale = scale;
    }
    let n = |v: f32| scale::percent(v).into();
    if s.scale > most {
        let text = trf(
            "settings-scale-waits",
            &[("n", n(s.scale)), ("most", n(most))],
        );
        hint(ui, &text);
    } else if most < crate::settings::SCALE_MAX {
        hint(ui, &trf("settings-scale-room", &[("most", n(most))]));
    }

    hint(ui, tr("settings-text-size-hint"));

    let none = Fonts::default();
    let (fonts, ready) = match &st.fonts {
        Some((_, Offer::Here(f))) => (f, true),
        _ => (&none, false),
    };
    for (label, own, family, all) in [
        (
            tr("settings-font"),
            "IBM Plex Sans",
            &mut s.letters.font,
            &fonts.interface,
        ),
        (
            tr("settings-number-font"),
            "IBM Plex Mono",
            &mut s.letters.numbers,
            &fonts.numbers,
        ),
    ] {
        section(ui, label);
        ui.add_enabled_ui(ready, |ui| {
            let chosen = font_picker::interface(ui, label, family.as_deref(), own, all, 260.0);
            if let Some(f) = chosen {
                *family = f;
            }
        });
        if let Some(f) = family
            .as_ref()
            .filter(|f| !mish_text::families().contains(f))
        {
            let text = trf(
                "settings-font-missing",
                &[("name", f.clone().into()), ("own", own.into())],
            );
            hint(ui, &text);
        }
    }

    // What is being dragged is shown here first.
    section(ui, tr("settings-sample"));
    let larger = st.scale.map_or(1.0, |v| v / drawn);
    let p = widgets::palette(ui);
    egui::Frame::new()
        .fill(p.base)
        .corner_radius(CornerRadius::same(4))
        .inner_margin(egui::Margin::same(10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let size = TEXT_POINTS * larger;
            let text = RichText::new(tr("settings-sample-text")).size(size);
            ui.add(egui::Label::new(text.color(p.text)).wrap());
            let numbers = FontId::monospace(12.0 * larger);
            ui.label(
                RichText::new("0:00:12:05   1920 × 1080   0123456789")
                    .font(numbers)
                    .color(p.text_dim),
            );
        });

    ui.add_space(8.0);
    let changed = s.scale != 1.0 || s.letters != Letters::default();
    if ui
        .add_enabled(changed, egui::Button::new(tr("settings-size-reset")))
        .clicked()
    {
        s.scale = 1.0;
        s.letters = Letters::default();
    }
}

fn projects(ui: &mut Ui, s: &mut Settings) {
    section(ui, tr("settings-start"));
    ui.check(&mut s.reopen, tr("settings-reopen"));
    section(ui, tr("settings-versions"));
    choices(ui, &mut s.version_minutes, VERSION_MINUTES, |m| {
        trf("settings-versions-every", &[("n", i64::from(m).into())])
    });
    hint(ui, tr("settings-versions-hint"));
}
