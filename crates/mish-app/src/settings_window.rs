// SPDX-License-Identifier: GPL-3.0-only
//! The settings window: its pages on the left, and what they have on the right. Changes apply
//! at once, except for sizes that are dragged: those wait until the slider is let go, or it
//! would run away from under the pointer.

use crate::actions::Action;
use crate::cache_settings::{Limits, Now};
use crate::dialogs::{
    Dialog, Outcome, ShortcutsState, frame, language_choice, scrolled, theme_choice, title,
};
use crate::i18n::{self, Lang, tr, trf};
use crate::icons::{self, Icon};
use crate::settings::{
    Letters, SCALE_MIN, Settings, Surround, TEXT_MAX, TEXT_MIN, TEXT_POINTS, Tips, VERSION_MINUTES,
};
use crate::theme::MEDIUM;
use crate::updates::Mode;
use crate::widgets::Marks as _;
use crate::{font_picker, scale, theme, widgets};
use egui::{CornerRadius, FontFamily, FontId, RichText, Sense, Stroke, Ui, Vec2};
use std::sync::mpsc;

/// The list of pages, a page, and the least and the most it is high.
const PAGES: f32 = 184.0;
const PAGE: f32 = 640.0;
const LEAST: f32 = 300.0;
const HEIGHT: f32 = 600.0;
/// Around the line between the two, and between the words of a setting and what sets it.
const GAP: f32 = 16.0;
/// What a setting is set with is so wide.
const FIELD: f32 = 250.0;
/// The title, the button and the edges of the window, with some room around it.
const REST: f32 = 150.0;

/// The most there is room for.
#[derive(Clone, Copy)]
struct Sizes {
    scale: f32,
    height: f32,
}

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

    fn icon(self) -> Icon {
        match self {
            Page::General => Icon::Sliders,
            Page::Look => Icon::Fill,
            Page::Size => Icon::Text,
            Page::Projects => Icon::Folder,
            Page::Cache => Icon::Layers,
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
    let screen = ctx.content_rect().size();
    let room = screen - Vec2::new(48.0, REST);
    let page = PAGE.min(room.x - PAGES - 2.0 * GAP).max(200.0);
    let most = Sizes {
        scale: most,
        height: HEIGHT.min(room.y).max(120.0),
    };
    // As high as the page needs, but its top stays where it is: the list of pages must not move
    // away from under the pointer.
    let id = egui::Id::unique("settings");
    let top = ((screen.y - most.height - REST) / 2.0).max(0.0) + 24.0;
    let area = egui::Modal::default_area(id).anchor(egui::Align2::CENTER_TOP, Vec2::new(0.0, top));
    let resp = egui::Modal::new(id)
        .area(area)
        .frame(frame(ctx))
        .show(ctx, |ui| {
            ui.set_width(PAGES + 2.0 * GAP + page);
            title(ui, tr("settings-title"));
            ui.add_space(12.0);
            let row = ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.allocate_ui(Vec2::new(PAGES, most.height), |ui| {
                    ui.set_min_width(PAGES);
                    ui.vertical(|ui| pages(ui, st));
                });
                ui.add_space(2.0 * GAP);
                ui.allocate_ui(Vec2::new(page, most.height), |ui| {
                    ui.set_min_size(Vec2::new(page, LEAST.min(most.height)));
                    scrolled(ui)
                        .id_salt(st.page.name_key())
                        .auto_shrink([false, true])
                        .max_height(most.height)
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                // The bar lies over the right end.
                                ui.set_max_width(page - 14.0);
                                ui.spacing_mut().item_spacing.x = 8.0;
                                match st.page {
                                    Page::General => general(ui, s, &mut out),
                                    Page::Look => look(ui, s),
                                    Page::Size => sizes(ui, st, s, most.scale),
                                    Page::Projects => projects(ui, s),
                                    Page::Cache => *clear = cache(ui, &mut s.cache, now),
                                }
                            });
                        });
                });
            });
            // Between the pages and what is on them.
            let r = row.response.rect;
            let line = Stroke::new(1.0, widgets::palette(ui).line);
            ui.painter()
                .vline(r.left() + PAGES + GAP, r.y_range(), line);
            ui.add_space(16.0);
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
        let icon = egui::Rect::from_center_size(
            rect.left_center() + Vec2::new(16.0, 0.0),
            Vec2::splat(16.0),
        );
        icons::paint(
            ui,
            page.icon(),
            icon,
            if on { p.accent } else { p.text_dim },
        );
        let room = rect
            .with_min_x(icon.right() + 8.0)
            .with_max_x(rect.right() - 4.0);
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
    let font = FontId::proportional(11.0);
    let job = widgets::lines(ui, text, font, color, ui.available_width(), usize::MAX);
    ui.add(egui::Label::new(job));
}

