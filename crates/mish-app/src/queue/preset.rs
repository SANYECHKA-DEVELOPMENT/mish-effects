// SPDX-License-Identifier: GPL-3.0-only
//! The formats of the render queue by their names, and templates: formats that are often wanted
//! together, kept in the settings.

use super::File;
use mish_export::Kind;
use mish_media::proto::VideoCodec;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// What a queue item is written as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Preset(pub Kind);

const fn film(c: VideoCodec) -> Preset {
    Preset(Kind::Movie(c))
}

impl Preset {
    pub const H264: Preset = film(VideoCodec::H264);
    pub const PRORES_422_HQ: Preset = film(VideoCodec::ProRes422Hq);

    /// In groups: films to show, films to work with, pictures that move, a file for every frame,
    /// and sound.
    pub const GROUPS: [&'static [Preset]; 5] = [
        &[
            Preset::H264,
            film(VideoCodec::Hevc),
            film(VideoCodec::HevcTen),
            film(VideoCodec::Av1),
            film(VideoCodec::Vp9),
        ],
        &[
            film(VideoCodec::ProResProxy),
            film(VideoCodec::ProResLt),
            film(VideoCodec::ProRes422),
            film(VideoCodec::ProRes422Hq),
            film(VideoCodec::ProRes4444),
            film(VideoCodec::ProRes4444Xq),
            film(VideoCodec::DnxhrLb),
            film(VideoCodec::DnxhrSq),
            film(VideoCodec::DnxhrHq),
            film(VideoCodec::DnxhrHqx),
            film(VideoCodec::Dnxhr444),
        ],
        &[
            film(VideoCodec::Gif),
            film(VideoCodec::Apng),
            film(VideoCodec::Webp),
        ],
        &[
            Preset(Kind::Png8),
            Preset(Kind::Png16),
            Preset(Kind::Exr),
            Preset(Kind::ExrLayers),
        ],
        &[Preset(Kind::Wav)],
    ];

    pub fn label_key(self) -> &'static str {
        match self.0 {
            Kind::Movie(c) => match c {
                VideoCodec::H264 => "rq-preset-h264",
                VideoCodec::Hevc => "rq-preset-hevc",
                VideoCodec::HevcTen => "rq-preset-hevc10",
                VideoCodec::Av1 => "rq-preset-av1",
                VideoCodec::Vp9 => "rq-preset-vp9",
                VideoCodec::ProResProxy => "rq-preset-prores-proxy",
                VideoCodec::ProResLt => "rq-preset-prores-lt",
                VideoCodec::ProRes422 => "rq-preset-prores",
                VideoCodec::ProRes422Hq => "rq-preset-prores422",
                VideoCodec::ProRes4444 => "rq-preset-prores4444",
                VideoCodec::ProRes4444Xq => "rq-preset-prores4444xq",
                VideoCodec::DnxhrLb => "rq-preset-dnxhr-lb",
                VideoCodec::DnxhrSq => "rq-preset-dnxhr-sq",
                VideoCodec::DnxhrHq => "rq-preset-dnxhr-hq",
                VideoCodec::DnxhrHqx => "rq-preset-dnxhr-hqx",
                VideoCodec::Dnxhr444 => "rq-preset-dnxhr-444",
                VideoCodec::Gif => "rq-preset-gif",
                VideoCodec::Apng => "rq-preset-apng",
                VideoCodec::Webp => "rq-preset-webp",
            },
            Kind::Png8 => "rq-preset-png",
            Kind::Png16 => "rq-preset-png16",
            Kind::Exr => "rq-preset-exr",
            Kind::ExrLayers => "rq-preset-exr-layers",
            Kind::Wav => "rq-preset-wav",
        }
    }

    pub fn extension(self) -> &'static str {
        match self.0 {
            // Those that any file may have.
            Kind::Movie(c) => c.files().first().copied().unwrap_or("mp4"),
            Kind::Png8 | Kind::Png16 => "png",
            Kind::Exr | Kind::ExrLayers => "exr",
            Kind::Wav => "wav",
        }
    }

    /// The preset a file name suggests.
    pub fn for_path(path: &std::path::Path) -> Preset {
        let ext = path.extension().map(|e| e.to_string_lossy());
        match ext.map(|e| e.to_ascii_lowercase()).as_deref() {
            Some("mov") => Preset::PRORES_422_HQ,
            Some("webm") => film(VideoCodec::Vp9),
            Some("gif") => film(VideoCodec::Gif),
            Some("apng") => film(VideoCodec::Apng),
            Some("webp") => film(VideoCodec::Webp),
            Some("png") => Preset(Kind::Png8),
            Some("exr") => Preset(Kind::Exr),
            Some("wav") => Preset(Kind::Wav),
            _ => Preset::H264,
        }
    }
}

