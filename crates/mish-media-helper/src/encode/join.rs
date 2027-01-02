// SPDX-License-Identifier: GPL-3.0-only
//! A movie out of pieces that are encoded already. Each was written by an encoder of its own with
//! the same settings and begins with a whole picture, so its packets can follow those of the
//! piece before it as they are. Sound goes through one encoder from beginning to end: it would
//! have a gap at every seam otherwise.

use super::{Movie, dict, fits_audio, open_audio, placed};
use crate::video::Fail;
use ffmpeg_next as ff;
use mish_media::proto::AudioEncode;
use std::path::Path;

/// The pictures of a movie that is made of pieces.
pub struct Joined {
    stream: usize,
    /// How the file counts time.
    tb: ff::Rational,
    /// How long a picture lasts.
    lasts: ff::Rational,
    /// What the decoder is told first. Of every piece it has to be the same.
    about: Vec<u8>,
    frames: i64,
}

fn open(path: &Path) -> Result<ff::format::context::Input, Fail> {
    ff::format::input(path).map_err(|e| Fail::new(format!("{}: {e}", path.display())))
}

fn pictures(input: &ff::format::context::Input) -> Result<ff::format::stream::Stream<'_>, Fail> {
    let found = input.streams().best(ff::media::Type::Video);
    found.ok_or_else(|| Fail::new("a piece without pictures"))
}

fn about(st: &ff::format::stream::Stream<'_>) -> Vec<u8> {
    let p = st.parameters();
    // SAFETY: the parameters are valid while `p` lives; the bytes are copied before that ends,
    // and there are as many as the size says.
    #[allow(unsafe_code)]
    unsafe {
        let p = p.as_ptr();
        match usize::try_from((*p).extradata_size) {
            Ok(n) if n > 0 && !(*p).extradata.is_null() => {
                std::slice::from_raw_parts((*p).extradata, n).to_vec()
            }
            _ => Vec::new(),
        }
    }
}

impl Movie {
    pub fn join(
        path: &Path,
        first: &Path,
        rate: [u32; 2],
        audio: Option<&AudioEncode>,
    ) -> Result<Movie, Fail> {
        let [num, den] = rate.map(|v| i32::try_from(v).unwrap_or(0));
        if num == 0 || den == 0 {
            return Err(Fail::new("frame rate out of range"));
        }
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        let ext = ext.to_ascii_lowercase();
        if let Some(a) = audio {
            fits_audio(a, &ext)?;
        }
        let input = open(first)?;
        let from = pictures(&input)?;
        let lasts = ff::Rational(den, num);
        let mut out =
            ff::format::output(path).map_err(|e| Fail::new(format!("{}: {e}", path.display())))?;
        let global = out
            .format()
            .flags()
            .contains(ff::format::Flags::GLOBAL_HEADER);
        let mut st = out.add_stream(ff::encoder::find(ff::codec::Id::None))?;
        st.set_parameters(from.parameters());
        st.set_time_base(lasts);
        st.set_avg_frame_rate(ff::Rational(num, den));
        // Of a picture with alpha only this tells, not the picture itself.
        if let Some(v) = from.metadata().get("alpha_mode") {
            st.set_metadata(dict(&[("alpha_mode", v)]));
        }
        // SAFETY: both streams are valid, and the header of the new one is not written yet.
        #[allow(unsafe_code)]
        unsafe {
            let shape = (*from.as_ptr()).sample_aspect_ratio;
            (*st.as_mut_ptr()).sample_aspect_ratio = shape;
            (*(*st.as_mut_ptr()).codecpar).sample_aspect_ratio = shape;
        }
        let stream = st.index();
        let audio = match audio {
            Some(a) => Some(open_audio(&mut out, a, global)?),
            None => None,
        };
        let opts = match ext.as_str() {
            "mp4" | "mov" | "m4v" => dict(&[("movflags", "+faststart")]),
            _ => ff::Dictionary::new(),
        };
        out.write_header_with(opts)?;
        let tb = out.stream(stream).map_or(lasts, |st| st.time_base());
        let (audio, audio_name) = placed(audio, &out);
        Ok(Movie {
            video: None,
            joined: Some(Joined {
                stream,
                tb,
                lasts,
                about: about(&from),
                frames: 0,
            }),
            audio,
            video_name: None,
            audio_name,
            out,
        })
    }

    /// The pictures of one more piece.
    pub fn piece(&mut self, path: &Path) -> Result<(), Fail> {
        let j = self
            .joined
            .as_mut()
            .ok_or_else(|| Fail::new("this movie is not made of pieces"))?;
        let mut input = open(path)?;
        let (from, tb) = {
            let st = pictures(&input)?;
            if about(&st) != j.about {
                return Err(Fail::new("a piece is from another encoder"));
            }
            (st.index(), st.time_base())
        };
        // Which picture a moment belongs to. Some files round it to a millisecond, and the sum of
        // two rounded moments is not the one that a movie in one piece has.
        let each = f64::from(tb) / f64::from(j.lasts);
        let which = |at: i64| (at as f64 * each).round() as i64;
        let mut count = 0;
        let mut pkt = ff::Packet::empty();
        loop {
            match pkt.read(&mut input) {
                Ok(()) => {}
                Err(ff::Error::Eof) => break,
                Err(e) => return Err(e.into()),
            }
            if pkt.stream() != from {
                continue;
            }
            let Some(shown) = pkt.pts().or(pkt.dts()) else {
                return Err(Fail::new("a piece with a picture that has no time"));
            };
            let read = pkt.dts().unwrap_or(shown);
            pkt.set_pts(Some(j.frames + which(shown)));
            pkt.set_dts(Some(j.frames + which(read)));
            pkt.set_duration(1);
            pkt.set_position(-1);
            pkt.set_stream(j.stream);
            pkt.rescale_ts(j.lasts, j.tb);
            pkt.write_interleaved(&mut self.out)?;
            count += 1;
        }
        j.frames += count;
        Ok(())
    }
}