/// The settings of a page, one in a row and a line between them. All that they are set with is
/// under each other.
#[derive(Default)]
struct Rows {
    begun: bool,
}

impl Rows {
    /// The name of a setting with what there is to know `about` it, and beside that what it is
    /// set with, which gets its width. In a narrow window that is below.
    fn row(&mut self, ui: &mut Ui, name: &str, about: &str, add: impl FnOnce(&mut Ui, f32)) {
        let p = widgets::palette(ui);
        let room = ui.available_width();
        ui.add_space(if self.begun { 10.0 } else { 2.0 });
        if self.begun {
            let (r, _) = ui.allocate_exact_size(Vec2::new(room, 1.0), Sense::hover());
            ui.painter()
                .hline(r.x_range(), r.center().y, Stroke::new(1.0, p.line));
            ui.add_space(10.0);
        }
        self.begun = true;
        let beside = room >= 2.0 * FIELD - 40.0;
        let words = if beside { room - FIELD - GAP } else { room };
        let words = |ui: &mut Ui| {
            ui.set_width(words);
            // In the middle of its line, level with what is beside it.
            let line = |ui: &mut Ui, text: &str, size: f32, color| {
                let font = FontId::proportional(size);
                let job = widgets::lines(ui, text, font, color, words, usize::MAX);
                ui.add(egui::Label::new(job));
            };
            ui.horizontal(|ui| {
                ui.set_min_height(24.0);
                line(ui, name, 13.0, p.text);
            });
            if !about.is_empty() {
                line(ui, about, 11.0, p.text_faint);
            }
        };
        if beside {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = GAP;
                ui.vertical(words);
                ui.vertical(|ui| {
                    ui.set_width(FIELD);
                    ui.spacing_mut().item_spacing.x = 8.0;
                    add(ui, FIELD);
                });
            });
        } else {
            ui.vertical(words);
            ui.add_space(2.0);
            add(ui, room.min(FIELD));
        }
    }
}

/// One of a few, from a list as wide as the others.
fn choice<T: Copy + PartialEq>(
    ui: &mut Ui,
    label: &str,
    width: f32,
    now: &mut T,
    all: impl IntoIterator<Item = T>,
    name: impl Fn(T) -> String,
) {
    let shown = name(*now);
    let shown = widgets::chosen(ui, &shown, width).into_owned();
    let list = widgets::as_wide(ui, width, |ui| {
        egui::ComboBox::from_id_salt(label)
            .selected_text(shown)
            .width(width)
            .truncate()
            .show_ui(ui, |ui| {
                for v in all {
                    if ui.selectable_label(*now == v, name(v)).clicked() {
                        *now = v;
                    }
                }
            })
    });
    crate::focus::name(&list.response, label);
}

/// A button as wide as the lists, with an icon at its left if there is one for it.
fn wide_button(ui: &mut Ui, icon: Option<Icon>, text: &str, width: f32) -> bool {
    let sides = if icon.is_some() { 30.0 } else { 8.0 };
    let font = FontId::proportional(13.0);
    let short = widgets::shortened(ui, text, &font, width - 2.0 * sides);
    let r = ui.scope(|ui| {
        ui.spacing_mut().button_padding.x = sides;
        let button = egui::Button::new(short.into_owned()).truncate();
        ui.add_sized([width, 24.0], button)
    });
    let r = r.inner;
    if let Some(icon) = icon {
        let at = r.rect.left_center() + Vec2::new(17.0, 0.0);
        let place = egui::Rect::from_center_size(at, Vec2::splat(16.0));
        icons::paint(ui, icon, place, widgets::palette(ui).text_dim);
    }
    crate::focus::name(&r, text);
    r.clicked()
}

fn general(ui: &mut Ui, s: &mut Settings, out: &mut Outcome) {
    let mut rows = Rows::default();
    rows.row(ui, tr("settings-language"), "", |ui, width| {
        language_choice(ui, s, true, width);
    });
    rows.row(ui, tr("settings-keyboard"), "", |ui, width| {
        if wide_button(
            ui,
            Some(Icon::Keyboard),
            tr("settings-edit-shortcuts"),
            width,
        ) {
            *out = Outcome::Open(Dialog::Shortcuts(ShortcutsState::default()));
        }
    });
    let name = tr("settings-tips");
    rows.row(ui, name, "", |ui, width| {
        choice(ui, name, width, &mut s.tips, Tips::ALL, |t| {
            tr(t.name_key()).to_owned()
        });
    });
    let name = tr("settings-updates");
    rows.row(ui, name, tr("update-privacy"), |ui, width| {
        let all = [Mode::AtStart, Mode::Manual].map(Some);
        choice(ui, name, width, &mut s.updates, all, |m| match m {
            Some(Mode::AtStart) => tr("update-at-start").to_owned(),
            Some(Mode::Manual) => tr("update-manual").to_owned(),
            None => "–".to_owned(),
        });
        ui.add_space(2.0);
        if wide_button(ui, None, tr("update-check-now"), width) {
            *out = Outcome::Run(Action::CheckUpdates);
        }
    });
}

