// SPDX-License-Identifier: GPL-3.0-only
//! A picture behind the panels, as large as the window: the one of the theme, or one of the user's
//! own. That is a file on this computer that only the settings name. Nothing of either is in a
//! project or in what is rendered, and around the composition everything stays grey.

use crate::i18n::tr;
use crate::theme::{Palette, contrast};
use crate::why::why;
use egui::{Color32, ColorImage, Context, Painter, Pos2, Rect, TextureHandle, TextureOptions};
use serde::{Deserialize, Serialize};
use std::io;
use std::path::Path;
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

/// Which one it is.
#[derive(Clone, Debug, PartialEq)]
enum Of {
    File(String),
    /// Of the theme with these colours, which it is brought in line with.
    Theme(&'static [u8], Palette),
}

/// The picture that the settings name, or that of the theme, read in the background.
#[derive(Default)]
pub struct Backdrop {
    of: Option<Of>,
    load: Option<Load>,
}

impl Backdrop {
    /// Once in a frame, before the panels.
    pub fn follow(&mut self, ctx: &Context, own: &Own, theme: Option<&'static [u8]>, p: &Palette) {
        let of = match &own.file {
            Some(f) => Some(Of::File(f.clone())),
            None => theme.map(|t| Of::Theme(t, *p)),
        };
        if self.of != of {
            self.load = of.as_ref().map(|of| match of.clone() {
                Of::File(f) => start(ctx, move || read(Path::new(&f))),
                Of::Theme(bytes, p) => start(ctx, move || of_theme(bytes, &p)),
            });
            self.of = of;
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
                alpha: match self.of {
                    Some(Of::Theme(..)) => 255,
                    _ => (own.strength * strongest(p) * 255.0).round() as u8,
                },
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

    /// It is on its way, so the window does not look yet as it will.
    pub fn is_coming(&self) -> bool {
        matches!(self.load, Some(Load::Reading(_)))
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

fn start(
    ctx: &Context,
    read: impl FnOnce() -> Result<ColorImage, Problem> + Send + 'static,
) -> Load {
    let (tx, rx) = mpsc::channel();
    let ctx = ctx.clone();
    let read = move || {
        let _ = tx.send(read());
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

/// The picture of a theme in its colours. What is darkest in it is the panel of a dark theme, and
/// what is lightest as light as the text allows; in a light theme it is the other way around. So it
/// goes with the theme, keeps its own colours between the two, and is read over everywhere.
fn of_theme(bytes: &[u8], p: &Palette) -> Result<ColorImage, Problem> {
    let image = image::load_from_memory(bytes).map_err(|_| Problem::Unreadable)?;
    let mut image = image.into_rgba8();
    // How far from the ground its tones go, but for a few points.
    let from = |v: u8| if p.light { 255 - v } else { v };
    let mut count = [0usize; 256];
    for q in image.pixels() {
        count[usize::from(q.0[..3].iter().map(|v| from(*v)).max().unwrap_or(0))] += 1;
    }
    let few = (image.width() * image.height()) as usize / 500;
    let mut left = 0;
    let most = (1..256usize).rev().find(|v| {
        left += count[*v];
        left > few
    });
    let most = most.unwrap_or(255) as f32;
    let end = furthest(p);
    for q in image.pixels_mut() {
        for (v, (ground, end)) in q.0[..3]
            .iter_mut()
            .zip(p.panel.to_array().into_iter().zip(end))
        {
            let part = (f32::from(from(*v)) / most).min(1.0);
            let ground = f32::from(ground);
            *v = (ground + (f32::from(end) - ground) * part).round() as u8;
        }
    }
    let size = [image.width() as usize, image.height() as usize];
    Ok(ColorImage::from_rgba_unmultiplied(size, image.as_raw()))
}

/// The lightest colour there can be under the text of a dark theme, or the darkest under that of a
/// light one, for everything to be read as on a panel: a grey, but nowhere on the other side of the
/// panel. A picture of the user's own may be stronger, as it can be made fainter in the settings.
fn furthest(p: &Palette) -> [u8; 3] {
    let ground = p.panel.to_array();
    let at = |far: u8| {
        [0, 1, 2].map(|c| match p.light {
            true => (255 - far).min(ground[c]),
            false => far.max(ground[c]),
        })
    };
    let read = |far: &u8| {
        let [r, g, b] = at(*far);
        let under = Color32::from_rgb(r, g, b);
        let rest = [p.text_dim, p.accent, p.warn, p.error];
        contrast(p.text, under) >= 7.0
            && rest.iter().all(|c| contrast(*c, under) >= 4.5)
            && contrast(p.text_faint, under) >= 3.0
    };
    at((0..=255).take_while(read).last().unwrap_or(0))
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
    use std::collections::HashSet;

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

    /// Whatever is in the picture of a theme, all that is written over it is read as well as on
    /// the panels without one. There is still something to be seen of it, and it is not large.
    #[test]
    fn pictures_of_themes_leave_the_text_as_it_is() {
        let check = |t: Theme, picture: &'static [u8]| {
            assert!(picture.len() < 400_000, "{t:?}: {}", picture.len());
            let p = t.palette();
            let shown = of_theme(picture, &p).expect("a picture");
            let [width, height] = shown.resolution();
            assert!((1200..=SIDE as usize).contains(&width), "{t:?}: {width}");
            assert!(width > height, "{t:?}");
            let colours: HashSet<Color32> = shown.pixels().iter().copied().collect();
            for c in &colours {
                assert!(contrast(p.text, *c) >= 7.0, "{t:?} text on {c:?}");
                for over in [p.text_dim, p.accent, p.warn, p.error] {
                    assert!(contrast(over, *c) >= 4.5, "{t:?} {over:?} on {c:?}");
                }
                // The names of parts of a panel.
                assert!(contrast(p.text_faint, *c) >= 3.0, "{t:?} faint on {c:?}");
            }
            let most = colours.iter().map(|c| contrast(*c, p.panel));
            let most = most.fold(1.0, f64::max);
            assert!(most > 1.5, "{t:?} is hardly to be seen: {most}");
        };
        let all = Theme::all().filter_map(|t| Some((t, t.picture()?)));
        let all: Vec<_> = all.collect();
        // There are dozens, and each takes a while without optimisation.
        let at_once = std::thread::available_parallelism().map_or(1, |n| n.get());
        std::thread::scope(|s| {
            for some in all.chunks(all.len().div_ceil(at_once)) {
                s.spawn(move || some.iter().for_each(|(t, picture)| check(*t, picture)));
            }
        });
        let bytes: usize = all.iter().map(|(_, picture)| picture.len()).sum();
        assert!(bytes < 12_000_000, "all of them: {bytes}");
    }
}
