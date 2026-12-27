// SPDX-License-Identifier: GPL-3.0-only
//! A picture of the user's own behind the panels, as large as the window. It is a file on this
//! computer that only the settings name: nothing of it is in a project or in what is rendered,
//! and around the composition everything stays grey.

use crate::i18n::tr;
use crate::theme::{Palette, contrast};
use crate::why::why;
use egui::{Color32, ColorImage, Context, Painter, Pos2, Rect, TextureHandle, TextureOptions};
use serde::{Deserialize, Serialize};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, TryRecvError};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Own {
    pub file: Option<String>,
    /// A part of how strong it can be, from [`LEAST`] to 1.
    pub strength: f32,
}

pub const LEAST: f32 = 0.1;

impl Default for Own {
    fn default() -> Own {
        Own {
            file: None,
            strength: 0.7,
        }
    }
}

impl Own {
    pub fn checked(mut self) -> Own {
        if !self.strength.is_finite() {
            self.strength = Own::default().strength;
        }
        self.strength = self.strength.clamp(LEAST, 1.0);
        self
    }
}

/// Larger ones are made smaller: it is seen faintly, and no screen needs more.
const SIDE: u32 = 2560;
/// More than any picture that is meant to be looked at.
const MOST_SIDE: u32 = 20_000;

/// Why it cannot be shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Problem {
    System(io::ErrorKind),
    /// It is no picture, or a broken one.
    Unreadable,
}

enum Load {
    Reading(Receiver<Result<ColorImage, Problem>>),
    Here(TextureHandle),
    Failed(Problem),
}

/// What the panels paint.
#[derive(Clone)]
struct Shown {
    texture: TextureHandle,
    alpha: u8,
}

fn slot() -> egui::Id {
    egui::Id::unique("mish-backdrop")
}

/// The picture that the settings name, read in the background.
#[derive(Default)]
pub struct Backdrop {
    of: Option<String>,
    load: Option<Load>,
}

impl Backdrop {
    /// Once in a frame, before the panels.
    pub fn follow(&mut self, ctx: &Context, own: &Own, p: &Palette) {
        if self.of != own.file {
            self.of.clone_from(&own.file);
            self.load = own.file.as_deref().map(|f| start(ctx, f.into()));
        }
        if let Some(Load::Reading(rx)) = &self.load {
            match rx.try_recv() {
                Ok(Ok(image)) => {
                    let t = ctx.load_texture("backdrop", image, TextureOptions::LINEAR);
                    self.load = Some(Load::Here(t));
                }
                Ok(Err(e)) => self.load = Some(Load::Failed(e)),
                Err(TryRecvError::Disconnected) => {
                    self.load = Some(Load::Failed(Problem::Unreadable));
                }
                Err(TryRecvError::Empty) => {}
            }
        }
        let shown = match &self.load {
            Some(Load::Here(t)) => Some(Shown {
                texture: t.clone(),
                alpha: (own.strength * strongest(p) * 255.0).round() as u8,
            }),
            _ => None,
        };
        ctx.data_mut(|d| match shown {
            Some(s) => {
                d.insert_temp(slot(), s);
            }
            None => d.remove::<Shown>(slot()),
        });
    }

    /// Why there is none though one was chosen, in the language of the window.
    pub fn problem(&self) -> Option<String> {
        match self.load {
            Some(Load::Failed(Problem::System(kind))) => Some(why(&io::Error::from(kind))),
            Some(Load::Failed(Problem::Unreadable)) => Some(tr("why-unsupported").to_owned()),
            _ => None,
        }
    }
}

fn start(ctx: &Context, file: PathBuf) -> Load {
    let (tx, rx) = mpsc::channel();
    let ctx = ctx.clone();
    let read = move || {
        let _ = tx.send(read(&file));
        ctx.request_repaint();
    };
    let thread = std::thread::Builder::new().name("backdrop".into());
    match thread.spawn(read) {
        Ok(_) => Load::Reading(rx),
        Err(e) => Load::Failed(Problem::System(e.kind())),
    }
}

