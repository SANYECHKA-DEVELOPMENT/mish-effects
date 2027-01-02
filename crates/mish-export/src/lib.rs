// SPDX-License-Identifier: GPL-3.0-only
//! Writing a composition to files: movies through the media helper's encoders, PNG and
//! EXR sequences, moving pictures, WAV. Shared by the command line tool and the window's render queue.
#![forbid(unsafe_code)]

mod flow;
mod layers;
mod part;
mod report;

use flow::{Pixels, Shot, Step, Still, Values};
use mish_audio::{FootageAudio, Mixer, WavFormat, WavWriter};
use mish_core::layer::LayerKind;
use mish_core::{Comp, Id, Layer, Project};
use mish_media::client::MediaClient;
use mish_media::proto::{AudioCodec, AudioEncode, EncodeSettings, VideoCodec, VideoEncode};
use mish_render::{Engine, FootageMedia, Kept, RenderSettings};
use part::Part;
pub use report::{Broken, ExportError, Report, Unfit, Unread, Warning, Wrote};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, mpsc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Movie(VideoCodec),
    Png8,
    Png16,
    Exr,
    /// With every layer of the composition beside the finished picture.
    ExrLayers,
    Wav,
}

/// Every format by its name on the command line.
pub const KINDS: [(&str, Kind); 24] = [
    ("h264", Kind::Movie(VideoCodec::H264)),
    ("hevc", Kind::Movie(VideoCodec::Hevc)),
    ("hevc10", Kind::Movie(VideoCodec::HevcTen)),
    ("av1", Kind::Movie(VideoCodec::Av1)),
    ("vp9", Kind::Movie(VideoCodec::Vp9)),
    ("prores422proxy", Kind::Movie(VideoCodec::ProResProxy)),
    ("prores422lt", Kind::Movie(VideoCodec::ProResLt)),
    ("prores422", Kind::Movie(VideoCodec::ProRes422)),
    ("prores422hq", Kind::Movie(VideoCodec::ProRes422Hq)),
    ("prores4444", Kind::Movie(VideoCodec::ProRes4444)),
    ("prores4444xq", Kind::Movie(VideoCodec::ProRes4444Xq)),
    ("dnxhrlb", Kind::Movie(VideoCodec::DnxhrLb)),
    ("dnxhrsq", Kind::Movie(VideoCodec::DnxhrSq)),
    ("dnxhrhq", Kind::Movie(VideoCodec::DnxhrHq)),
    ("dnxhrhqx", Kind::Movie(VideoCodec::DnxhrHqx)),
    ("dnxhr444", Kind::Movie(VideoCodec::Dnxhr444)),
    ("gif", Kind::Movie(VideoCodec::Gif)),
    ("apng", Kind::Movie(VideoCodec::Apng)),
    ("webp", Kind::Movie(VideoCodec::Webp)),
    ("png", Kind::Png8),
    ("png16", Kind::Png16),
    ("exr", Kind::Exr),
    ("exrlayers", Kind::ExrLayers),
    ("wav", Kind::Wav),
];

pub fn kind(name: &str) -> Option<Kind> {
    KINDS.iter().find(|(n, _)| *n == name).map(|(_, k)| *k)
}

/// `name_####.png` with the frame number in place of the `#`s, or `_00000` before the
/// extension when there are none.
fn numbered(out: &Path, frame: i64) -> PathBuf {
    let s = out.to_string_lossy();
    if let (Some(a), Some(b)) = (s.find('#'), s.rfind('#')) {
        let width = b - a + 1;
        return PathBuf::from(format!("{}{:0width$}{}", &s[..a], frame, &s[b + 1..]));
    }
    let stem = out
        .file_stem()
        .map(|x| x.to_string_lossy().into_owned())
        .unwrap_or_default();
    let ext = out
        .extension()
        .map(|x| x.to_string_lossy().into_owned())
        .unwrap_or_default();
    out.with_file_name(format!("{stem}_{frame:05}.{ext}"))
}

/// Footage items used by `comp`, nested compositions included.
fn used_footage(project: &Project, comp: Id) -> Vec<Id> {
    let mut out = Vec::new();
    for c in used_comps(project, comp, |_| true) {
        for l in c.layers.values() {
            if let LayerKind::Footage { item } = l.kind
                && !out.contains(&item)
            {
                out.push(item);
            }
        }
    }
    out
}

