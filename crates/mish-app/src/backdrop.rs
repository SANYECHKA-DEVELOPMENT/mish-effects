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

/// So many pictures of themes are kept as they were shown: going back to one takes no time,
/// which is what happens when themes are tried one after the other. They are kept only as long
/// as a picture of a theme is shown: without one nothing of them stays in memory.
const KEPT: usize = 6;

/// The picture that the settings name, or that of the theme, read in the background.
#[derive(Default)]
pub struct Backdrop {
    of: Option<Of>,
    load: Option<Load>,
    /// Those of themes that were shown last, in their colours, the newest last.
    kept: Vec<(Of, TextureHandle)>,
    /// The one of the theme before, shown until the one of this theme is there: a window
    /// without any for a moment is seen more than one in the tones of the theme before.
    before: Option<TextureHandle>,
}

impl Backdrop {
    /// Once in a frame, before the panels.
    pub fn follow(&mut self, ctx: &Context, own: &Own, theme: Option<&'static [u8]>, p: &Palette) {
        let of = match &own.file {
            Some(f) => Some(Of::File(f.clone())),
            None => theme.map(|t| Of::Theme(t, *p)),
        };
        if self.of != of {
            let was = match (&self.of, &self.load, &of) {
                // From the picture of one theme to that of another.
                (Some(Of::Theme(..)), Some(Load::Here(t)), Some(Of::Theme(..))) => Some(t.clone()),
                _ => None,
            };
            let kept = of.as_ref().and_then(|of| {
                let found = self.kept.iter().position(|(which, _)| which == of)?;
                // Asked for again, so it is the last one to go.
                let again = self.kept.remove(found);
                self.kept.push(again);
                self.kept.last().map(|(_, t)| t.clone())
            });
            self.load = match (kept, &of) {
                (Some(t), _) => Some(Load::Here(t)),
                (None, Some(Of::File(f))) => {
                    let f = f.clone();
                    Some(start(ctx, move || read(Path::new(&f))))
                }
                (None, Some(Of::Theme(bytes, p))) => {
                    let (bytes, p) = (*bytes, *p);
                    Some(start(ctx, move || of_theme(bytes, &p)))
                }
                (None, None) => None,
            };
            self.before = was.filter(|_| self.is_coming());
            if !matches!(of, Some(Of::Theme(..))) {
                self.kept.clear();
            }
            self.of = of;
        }
        if let Some(Load::Reading(rx)) = &self.load {
            match rx.try_recv() {
                Ok(Ok(image)) => {
                    let t = ctx.load_texture("backdrop", image, TextureOptions::LINEAR);
                    if let Some(of @ Of::Theme(..)) = &self.of {
                        self.kept.push((of.clone(), t.clone()));
                        let more = self.kept.len().saturating_sub(KEPT);
                        self.kept.drain(..more);
                    }
                    self.load = Some(Load::Here(t));
                }
                Ok(Err(e)) => self.load = Some(Load::Failed(e)),
                Err(TryRecvError::Disconnected) => {
                    self.load = Some(Load::Failed(Problem::Unreadable));
                }
                Err(TryRecvError::Empty) => {}
            }
            if !self.is_coming() {
                self.before = None;
            }
        }
        let alpha = match self.of {
            Some(Of::Theme(..)) => 255,
            _ => (own.strength * strongest(p) * 255.0).round() as u8,
        };
        let texture = match &self.load {
            Some(Load::Here(t)) => Some(t.clone()),
            Some(Load::Reading(_)) => self.before.clone(),
            _ => None,
        };
        let shown = texture.map(|texture| Shown { texture, alpha });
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
    // Without opacity: no picture of a theme has any, and it is a pass over the pixels less.
    let mut image = image.into_rgb8();
    // How far from the ground its tones go, but for a few points.
    let from = |v: u8| if p.light { 255 - v } else { v };
    let mut count = [0usize; 256];
    for [r, g, b] in image.as_chunks::<3>().0 {
        // The furthest of the three: the lightest in a dark theme, the darkest in a light one.
        let far = if p.light {
            255 - *r.min(g).min(b)
        } else {
            *r.max(g).max(b)
        };
        count[usize::from(far)] += 1;
    }
    let few = (image.width() * image.height()) as usize / 500;
    let mut left = 0;
    let most = (1..256usize).rev().find(|v| {
        left += count[*v];
        left > few
    });
    let most = most.unwrap_or(255) as f32;
    let end = furthest(p);
    let ground = p.panel.to_array();
    // A tone becomes another by its own value alone: 256 answers for each of red, green and
    // blue are worked out once, and a pixel only looks its three up. This is done for more
    // than a million pixels, in a program built without optimisation too.
    let tone: [[u8; 256]; 3] = std::array::from_fn(|c| {
        std::array::from_fn(|v| {
            let part = (f32::from(from(v as u8)) / most).min(1.0);
            let ground = f32::from(ground[c]);
            (ground + (f32::from(end[c]) - ground) * part).round() as u8
        })
    });
    for [r, g, b] in image.as_chunks_mut::<3>().0 {
        *r = tone[0][usize::from(*r)];
        *g = tone[1][usize::from(*g)];
        *b = tone[2][usize::from(*b)];
    }
    let size = [image.width() as usize, image.height() as usize];
    Ok(ColorImage::from_rgb(size, image.as_raw()))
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

    /// The tones of a picture worked out pixel by pixel, as they are meant.
    fn toned_plainly(bytes: &[u8], p: &Palette) -> ColorImage {
        let mut image = image::load_from_memory(bytes)
            .expect("a picture")
            .into_rgba8();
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
        ColorImage::from_rgba_unmultiplied(size, image.as_raw())
    }

    /// Looking the tones up gives the pixels that working each of them out gives, in a dark
    /// theme and in a light one.
    #[test]
    fn tones_looked_up_are_the_tones_worked_out() {
        let with_pictures: Vec<Theme> = Theme::all().filter(|t| t.picture().is_some()).collect();
        let dark = with_pictures.iter().find(|t| !t.palette().light);
        let light = with_pictures.iter().find(|t| t.palette().light);
        for t in [dark, light].into_iter().flatten() {
            let (picture, p) = (t.picture().expect("a picture"), t.palette());
            let looked_up = of_theme(picture, &p).expect("a picture");
            assert!(looked_up == toned_plainly(picture, &p), "{t:?}");
        }
        assert!(dark.is_some() && light.is_some(), "one of each to look at");
    }

    #[test]
    #[ignore = "prints how long the picture of a theme takes"]
    fn how_long_the_picture_of_a_theme_takes() {
        let t = Theme::all().find(|t| t.picture().is_some()).expect("one");
        let (picture, p) = (t.picture().expect("a picture"), t.palette());
        let median = |work: &dyn Fn()| {
            let mut times: Vec<f64> = (0..7)
                .map(|_| {
                    let start = std::time::Instant::now();
                    work();
                    start.elapsed().as_secs_f64() * 1000.0
                })
                .collect();
            times.sort_by(f64::total_cmp);
            times[times.len() / 2]
        };
        let plainly = median(&|| drop(toned_plainly(picture, &p)));
        let looked_up = median(&|| drop(of_theme(picture, &p)));
        println!("{t:?}: worked out {plainly:.0} ms, looked up {looked_up:.0} ms");
    }

    /// Themes are tried one after the other: one that was shown is there at once when it is
    /// chosen again, and until a new one has come the one before stays.
    #[test]
    fn a_picture_shown_before_is_there_at_once() {
        let ctx = Context::default();
        let with_pictures: Vec<Theme> = Theme::all().filter(|t| t.picture().is_some()).collect();
        let (a, b) = (with_pictures[0], with_pictures[1]);
        let (own, mut backdrop) = (Own::default(), Backdrop::default());
        let shown = || {
            ctx.data(|d| d.get_temp::<Shown>(slot()))
                .map(|s| s.texture.id())
        };
        let show = |backdrop: &mut Backdrop, t: Theme| {
            backdrop.follow(&ctx, &own, t.picture(), &t.palette());
        };
        let arrive = |backdrop: &mut Backdrop, t: Theme| {
            let start = std::time::Instant::now();
            while backdrop.is_coming() {
                assert!(start.elapsed().as_secs() < 60, "{t:?} does not come");
                std::thread::sleep(std::time::Duration::from_millis(5));
                show(backdrop, t);
            }
        };

        show(&mut backdrop, a);
        assert!(backdrop.is_coming() && shown().is_none());
        arrive(&mut backdrop, a);
        let first = shown().expect("the first one");
        // Another theme: its picture is on its way, and the one before is still seen.
        show(&mut backdrop, b);
        assert!(backdrop.is_coming());
        assert_eq!(shown(), Some(first));
        arrive(&mut backdrop, b);
        let second = shown().expect("the second one");
        assert_ne!(second, first);
        // Back and forth: nothing is read again.
        for (t, texture) in [(a, first), (b, second), (a, first)] {
            show(&mut backdrop, t);
            assert!(!backdrop.is_coming(), "{t:?}");
            assert_eq!(shown(), Some(texture), "{t:?}");
        }
        // A theme without a picture has none from the first moment, and what was kept of the
        // others goes: nothing of a picture stays in memory when none is shown.
        let in_memory = || {
            let all = ctx.tex_manager();
            let all = all.read();
            all.allocated()
                .filter(|(_, m)| m.name == "backdrop")
                .count()
        };
        assert_eq!(in_memory(), 2);
        backdrop.follow(&ctx, &own, None, &a.palette());
        assert_eq!((shown(), in_memory()), (None, 0));
        // The same picture in other colours is another picture.
        backdrop.follow(&ctx, &own, a.picture(), &b.palette());
        assert!(backdrop.is_coming());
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
