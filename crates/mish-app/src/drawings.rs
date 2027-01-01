// SPDX-License-Identifier: GPL-3.0-only
//! SVG files among what is imported: reading one, and the list of what shapes cannot hold.

use crate::dialogs::{self, Outcome};
use crate::i18n::{tr, trf};
use crate::{why::why, widgets};
use egui::{Color32, RichText};
use mish_core::project::MAX_COMP_SIDE;
use mish_interop::svg::{self, Drawing, LeftOut, Names, What};
use std::io::Read;
use std::path::Path;

/// Drawings offered for import, by extension.
pub const KINDS: &[&str] = &["svg"];

pub fn is_drawing(file: &Path) -> bool {
    let kind = file.extension().and_then(|x| x.to_str());
    kind.is_some_and(|x| KINDS.iter().any(|k| x.eq_ignore_ascii_case(k)))
}

/// Names for what has none in a file, in the language of the window.
pub fn names() -> Names<'static> {
    Names {
        layer: "",
        group: tr("shape-group"),
        shape: tr("drawing-shape"),
        path: tr("shape-path"),
        fill: tr("shape-fill"),
        stroke: tr("shape-stroke"),
        clip: tr("drawing-clip"),
    }
}

/// Read a drawing. Gives the name of its composition as well: that of the file.
pub fn read(file: &Path, names: &Names<'_>) -> Result<(String, Drawing), String> {
    let name = file
        .file_stem()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut data = Vec::new();
    // One byte more than is read says that there are too many.
    std::fs::File::open(file)
        .and_then(|f| f.take(svg::MAX_BYTES as u64 + 1).read_to_end(&mut data))
        .map_err(|e| why(&e))?;
    let names = Names {
        layer: &name,
        ..*names
    };
    let drawing = svg::read(&data, &names).map_err(|e| why(&e))?;
    Ok((name, drawing))
}

/// Why a file is not read, in the language of the window.
pub fn refusal(e: &svg::Error) -> String {
    let limit = |key: &str, n: usize| trf(key, &[("n", (n as i64).into())]);
    match e {
        svg::Error::TooLarge => limit("why-drawing-large", svg::MAX_BYTES >> 20),
        svg::Error::Packed => tr("why-drawing-packed").to_owned(),
        svg::Error::NotSvg(e) => trf("why-drawing-damaged", &[("why", e.as_str().into())]),
        svg::Error::NoSize => tr("why-drawing-no-size").to_owned(),
        svg::Error::TooWide => limit("why-drawing-wide", MAX_COMP_SIDE as usize),
        svg::Error::TooManyShapes => limit("why-drawing-shapes", svg::MAX_SHAPES),
        svg::Error::Empty => tr("why-drawing-empty").to_owned(),
    }
}

/// What did not come over, by the names of the files.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Missed(pub Vec<(String, Vec<LeftOut>)>);

fn said(what: What) -> &'static str {
    tr(match what {
        What::Text => "drawing-left-text",
        What::Picture => "drawing-left-picture",
        What::Pattern => "drawing-left-pattern",
        What::Mask => "drawing-left-mask",
        What::Filter => "drawing-left-filter",
        What::GroupOpacity => "drawing-left-group-opacity",
        What::GroupBlend => "drawing-left-group-blend",
        What::Isolation => "drawing-left-isolation",
        What::FocalPoint => "drawing-left-focal-point",
        What::Spread => "drawing-left-spread",
        What::StretchedLine => "drawing-left-stretched-line",
        What::Dashes => "drawing-left-dashes",
        What::ClipWithHoles => "drawing-left-clip-holes",
        What::Clip => "drawing-left-clip",
    })
}

/// The list of what did not come over, file by file.
pub fn missed(ctx: &egui::Context, m: &Missed) -> Outcome {
    let mut out = Outcome::Stay;
    let resp = egui::Modal::new(egui::Id::unique("drawing-missed"))
        .frame(dialogs::frame(ctx))
        .show(ctx, |ui| {
            ui.set_width(480.0);
            let dim = widgets::palette(ui).text_dim;
            dialogs::title(ui, tr("drawing-missed-title"));
            ui.add_space(4.0);
            ui.label(RichText::new(tr("drawing-missed-body")).color(dim));
            ui.add_space(8.0);
            let most = (ui.ctx().content_rect().height() - 260.0).clamp(80.0, 360.0);
            dialogs::scrolled(ui).max_height(most).show(ui, |ui| {
                ui.set_width(ui.available_width());
                for (file, list) in &m.0 {
                    ui.add(egui::Label::new(RichText::new(file).strong()).truncate());
                    for l in list {
                        let times = [("n", (l.times as i64).into())];
                        let mut more = trf("drawing-missed-times", &times);
                        if !l.at.is_empty() {
                            let at = [("name", l.at.as_str().into())];
                            more = format!("{more} {}", trf("drawing-missed-at", &at));
                        }
                        ui.label(said(l.what));
                        ui.add(egui::Label::new(RichText::new(more).color(dim)).truncate());
                        ui.add_space(4.0);
                    }
                    ui.add_space(6.0);
                }
            });
            ui.add_space(12.0);
            dialogs::last_row(ui, |ui| {
                let text = RichText::new(tr("button-ok")).color(Color32::BLACK);
                let ok = egui::Button::new(text).fill(widgets::palette(ui).main);
                if ui.add(ok).clicked() {
                    out = Outcome::Close;
                }
            });
        });
    if out == Outcome::Stay && resp.should_close() {
        out = Outcome::Close;
    }
    out
}