/// `comp` and the compositions nested in it through layers that `through` accepts, each once.
fn used_comps(project: &Project, comp: Id, through: fn(&Layer) -> bool) -> Vec<&Comp> {
    let (mut seen, mut open) = (BTreeSet::new(), vec![comp]);
    let mut out = Vec::new();
    while let Some(id) = open.pop() {
        if let Some(c) = project.comp(id).filter(|_| seen.insert(id)) {
            open.extend(c.layers.values().filter_map(|l| match l.kind {
                LayerKind::Comp { item } if through(l) => Some(item),
                _ => None,
            }));
            out.push(c);
        }
    }
    out
}

/// Every footage the composition uses that cannot be read, with the reason.
fn unreadable(project: &Project, comp: Id, media: &FootageMedia) -> Vec<Unread> {
    used_footage(project, comp)
        .into_iter()
        .filter_map(|id| {
            media.info(id);
            media.error(id).map(|why| {
                let name = project.items.get(&id).map_or("?", |i| i.name.as_str());
                Unread {
                    name: name.to_owned(),
                    why,
                }
            })
        })
        .collect()
}

/// True when any footage under `comp` (nested compositions included) has sound.
fn has_audio(project: &Project, comp: Id, media: &FootageMedia) -> bool {
    let heard = used_comps(project, comp, |l| l.switches.audio);
    heard.into_iter().any(|c| {
        c.layers.values().any(|l| match l.kind {
            LayerKind::Footage { item } if l.switches.audio => {
                media.info(item).is_some_and(|i| i.audio.is_some())
            }
            _ => false,
        })
    })
}

#[derive(Clone, Debug)]
pub struct Export {
    pub kind: Kind,
    pub from: i64,
    pub to: i64,
    pub hardware: bool,
    /// For movies: `None` decides from the composition.
    pub audio: Option<Option<AudioCodec>>,
    /// Leave the background of the composition out, if the format says how opaque a pixel is.
    /// `None` decides from the format.
    pub transparent: Option<bool>,
    /// Render even when some footage cannot be read: those layers come out empty.
    pub allow_missing: bool,
}

const RATE: u32 = 48_000;

/// The expressions that did not work in the frames this thread has drawn.
fn broken(project: &Project) -> Vec<Warning> {
    let all = mish_expr::with(project, mish_render::plan::host(), |project, e| {
        let all = e.problems().into_iter();
        all.map(|p| Warning::Expression(Broken::of(p, project)))
            .collect()
    });
    all.unwrap_or_default()
}

impl Kind {
    /// What stands in the way of writing `c` like this. Known before anything is rendered.
    pub fn unfit(self, c: &Comp) -> Option<Unfit> {
        let (w, h) = (c.settings.width, c.settings.height);
        let Kind::Movie(codec) = self else {
            return None;
        };
        match codec {
            // Their colour has half the resolution of the picture.
            VideoCodec::H264 | VideoCodec::Hevc | VideoCodec::HevcTen | VideoCodec::Av1 => {
                (w % 2 == 1 || h % 2 == 1).then_some(Unfit::OddSides(w, h))
            }
            VideoCodec::DnxhrLb
            | VideoCodec::DnxhrSq
            | VideoCodec::DnxhrHq
            | VideoCodec::DnxhrHqx
            | VideoCodec::Dnxhr444 => {
                let [least_w, least_h] = DNXHR_LEAST;
                (w < least_w || h < least_h).then_some(Unfit::TooSmall(least_w, least_h))
            }
            VideoCodec::Webp => (w.max(h) > WEBP_MOST).then_some(Unfit::TooLarge(WEBP_MOST)),
            _ => None,
        }
    }

    /// Whether the format says how opaque a pixel is.
    pub fn alpha(self) -> bool {
        match self {
            Kind::Movie(c) => c.alpha(),
            Kind::Wav => false,
            Kind::Png8 | Kind::Png16 | Kind::Exr | Kind::ExrLayers => true,
        }
    }

    /// Whether the background is left out if nothing else was asked for: of films that are
    /// chosen for their alpha.
    pub fn usually_transparent(self) -> bool {
        matches!(self, Kind::Movie(c) if c.alpha() && !c.is_picture())
    }

    /// Whether every frame is a file of its own, with its number in the name.
    pub fn is_sequence(self) -> bool {
        matches!(self, Kind::Png8 | Kind::Png16 | Kind::Exr | Kind::ExrLayers)
    }