fn look(ui: &mut Ui, s: &mut Settings) {
    caption(ui, tr("settings-theme"));
    theme_choice(ui, s, true);
    ui.add_space(8.0);
    let mut rows = Rows { begun: true };
    let name = tr("settings-surround");
    rows.row(ui, name, tr("settings-surround-hint"), |ui, width| {
        choice(ui, name, width, &mut s.surround, Surround::ALL, |v| {
            tr(v.name_key()).to_owned()
        });
    });
    rows.row(ui, tr("settings-movement"), "", |ui, _| {
        ui.check(&mut s.motion, tr("settings-motion"));
        ui.check(&mut s.scroll_bars, tr("settings-scroll-bars"));
    });
}

/// How much finished frames may take, and what they take now. True if they are to go.
fn cache(ui: &mut Ui, l: &mut Limits, now: &Now) -> bool {
    let mut clear = false;
    let mut rows = Rows::default();
    for (key, value, all, note) in crate::cache_settings::limits(l, now) {
        let name = tr(key);
        rows.row(ui, name, &note, |ui, width| {
            let all = all.iter().copied();
            choice(ui, name, width, value, all, crate::cache_settings::amount);
        });
    }
    rows.row(ui, tr("settings-cache"), tr("cache-hint"), |ui, width| {
        clear = wide_button(ui, None, tr("action-clear-cache"), width);
    });
    clear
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
    ui.spacing_mut().slider_width = (ui.available_width() - number).max(80.0);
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

    // Both sizes side by side, as they go together, each with what there is to know about it; one
    // under the other in a narrow window. The list is in line with those below.
    let drawn = s.scale.min(most);
    let mut scale = drawn;
    let n = |v: f32| scale::percent(v).into();
    let about = if s.scale > most {
        let names = [("n", n(s.scale)), ("most", n(most))];
        trf("settings-scale-waits", &names)
    } else if most < crate::settings::SCALE_MAX {
        trf("settings-scale-room", &[("most", n(most))])
    } else {
        String::new()
    };
    let room = ui.available_width();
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
                if !about.is_empty() {
                    hint(ui, &about);
                }
            } else {
                text_size(ui, name, &mut s.letters.size);
                hint(ui, tr("settings-text-size-hint"));
            }
        });
    };
    if room >= 2.0 * FIELD - 40.0 {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            part(ui, true, room - GAP - FIELD);
            part(ui, false, FIELD);
        });
    } else {
        part(ui, true, room);
        part(ui, false, room.min(FIELD));
    }
    if scale != drawn {
        s.scale = scale;
    }

    let none = Fonts::default();
    let (fonts, ready) = match &st.fonts {
        Some((_, Offer::Here(f))) => (f, true),
        _ => (&none, false),
    };
    let mut rows = Rows { begun: true };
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
        let gone = family
            .as_ref()
            .filter(|f| !mish_text::families().contains(f));
        let about = gone.map(|f| {
            let names = [("name", f.clone().into()), ("own", own.into())];
            trf("settings-font-missing", &names)
        });
        rows.row(ui, label, &about.unwrap_or_default(), |ui, width| {
            ui.add_enabled_ui(ready, |ui| {
                let now = family.as_deref();
                let chosen = widgets::as_wide(ui, width, |ui| {
                    font_picker::interface(ui, label, now, own, all, width)
                });
                if let Some(f) = chosen {
                    *family = f;
                }
            });
        });
    }

    // What is being dragged is shown here first.
    ui.add_space(4.0);
    caption(ui, tr("settings-sample"));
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
    let mut rows = Rows::default();
    rows.row(ui, tr("settings-start"), "", |ui, _| {
        ui.check(&mut s.reopen, tr("settings-reopen"));
    });
    let name = tr("settings-versions");
    rows.row(ui, name, tr("settings-versions-hint"), |ui, width| {
        let every = &mut s.version_minutes;
        choice(ui, name, width, every, VERSION_MINUTES, |m| {
            trf("settings-versions-every", &[("n", i64::from(m).into())])
        });
    });
}