impl Preset {
    /// By its name on the command line, which stays the same.
    pub fn named(name: &str) -> Option<Preset> {
        mish_export::kind(name).map(Preset)
    }

    pub fn name(self) -> &'static str {
        let all = mish_export::KINDS.iter();
        all.clone()
            .find(|(_, k)| *k == self.0)
            .map_or("h264", |(n, _)| n)
    }
}

/// What is set for a file, without the file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Set {
    pub format: String,
    #[serde(default)]
    pub transparent: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Template {
    pub name: String,
    pub files: Vec<Set>,
}

/// How many templates are kept, and how many files one may have.
pub const TEMPLATES: usize = 50;
pub const FILES: usize = 12;
/// Letters of a name.
pub const NAME: usize = 60;

impl Template {
    pub fn of(name: &str, files: &[File]) -> Template {
        let set = |f: &File| Set {
            format: f.preset.name().to_owned(),
            transparent: f.transparent,
        };
        Template {
            name: name.trim().chars().take(NAME).collect(),
            files: files.iter().map(set).collect(),
        }
    }

    /// Without what this version does not know; nothing if nothing is left.
    pub fn checked(mut self) -> Option<Template> {
        self.name = self.name.trim().chars().take(NAME).collect();
        self.files.retain(|s| Preset::named(&s.format).is_some());
        self.files.truncate(FILES);
        (!self.name.is_empty() && !self.files.is_empty()).then_some(self)
    }

    /// The files it makes, beside `first` and called like it.
    pub fn files(&self, first: &Path) -> Vec<File> {
        let mut all: Vec<File> = Vec::new();
        for s in &self.files {
            let Some(preset) = Preset::named(&s.format) else {
                continue;
            };
            let out = free(&first.with_extension(preset.extension()), &all);
            all.push(File {
                out,
                preset,
                transparent: s.transparent && preset.0.alpha(),
            });
        }
        all
    }
}

/// The name, or the same with a number if one of `all` has it.
pub fn free(out: &Path, all: &[File]) -> std::path::PathBuf {
    let taken = |p: &Path| all.iter().any(|f| f.out == p);
    let stem = out.file_stem().unwrap_or_default().to_string_lossy();
    let ext = out.extension().unwrap_or_default().to_string_lossy();
    let mut at = out.to_path_buf();
    let mut n = 2;
    while taken(&at) {
        at = out.with_file_name(format!("{stem} {n}.{ext}"));
        n += 1;
    }
    at
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_template_makes_its_files_beside_the_first() {
        let first = File::new("/films/Main.mp4".into());
        let hevc = File {
            out: "/films/other.mp4".into(),
            preset: Preset(Kind::Movie(VideoCodec::Hevc)),
            transparent: false,
        };
        let exr = File {
            out: "/films/x.exr".into(),
            preset: Preset(Kind::Exr),
            transparent: true,
        };
        let t = Template::of("  For the client ", &[first, hevc, exr]);
        assert_eq!(t.name, "For the client");
        let made = t.files(Path::new("/films/Titles v2.mov"));
        let names: Vec<_> = made.iter().map(|f| f.out.to_string_lossy()).collect();
        let want = ["Titles v2.mp4", "Titles v2 2.mp4", "Titles v2.exr"];
        for (n, w) in names.iter().zip(want) {
            assert!(n.ends_with(w), "{n}");
        }
        assert!(made[2].transparent && !made[0].transparent);
    }

    #[test]
    fn a_template_loses_what_is_not_known() {
        let set = |format: &str| Set {
            format: format.into(),
            transparent: false,
        };
        let files = vec![set("h264"), set("hologram")];
        let t = Template {
            name: "a".into(),
            files,
        }
        .checked()
        .expect("one is left");
        assert_eq!(t.files, [set("h264")]);
        let files = vec![set("hologram")];
        assert_eq!(
            Template {
                name: "a".into(),
                files
            }
            .checked(),
            None
        );
        for (name, k) in mish_export::KINDS {
            assert_eq!(Preset(k).name(), name);
        }
    }
}