    /// The sound of a movie in such a file, if nothing else was asked for.
    pub fn usual_audio(self, extension: &str) -> Option<AudioCodec> {
        match (self, extension) {
            (Kind::Movie(c), _) if c.is_picture() => None,
            (Kind::Movie(_), "mov") => Some(AudioCodec::Pcm24),
            (Kind::Movie(_), "webm") => Some(AudioCodec::Opus),
            (Kind::Movie(_), _) => Some(AudioCodec::Aac),
            _ => None,
        }
    }
}

/// The smallest picture that DNxHR is defined for.
const DNXHR_LEAST: [u32; 2] = [256, 120];
/// The largest side of a WebP.
const WEBP_MOST: u32 = 16_383;

/// Whole numbers for a movie. Without an alpha channel the picture is composed over black.
fn sixteen(px: &[f32], alpha: bool) -> Vec<u16> {
    let pixel = |p: &[f32]| {
        let a = p[3].clamp(0.0, 1.0);
        let k = if alpha { 1.0 } else { a };
        [p[0] * k, p[1] * k, p[2] * k, if alpha { a } else { 1.0 }]
    };
    let all = px.chunks_exact(4).flat_map(pixel);
    all.map(|v| (v.clamp(0.0, 1.0) * 65535.0).round() as u16)
        .collect()
}

