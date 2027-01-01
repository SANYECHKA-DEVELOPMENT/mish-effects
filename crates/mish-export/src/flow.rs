// SPDX-License-Identifier: GPL-3.0-only
//! What is drawn goes to other threads, which bring it to the file while the next frame is drawn:
//! the graphics card, the encoder and the processor have something to do at the same time.

use crate::layers::{self, Picture};
use crate::part::Part;
use crate::report::{self, ExportError};
use mish_core::{Id, Project};
use mish_media::client::{Encoder, MediaClient};
use mish_render::{FootageMedia, Leaving, Media, RenderSettings};
use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use std::sync::{Mutex, PoisonError};

/// Pictures that wait and are written take at most about so much memory.
const MOST: usize = 768 << 20;

/// How many pictures of so many bytes may be on their way, `wanted` at most and one at least.
pub fn at_once(bytes: usize, wanted: usize) -> usize {
    (MOST / bytes.max(1)).clamp(1, wanted.max(1))
}

/// Cores that write pictures. The one that draws needs some as well.
pub fn writers() -> usize {
    std::thread::available_parallelism().map_or(1, |n| n.get().saturating_sub(2).clamp(1, 8))
}

/// Frames of footage are decoded so many frames before they are drawn.
pub const AHEAD: i64 = 2;

/// Has the footage of the frames that are named decoded, so that whoever draws finds it ready.
pub fn footage(
    project: &Project,
    comp: Id,
    settings: &RenderSettings,
    media: &FootageMedia,
    frames: Receiver<i64>,
) {
    let Some(c) = project.comp(comp) else { return };
    let mut kept = 0;
    for f in frames {
        let t = c.settings.frame_rate.frame_to_time(f);
        // What is wrong with it is said when it is drawn.
        let Ok(plan) = mish_render::plan(project, comp, t, settings) else {
            continue;
        };
        let all = plan.footage();
        let wanted = all.len() * (AHEAD as usize + 2);
        if wanted > kept {
            kept = wanted;
            media.keep_at_least(kept);
        }
        for (item, seconds) in all {
            let _ = media.frame(item, seconds);
        }
    }
}

/// The pixels of a frame, 16 bits a channel.
pub enum Pixels {
    Leaving(Leaving),
    /// As the encoder takes them.
    Planes(Leaving),
    /// Of one that is too large for the graphics card to give at once.
    Here(Vec<u16>),
}

/// A frame of a movie with its sound.
pub struct Step {
    pub width: u32,
    pub height: u32,
    pub pixels: Pixels,
    pub sound: Option<Vec<f32>>,
}

/// Encodes what comes, in order, and finishes the file when no more does.
pub fn movie(
    mut client: MediaClient,
    enc: Encoder,
    steps: Receiver<Step>,
) -> Result<(), ExportError> {
    for s in steps {
        match s.pixels {
            Pixels::Leaving(l) => client.encode_video_with(&enc, s.width, s.height, |to| {
                l.finish(to).map_err(ExportError::from)
            })?,
            Pixels::Planes(l) => client.encode_planes(&enc, s.width, s.height, |to| {
                l.finish(to).map_err(ExportError::from)
            })?,
            Pixels::Here(px) => client.encode_video(&enc, s.width, s.height, &px)?,
        }
        if let Some(sound) = s.sound {
            client.encode_audio(&enc, &sound)?;
        }
    }
    client.encode_finish(enc)?;
    Ok(())
}

/// How a picture is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Still {
    Png8,
    Png16,
    Exr,
}

pub enum Values {
    Leaving(Leaving),
    Here(Vec<f32>),
}

pub struct Shot {
    pub frame: i64,
    pub width: u32,
    pub height: u32,
    pub values: Values,
    /// What an EXR has besides: the layers, each by itself.
    pub beside: Vec<Picture>,
    pub out: PathBuf,
}

/// Writes pictures until no more come. Several of these take from the same `shots`; the first
/// frame that could not be written is kept in `failed`, and then they stop.
pub fn stills(
    kind: Still,
    shots: &Mutex<Receiver<Shot>>,
    failed: &Mutex<Option<(i64, ExportError)>>,
) {
    let lock = |m: &Mutex<Option<(i64, ExportError)>>| -> bool {
        m.lock().unwrap_or_else(PoisonError::into_inner).is_some()
    };
    loop {
        let next = {
            let shots = shots.lock().unwrap_or_else(PoisonError::into_inner);
            shots.recv()
        };
        // The rest is taken and dropped, or whoever draws would wait for ever.
        let Ok(shot) = next else { return };
        if lock(failed) {
            continue;
        }
        let frame = shot.frame;
        if let Err(e) = write(kind, shot) {
            let mut first = failed.lock().unwrap_or_else(PoisonError::into_inner);
            if first.as_ref().is_none_or(|(f, _)| *f > frame) {
                *first = Some((frame, e));
            }
        }
    }
}

fn write(kind: Still, shot: Shot) -> Result<(), ExportError> {
    let (w, h) = (shot.width, shot.height);
    let whole = |v: Values, most: f32| -> Result<Vec<u16>, ExportError> {
        match v {
            Values::Leaving(l) => {
                let mut bytes = vec![0; l.len()];
                l.finish(&mut bytes)?;
                let two = bytes.chunks_exact(2);
                Ok(two.map(|b| u16::from_le_bytes([b[0], b[1]])).collect())
            }
            Values::Here(px) => {
                let one = |v: &f32| (v.clamp(0.0, 1.0) * most).round() as u16;
                Ok(px.iter().map(one).collect())
            }
        }
    };
    let part = Part::new(&shot.out);
    let to = part.path();
    let size = || {
        let kind = image::error::ParameterErrorKind::DimensionMismatch;
        image::ImageError::Parameter(image::error::ParameterError::from_kind(kind))
    };
    let done = match kind {
        Still::Png8 => {
            let px = whole(shot.values, 255.0)?;
            let px: Vec<u8> = px.into_iter().map(|v| v as u8).collect();
            image::save_buffer(to, &px, w, h, image::ColorType::Rgba8)
        }
        Still::Png16 => {
            let px = whole(shot.values, 65535.0)?;
            image::ImageBuffer::<image::Rgba<u16>, _>::from_raw(w, h, px)
                .ok_or_else(size)
                .and_then(|img| img.save(to))
        }
        Still::Exr => {
            let px = match shot.values {
                Values::Here(px) => px,
                Values::Leaving(l) => {
                    let mut bytes = vec![0; l.len()];
                    l.finish(&mut bytes)?;
                    let four = bytes.chunks_exact(4);
                    four.map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
                        .collect()
                }
            };
            if !shot.beside.is_empty() {
                let mut all = vec![(String::new(), px)];
                all.extend(shot.beside);
                layers::write(to, [w, h], all).map_err(|e| report::layered(shot.out, e))?;
                return part.finish();
            }
            image::ImageBuffer::<image::Rgba<f32>, _>::from_raw(w, h, px)
                .ok_or_else(size)
                .and_then(|img| img.save(to))
        }
    };
    done.map_err(|e| report::picture(shot.out.clone(), e))?;
    part.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn large_pictures_wait_in_smaller_numbers() {
        let of = |w: usize, h: usize, each: usize| at_once(w * h * each, 8);
        assert_eq!(of(1920, 1080, 16), 8);
        assert_eq!(of(3840, 2160, 16), 6);
        assert_eq!(of(7680, 4320, 16), 1);
        assert_eq!(at_once(0, 3), 3);
        assert_eq!(at_once(1, 0), 1);
    }
}