fn read(file: &Path) -> Result<ColorImage, Problem> {
    let system = |e: io::Error| Problem::System(e.kind());
    let picture = |e: image::ImageError| match e {
        image::ImageError::IoError(e) if e.kind() != io::ErrorKind::UnexpectedEof => {
            Problem::System(e.kind())
        }
        _ => Problem::Unreadable,
    };
    let reader = image::ImageReader::open(file).map_err(system)?;
    // By what is in it: its name may say something else.
    let mut reader = reader.with_guessed_format().map_err(system)?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MOST_SIDE);
    limits.max_image_height = Some(MOST_SIDE);
    reader.limits(limits);
    let mut image = reader.decode().map_err(picture)?;
    if image.width().max(image.height()) > SIDE {
        image = image.thumbnail(SIDE, SIDE);
    }
    let image = image.into_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    Ok(ColorImage::from_rgba_unmultiplied(size, image.as_raw()))
}

/// How strong a picture can be for the text over it to be read, whatever is in the picture: over
/// one that is all white in a dark theme, and all black in a light one.
fn strongest(p: &Palette) -> f32 {
    let worst = if p.light { 0.0 } else { 255.0 };
    let read = |alpha: f32| {
        [p.panel, p.base].iter().all(|ground| {
            let mix = |v: u8| (f32::from(v) + (worst - f32::from(v)) * alpha).round() as u8;
            let under = Color32::from_rgb(mix(ground.r()), mix(ground.g()), mix(ground.b()));
            contrast(p.text, under) >= 4.5 && contrast(p.text_dim, under) >= 3.0
        })
    };
    let steps = 1..=100;
    let most = steps.map(|n| n as f32 / 100.0).take_while(|a| read(*a));
    most.last().unwrap_or(0.0)
}

/// The part of the picture that is behind `rect`: it covers the window, and is cut where its
/// sides are not those of the window.
pub fn paint(p: &Painter, rect: Rect) {
    let Some(s) = p.ctx().data(|d| d.get_temp::<Shown>(slot())) else {
        return;
    };
    let window = p.ctx().content_rect();
    let own = s.texture.resolution_vec2();
    let scale = (window.width() / own.x).max(window.height() / own.y);
    let whole = Rect::from_center_size(window.center(), own * scale);
    let uv = |q: Pos2| ((q - whole.min) / whole.size()).to_pos2();
    let uv = Rect::from_min_max(uv(rect.min), uv(rect.max));
    let tint = Color32::from_white_alpha(s.alpha);
    p.image(s.texture.id(), rect, uv, tint);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Theme;

    /// In every theme there is something to be seen of it, and the text is read over it.
    #[test]
    fn a_picture_is_as_strong_as_the_text_allows() {
        for t in Theme::all() {
            let most = strongest(&t.palette());
            assert!((0.05..0.6).contains(&most), "{t:?}: {most}");
        }
    }

    #[test]
    fn pictures_are_read_by_what_is_in_them() {
        let dir = std::env::temp_dir().join(format!("mish-backdrop-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a folder");
        let wide = image::RgbaImage::from_pixel(4000, 10, image::Rgba([200, 100, 50, 255]));
        // The name says something else than the file.
        let file = dir.join("wide.jpg");
        let format = image::ImageFormat::Png;
        wide.save_with_format(&file, format).expect("written");
        let got = read(&file).expect("a picture");
        assert_eq!(
            got.resolution()[0],
            SIDE as usize,
            "not larger than a screen"
        );
        assert_eq!(got.pixels()[0], Color32::from_rgb(200, 100, 50));

        std::fs::write(dir.join("no.png"), "no picture").expect("written");
        assert_eq!(read(&dir.join("no.png")), Err(Problem::Unreadable));
        let gone = read(&dir.join("gone.png"));
        assert_eq!(gone, Err(Problem::System(io::ErrorKind::NotFound)));
        std::fs::remove_dir_all(&dir).expect("clean");
    }

    #[test]
    fn a_strength_from_elsewhere_is_brought_into_its_range() {
        for (given, want) in [(0.0, LEAST), (7.0, 1.0), (0.5, 0.5), (f32::NAN, 0.7)] {
            let own = Own {
                strength: given,
                ..Own::default()
            };
            assert_eq!(own.checked().strength, want, "{given}");
        }
    }
}
