// SPDX-License-Identifier: GPL-3.0-only
//! The sound tracks of a file: what each one is, and several of them heard at once.

use crate::audio::{Track, channels};
use crate::source::Source;
use crate::video::Fail;
use ff::format::context::Input;
use ff::format::stream::Stream;
use ffmpeg_next as ff;
use mish_core::project::{MAX_SOUNDS, SoundTrack};
use mish_media::proto::AudioInfo;

/// A track that is not the main one is opened when it is first asked for. One that could not be
/// is not tried again.
enum Slot {
    Closed,
    Open(Box<Track>),
    Broken(String),
}

pub struct Sounds {
    source: Source,
    /// Stream of each track.
    streams: Vec<usize>,
    slots: Vec<Slot>,
    /// Place in these of the track that plays when none is named.
    main: usize,
    /// All tracks count their samples from here.
    origin: f64,
    pub info: AudioInfo,
}

fn is_sound(s: &Stream<'_>) -> bool {
    s.parameters().medium() == ff::media::Type::Audio
}

fn decodes(s: &Stream<'_>) -> bool {
    ff::decoder::find(s.parameters().id()).is_some()
}

/// The sound streams of a file, and the place among them of the one to play: FFmpeg's pick if
/// this build can decode it, else the first one it can. None without sound.
fn find(input: &Input) -> Option<(Vec<usize>, usize)> {
    let all: Vec<_> = input.streams().filter(is_sound).collect();
    let best = input.streams().best(ff::media::Type::Audio);
    let best = best.filter(decodes).map(|s| s.index());
    let pick = best.or_else(|| all.iter().find(|s| decodes(s)).map(|s| s.index()));
    let pick = pick.or_else(|| all.first().map(|s| s.index()))?;
    let streams: Vec<usize> = all.iter().map(|s| s.index()).collect();
    let main = streams.iter().position(|s| *s == pick)?;
    Some((streams, main))
}

/// What a track is called. Writers of MP4 and MOV keep the name in the handler, where others put
/// the name of a part of themselves.
fn name(s: &Stream<'_>) -> String {
    let said = s.metadata();
    let title = said.get("title").filter(|t| !t.trim().is_empty());
    let handler = said.get("handler_name").filter(|h| {
        let h = h.to_lowercase();
        !["handler", "core media", "mainconcept"]
            .iter()
            .any(|own| h.contains(own))
    });
    title.or(handler).unwrap_or_default().to_owned()
}

fn describe(input: &Input, streams: &[usize], main: usize) -> Vec<SoundTrack> {
    let listed = streams.iter().take(MAX_SOUNDS).enumerate();
    listed
        .filter_map(|(i, s)| {
            let s = input.stream(*s)?;
            let language = s.metadata().get("language").unwrap_or_default().to_owned();
            Some(SoundTrack {
                name: name(&s),
                language: Some(language).filter(|l| l != "und").unwrap_or_default(),
                channels: channels(&s.parameters()),
                main: i == main,
                readable: decodes(&s),
            })
        })
        .collect()
}

impl Sounds {
    /// What the file says of its tracks and the main one, ready to read. `None` when the file has
    /// no sound. `origin` is the video's first frame in seconds.
    pub fn open(
        source: &Source,
        origin: Option<f64>,
    ) -> Result<Option<(Sounds, Vec<SoundTrack>)>, Fail> {
        let input = source.input()?;
        let Some((streams, main)) = find(&input) else {
            return Ok(None);
        };
        let told = describe(&input, &streams, main);
        let track = Track::open(input, streams[main], origin)?;
        let mut slots: Vec<Slot> = streams.iter().map(|_| Slot::Closed).collect();
        let (origin, info) = (track.origin(), track.info.clone());
        slots[main] = Slot::Open(Box::new(track));
        let sounds = Sounds {
            source: source.clone(),
            streams,
            slots,
            main,
            origin,
            info,
        };
        Ok(Some((sounds, told)))
    }

    fn track(&mut self, n: usize) -> Result<&mut Track, Fail> {
        let (Some(slot), Some(stream)) = (self.slots.get_mut(n), self.streams.get(n)) else {
            return Err(Fail::new("the file has no such sound track"));
        };
        if let Slot::Closed = slot {
            let input = self.source.input();
            let opened = input.and_then(|i| Track::open(i, *stream, Some(self.origin)));
            *slot = match opened {
                Ok(t) => Slot::Open(Box::new(t)),
                Err(e) => Slot::Broken(e.message),
            };
        }
        match slot {
            Slot::Open(t) => Ok(t),
            Slot::Broken(why) => Err(Fail::new(why.clone())),
            Slot::Closed => Err(Fail::new("the sound track is not open")),
        }
    }

    /// Stereo samples at `rate` Hz from output sample `start` into `out`: of the main track, or of
    /// the named ones together. One of several that cannot be read is left out.
    pub fn read(
        &mut self,
        tracks: Option<&[u32]>,
        start: i64,
        rate: u32,
        out: &mut [f32],
    ) -> Result<(), Fail> {
        let main = [self.main as u32];
        let tracks = tracks.unwrap_or(&main);
        if let [one] = tracks {
            return self.track(*one as usize)?.read(start, rate, out);
        }
        out.fill(0.0);
        let mut own = vec![0.0f32; out.len()];
        let mut failed = None;
        let mut read = false;
        for n in tracks {
            let made = self
                .track(*n as usize)
                .and_then(|t| t.read(start, rate, &mut own));
            match made {
                Ok(()) => {
                    read = true;
                    for (o, v) in out.iter_mut().zip(&own) {
                        *o += v;
                    }
                }
                Err(e) => failed = Some(e),
            }
        }
        match failed {
            Some(e) if !read => Err(e),
            _ => Ok(()),
        }
    }
}