/// Render and write `comp` of `project` as `x` says. `progress` hears about every frame
/// (frames done, frames in all) and stops the export by returning `false`: frames written
/// so far stay, and so does the beginning of a movie or of sound if no other file has the
/// name. A file that was there is replaced only by a whole one.
pub fn export(
    engine: &mut Engine,
    project: &Project,
    comp: Id,
    out: &Path,
    x: &Export,
    progress: &mut dyn FnMut(i64, i64) -> bool,
) -> Result<Report, ExportError> {
    let c = project.comp(comp).ok_or(ExportError::NoComp)?;
    if let Some(why) = x.kind.unfit(c) {
        return Err(why.into());
    }
    let mut warnings = Vec::new();
    let fr = c.settings.frame_rate;
    let media = FootageMedia::new(MediaClient::new()?);
    media.sync(project);
    let bare = x.transparent.unwrap_or(x.kind.usually_transparent());
    let settings = RenderSettings {
        transparent: bare && x.kind.alpha(),
        ..RenderSettings::default()
    };
    let mixer = Mixer::new(RATE)?.with_host(mish_render::plan::host());
    let audio_src = FootageAudio::new(MediaClient::new()?, RATE);
    audio_src.sync(project);
    // A render with holes where footage should be is not a result: stop, unless asked.
    let missing = unreadable(project, comp, &media);
    if !missing.is_empty() {
        if !x.allow_missing {
            return Err(ExportError::Missing {
                files: missing,
                frame: None,
            });
        }
        warnings.push(Warning::Without(missing));
    }
    // What went wrong on the way does not stop it: the keyframes count there.
    let report = |wrote: Wrote, mut warnings: Vec<Warning>| {
        warnings.extend(broken(project));
        Report { wrote, warnings }
    };
    let samples_of = |frame: i64| mixer.sample_at(fr.frame_to_time(frame));
    let mix_range = |a: i64, b: i64| {
        let mut buf = vec![0.0f32; 2 * (b - a).max(0) as usize];
        mixer.render(project, comp, a, &mut buf, &audio_src);
        buf
    };
    // Footage that opened can still fail at a later frame: that is a hole as well.
    let light = matches!(x.kind, Kind::Exr | Kind::ExrLayers);
    let draw = |engine: &mut Engine, project: &Project, s: &RenderSettings, f: i64| {
        let before = engine.stats.missing_media;
        let frame = match light {
            true => engine.render_light_f32(project, comp, f, s, &media)?,
            false => engine.render_output_f32(project, comp, f, s, &media)?,
        };
        if engine.stats.missing_media > before && !x.allow_missing {
            return Err(ExportError::Missing {
                files: unreadable(project, comp, &media),
                frame: Some(f),
            });
        }
        Ok(frame)
    };
    // The same without waiting for it.
    let send = |engine: &mut Engine, f: i64, kept: Kept| {
        let before = engine.stats.missing_media;
        let frame = engine.send_output(project, comp, f, &settings, &media, kept)?;
        if engine.stats.missing_media > before && !x.allow_missing {
            return Err(ExportError::Missing {
                files: unreadable(project, comp, &media),
                frame: Some(f),
            });
        }
        Ok(frame)
    };
    let whole = |most: u16, alpha: bool| Kept::Whole { most, alpha };
    let frames = x.to - x.from;
    match x.kind {
        Kind::Wav => {
            let part = Part::new(out);
            let mut w = WavWriter::create(part.path(), RATE, WavFormat::Pcm24).map_err(|e| {
                ExportError::File {
                    path: out.to_path_buf(),
                    error: e.into(),
                }
            })?;
            let (a, b) = (samples_of(x.from), samples_of(x.to));
            let mut s = a;
            let mut stopped = false;
            while s < b {
                let done = fr.time_to_frame(mixer.time_of(s)) - x.from;
                if !progress(done.clamp(0, frames), frames) {
                    stopped = true;
                    break;
                }
                let n = (b - s).min(i64::from(RATE));
                w.write(&mix_range(s, s + n))?;
                s += n;
            }
            w.finish()?;
            if stopped {
                if s > a {
                    part.finish_short()?;
                }
                return Err(ExportError::Stopped);
            }
            part.finish()?;
            progress(frames, frames);
            let seconds = (b - a) as f64 / f64::from(RATE);
            Ok(report(Wrote::Sound { seconds }, warnings))
        }
        Kind::Png8 | Kind::Png16 | Kind::Exr | Kind::ExrLayers => {
            if let Some(dir) = out.parent() {
                std::fs::create_dir_all(dir)?;
            }
            let still = match x.kind {
                Kind::Png8 => Still::Png8,
                Kind::Png16 => Still::Png16,
                _ => Still::Exr,
            };
            let parts: Vec<(String, Project)> = match x.kind {
                Kind::ExrLayers => layers::named(c)
                    .into_iter()
                    .map(|l| (l.name, layers::alone(project, comp, l.id)))
                    .collect(),
                _ => Vec::new(),
            };
            let over_nothing = RenderSettings {
                transparent: true,
                ..settings
            };
            let kept = match still {
                Still::Png8 => whole(255, true),
                Still::Png16 => whole(65535, true),
                Still::Exr => Kept::Light,
            };
            // A picture that waits, and what is made of it.
            let one = c.settings.width as usize * c.settings.height as usize * 16;
            let bytes = one * (1 + parts.len());
            let writers = flow::at_once(bytes, flow::writers());
            let failed = Mutex::new(None);
            let (to, shots) = mpsc::sync_channel(1);
            let shots = Mutex::new(shots);
            let drawn = std::thread::scope(|s| {
                for _ in 0..writers {
                    s.spawn(|| flow::stills(still, &shots, &failed));
                }
                let (ahead, soon) = mpsc::channel();
                s.spawn(|| flow::footage(project, comp, &settings, &media, soon));
                // The writers end when `to` is dropped, however this ends.
                let to = to;
                for f in x.from..x.to {
                    if f + flow::AHEAD < x.to {
                        let _ = ahead.send(f + flow::AHEAD);
                    }
                    if !progress(f - x.from, frames) {
                        return Err(ExportError::Stopped);
                    }
                    if failed.lock().is_ok_and(|e| e.is_some()) {
                        break;
                    }
                    let (width, height, values) = match send(engine, f, kept)? {
                        Some(l) => (l.width, l.height, Values::Leaving(l)),
                        None => {
                            let (w, h, px) = draw(engine, project, &settings, f)?;
                            (w, h, Values::Here(px))
                        }
                    };
                    let mut beside = Vec::new();
                    for (name, alone) in &parts {
                        beside.push((name.clone(), draw(engine, alone, &over_nothing, f)?.2));
                    }
                    let shot = Shot {
                        frame: f,
                        width,
                        height,
                        values,
                        beside,
                        out: numbered(out, f),
                    };
                    if to.send(shot).is_err() {
                        break;
                    }
                }
                Ok(())
            });
            if let Ok(Some((_, e))) = failed.into_inner() {
                return Err(e);
            }
            drawn?;
            progress(frames, frames);
            Ok(report(Wrote::Frames(frames), warnings))
        }
        Kind::Movie(codec) => {
            let alpha = codec.alpha();
            let ext = out
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            let audio = match x.audio {
                Some(a) => a,
                None => (x.kind)
                    .usual_audio(&ext)
                    .filter(|_| has_audio(project, comp, &media)),
            };
            // Dropped after the client, whose helper holds the file.
            let part = Part::new(out);
            let mut client = MediaClient::for_writing()?;
            let settings_enc = EncodeSettings {
                video: Some(VideoEncode {
                    codec,
                    width: c.settings.width,
                    height: c.settings.height,
                    rate: [fr.num(), fr.den()],
                    pixel_aspect: c.settings.pixel_aspect,
                    bit_rate: None,
                    hardware: x.hardware,
                }),
                audio: audio.map(|codec| AudioEncode { codec, rate: RATE }),
            };
            let enc = client.encode_start(part.path(), settings_enc)?;
            let wrote = Wrote::Movie {
                frames,
                video: enc.video.clone().unwrap_or_default(),
                audio: enc.audio.clone(),
            };
            // The graphics card makes what the encoder takes.
            let mut takes = enc.takes.filter(|_| engine.makes_planes());
            // The next frame is drawn while this one is encoded. More of them would only wait.
            let bytes = c.settings.width as usize * c.settings.height as usize * 8;
            let (to, steps) = mpsc::sync_channel(flow::at_once(bytes, 2));
            let stopped = std::thread::scope(|s| {
                let writer = s.spawn(move || flow::movie(client, enc, steps));
                let feed = || -> Result<Option<i64>, ExportError> {
                    // The writer finishes the file when `to` is dropped, however this ends.
                    let to = to;
                    let (ahead, soon) = mpsc::channel();
                    s.spawn(|| flow::footage(project, comp, &settings, &media, soon));
                    for f in x.from..x.to {
                        if f + flow::AHEAD < x.to {
                            let _ = ahead.send(f + flow::AHEAD);
                        }
                        if !progress(f - x.from, frames) {
                            return Ok(Some(f));
                        }
                        let planes = match takes {
                            Some(p) => send(engine, f, Kept::Planes(p))?,
                            None => None,
                        };
                        let sent = match planes {
                            Some(l) => Some(Pixels::Planes(l)),
                            None => {
                                // One that is too large for it is so every time.
                                takes = None;
                                send(engine, f, whole(65535, alpha))?.map(Pixels::Leaving)
                            }
                        };
                        let (width, height, pixels) = match sent {
                            Some(p) => (c.settings.width, c.settings.height, p),
                            None => {
                                let (w, h, px) = draw(engine, project, &settings, f)?;
                                (w, h, Pixels::Here(sixteen(&px, alpha)))
                            }
                        };
                        let sound = audio
                            .is_some()
                            .then(|| mix_range(samples_of(f), samples_of(f + 1)));
                        let step = Step {
                            width,
                            height,
                            pixels,
                            sound,
                        };
                        // The writer has ended, and says why.
                        if to.send(step).is_err() {
                            break;
                        }
                    }
                    Ok(None)
                };
                let fed = feed();
                let wrote = writer
                    .join()
                    .unwrap_or_else(|p| std::panic::resume_unwind(p));
                let stopped = fed?;
                wrote?;
                Ok::<_, ExportError>(stopped)
            })?;
            if let Some(at) = stopped {
                if at > x.from {
                    part.finish_short()?;
                }
                return Err(ExportError::Stopped);
            }
            part.finish()?;
            progress(frames, frames);
            Ok(report(wrote, warnings))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sequence_names() {
        assert_eq!(
            numbered(Path::new("out/f_####.png"), 7),
            PathBuf::from("out/f_0007.png")
        );
        assert_eq!(
            numbered(Path::new("out/f.exr"), 12),
            PathBuf::from("out/f_00012.exr")
        );
    }

    #[test]
    fn kinds_by_name() {
        assert_eq!(kind("h264"), Some(Kind::Movie(VideoCodec::H264)));
        assert_eq!(kind("png16"), Some(Kind::Png16));
        assert_eq!(kind("gif"), Some(Kind::Movie(VideoCodec::Gif)));
        assert_eq!(kind("avi"), None);
        // Each has a name, and one.
        for c in VideoCodec::ALL {
            let named = KINDS.iter().filter(|(_, k)| *k == Kind::Movie(c));
            assert_eq!(named.count(), 1, "{c:?}");
        }
    }
}
