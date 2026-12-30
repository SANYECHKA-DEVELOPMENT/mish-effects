// SPDX-License-Identifier: GPL-3.0-only
//! Sound that is seen: how strong each pitch is at a moment, or the wave itself, along a line or
//! around a circle. The renderer gives the samples around the moment, [`Listen`] makes a row of
//! numbers of them, and the shader draws by those.

use crate::motion::{around, whole};
use crate::{Area, Category, Description, Input, Param, ParamKind, Pass, Picture, Values, same};
use mish_core::Id;

/// Samples a second that the effects get.
pub const RATE: u32 = 48_000;

/// The part of a sound that a pass gets, and what becomes of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Listen {
    /// The layer that sounds. None if it is the one that has the effect.
    pub layer: Option<Id>,
    /// How long the part is, with the moment in its middle.
    pub seconds: f64,
    /// Both sides together, the left or the right one.
    pub side: u32,
    pub what: Shown,
    /// The numbers are drawn along masks, and not given to the shader in a row.
    pub along: Option<Along>,
}

/// How numbers are drawn along the masks of the layer: the picture has in red how much of a pixel is
/// covered, and in green how high above the mask it is, from 0 to 1. Lengths are in pixels of
/// the layer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Along {
    /// All masks, one after the other, if there is none. With one that is gone nothing is drawn.
    pub mask: Option<Id>,
    pub style: Style,
    /// On both sides of the mask, outside of it, inside, or where the number says.
    pub side: u32,
    pub height: f64,
    pub width: f64,
    /// See [`crate::Brush::softness`].
    pub softness: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Bars,
    Line,
    Dots,
}

/// What of a sound is shown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shown {
    /// How strong it is between two pitches in hertz, from 0 to 1.
    Spectrum {
        bars: usize,
        pitches: [f64; 2],
        /// Each octave is as wide, not each hertz.
        by_octaves: bool,
        /// What is weaker than a full tone by so many decibels is nothing.
        range: f64,
    },
    /// The wave, from -1 to 1.
    Wave { points: usize },
}

impl Listen {
    /// How many numbers there are.
    pub fn count(&self) -> usize {
        match self.what {
            Shown::Spectrum { bars: n, .. } | Shown::Wave { points: n } => n,
        }
    }

    /// How many samples it takes, of each side.
    pub fn samples(&self) -> usize {
        ((self.seconds * f64::from(RATE)).round() as usize).clamp(2, RATE as usize)
    }

    /// What is shown of these samples, left and right in turns.
    pub fn numbers(&self, stereo: &[f32]) -> Vec<f32> {
        let one = |c: &[f32]| match self.side {
            1 => c[0],
            2 => c[1],
            _ => 0.5 * (c[0] + c[1]),
        };
        let own: Vec<f64> = stereo
            .chunks_exact(2)
            .map(|c| f64::from(one(c)))
            .map(|v| if v.is_finite() { v } else { 0.0 })
            .collect();
        match self.what {
            Shown::Spectrum {
                bars,
                pitches,
                by_octaves,
                range,
            } => spectrum(&own, bars, pitches, by_octaves, range),
            Shown::Wave { points } => wave(&own, points),
        }
    }
}

/// The loudest place of each piece, so that no beat is lost between two points.
fn wave(own: &[f64], points: usize) -> Vec<f32> {
    let n = own.len() as f64;
    let at = |i: usize| i as f64 / points as f64 * n;
    (0..points)
        .map(|i| {
            let (a, b) = (at(i), at(i + 1));
            if b - a > 1.0 {
                let piece = &own[a as usize..(b as usize).min(own.len())];
                let louder = |m: f64, v: &f64| if v.abs() > m.abs() { *v } else { m };
                return piece.iter().fold(0.0, louder) as f32;
            }
            let p = (0.5 * (a + b) - 0.5).clamp(0.0, n - 1.0);
            let k = p as usize;
            let next = own[(k + 1).min(own.len() - 1)];
            (own[k] + (next - own[k]) * p.fract()) as f32
        })
        .collect()
}

fn spectrum(own: &[f64], bars: usize, pitches: [f64; 2], octaves: bool, range: f64) -> Vec<f32> {
    let n = own.len();
    // Softly in and out, or the ends of the part would sound themselves.
    let window = |i: usize| {
        let turn = std::f64::consts::TAU * (i as f64 + 0.5) / n as f64;
        0.5 - 0.5 * turn.cos()
    };
    // Twice as long as the part: a tone between two places is not weaker then.
    let size = (2 * n).next_power_of_two().max(1024);
    let mut re: Vec<f64> = own.iter().enumerate().map(|(i, v)| v * window(i)).collect();
    re.resize(size, 0.0);
    let mut im = vec![0.0; size];
    transform(&mut re, &mut im);
    let half = size / 2;
    // A full tone is 1.
    let strong = |k: usize| re[k].hypot(im[k]) * 4.0 / n as f64;
    let low = pitches[0].min(pitches[1]).max(1.0);
    let high = pitches[0].max(pitches[1]).max(low * 1.001);
    let edge = |i: usize| {
        let part = i as f64 / bars as f64;
        let hertz = if octaves {
            low * (high / low).powf(part)
        } else {
            low + (high - low) * part
        };
        hertz / f64::from(RATE) * size as f64
    };
    let between = |p: f64| {
        let k = p as usize;
        if k >= half {
            return 0.0;
        }
        strong(k) + (strong(k + 1) - strong(k)) * p.fract()
    };
    (0..bars)
        .map(|i| {
            let (a, b) = (edge(i), edge(i + 1));
            let inner = (a.ceil() as usize)..(b.ceil() as usize).min(half + 1);
            let most = inner.map(strong).fold(between(a).max(between(b)), f64::max);
            (1.0 + 20.0 * most.max(1e-12).log10() / range).clamp(0.0, 1.0) as f32
        })
        .collect()
}

/// Fourier's transform in place. As many numbers as a power of two.
fn transform(re: &mut [f64], im: &mut [f64]) {
    let n = re.len();
    let bits = n.trailing_zeros();
    for i in 0..n {
        let j = i.reverse_bits() >> (usize::BITS - bits);
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let turns: Vec<(f64, f64)> = (0..n / 2)
        .map(|k| (-std::f64::consts::TAU * k as f64 / n as f64).sin_cos())
        .collect();
    let mut half = 1;
    while half < n {
        let step = n / (2 * half);
        for start in (0..n).step_by(2 * half) {
            for k in 0..half {
                let (s, c) = turns[k * step];
                let (a, b) = (start + k, start + k + half);
                let r = re[b] * c - im[b] * s;
                let i = re[b] * s + im[b] * c;
                (re[b], im[b]) = (re[a] - r, im[a] - i);
                (re[a], im[a]) = (re[a] + r, im[a] + i);
            }
        }
        half *= 2;
    }
}

const SOUND: Param = Param::new("sound", ParamKind::Sound);
const CHANNEL: Param = menu("channel", &["both", "left", "right"]);
const START: Param = Param::new(
    "start",
    ParamKind::Point {
        default: [0.1, 0.5],
    },
);
const END: Param = Param::new(
    "end",
    ParamKind::Point {
        default: [0.9, 0.5],
    },
);
/// Along the way from the start to the end, around the start, or along a mask.
const FORM: Param = menu("form", &["line", "circle", "mask"]);
const MASK: Param = Param::new("mask", ParamKind::Mask);
const BLEND: Param = menu("blend", &["over", "inside", "alone"]);

const fn menu(id: &'static str, items: &'static [&'static str]) -> Param {
    Param::new(id, ParamKind::Menu { default: 0, items })
}

const fn number(id: &'static str, default: f64, range: [f64; 2], slider: [f64; 2]) -> Param {
    Param::number(id, default, range, slider)
}

const fn color(id: &'static str, rgb: [f64; 3]) -> Param {
    let [r, g, b] = rgb;
    let default = [r, g, b, 1.0];
    Param::new(id, ParamKind::Color { default })
}

const HEIGHT: [f64; 2] = [0.0, 10_000.0];
const MOST: f64 = 1024.0;

fn all_of_it(v: &Values, area: Area) -> Area {
    around(whole(v, [1.0; 2]), area)
}

fn passes(
    v: &Values,
    what: Shown,
    (styles, side): ([Style; 3], u32),
    entry: &'static str,
) -> Vec<Pass> {
    if v.number("amount") <= 0.0 && v.choice("blend") != 2 {
        return Vec::new();
    }
    let along = Along {
        mask: v.mask(),
        style: styles[(v.choice("style") as usize).min(2)],
        side,
        height: v.number("height"),
        width: v.number("thickness"),
        softness: v.number("softness"),
    };
    vec![
        Pass::hearing(Listen {
            layer: v.other(),
            seconds: v.number("window") / 1000.0,
            side: v.choice("channel"),
            what,
            along: (v.choice("form") == 2).then_some(along),
        }),
        Pass {
            inputs: vec![Input::Source, Input::Pass(0)],
            work: 95.0,
            ..Pass::new(entry)
        },
    ]
}

/// How strong each pitch is.
pub static SPECTRUM: Description = Description {
    id: "sound_spectrum",
    category: Category::Generate,
    params: &[
        SOUND,
        CHANNEL,
        START,
        END,
        FORM,
        MASK,
        menu("style", &["bars", "line", "dots"]),
        menu("side", &["both", "above", "below"]),
        number("bars", 64.0, [1.0, MOST], [1.0, 256.0]),
        number("low", 40.0, [1.0, 24_000.0], [20.0, 2000.0]),
        number("high", 12_000.0, [1.0, 24_000.0], [1000.0, 20_000.0]),
        menu("scale", &["octaves", "hertz"]),
        // In decibels below a full tone.
        number("range", 60.0, [1.0, 120.0], [20.0, 100.0]),
        // In thousandths of a second.
        number("window", 90.0, [1.0, 1000.0], [10.0, 300.0]),
        number("height", 200.0, HEIGHT, [0.0, 1000.0]),
        number("thickness", 8.0, HEIGHT, [0.0, 50.0]),
        Param::percent("softness", 0.0),
        color("color", [1.0; 3]),
        color("color_end", [1.0; 3]),
        BLEND,
        Param::percent("amount", 100.0),
    ],
    shader: concat!(
        include_str!("shaders/turns.wgsl"),
        include_str!("shaders/draw.wgsl"),
        include_str!("shaders/drawn.wgsl"),
        include_str!("shaders/sound.wgsl"),
        include_str!("shaders/sound_spectrum.wgsl")
    ),
    covers: all_of_it,
    reads: same,
    passes: |v, _: &Picture| {
        let what = Shown::Spectrum {
            bars: v.number("bars").round() as usize,
            pitches: [v.number("low"), v.number("high")],
            by_octaves: v.choice("scale") == 0,
            range: v.number("range"),
        };
        let styles = [Style::Bars, Style::Line, Style::Dots];
        passes(v, what, (styles, v.choice("side")), "fs_sound_spectrum")
    },
};

/// The wave of a sound, as an oscilloscope shows it.
pub static WAVE: Description = Description {
    id: "sound_wave",
    category: Category::Generate,
    params: &[
        SOUND,
        CHANNEL,
        START,
        END,
        FORM,
        MASK,
        menu("style", &["line", "bars", "dots"]),
        number("points", 256.0, [1.0, MOST], [1.0, MOST]),
        number("window", 50.0, [1.0, 1000.0], [5.0, 300.0]),
        number("height", 200.0, HEIGHT, [0.0, 1000.0]),
        number("thickness", 3.0, HEIGHT, [0.0, 50.0]),
        Param::percent("softness", 0.0),
        color("color", [1.0; 3]),
        BLEND,
        Param::percent("amount", 100.0),
    ],
    shader: concat!(
        include_str!("shaders/turns.wgsl"),
        include_str!("shaders/draw.wgsl"),
        include_str!("shaders/drawn.wgsl"),
        include_str!("shaders/sound.wgsl"),
        include_str!("shaders/sound_wave.wgsl")
    ),
    covers: all_of_it,
    reads: same,
    passes: |v, _: &Picture| {
        let points = v.number("points").round() as usize;
        let styles = [Style::Line, Style::Bars, Style::Dots];
        passes(v, Shown::Wave { points }, (styles, 3), "fs_sound_wave")
    },
};

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(hertz: f64, strong: f64, n: usize) -> Vec<f32> {
        (0..n)
            .map(|i| i as f64 / f64::from(RATE) * hertz * std::f64::consts::TAU)
            .flat_map(|a| [(strong * a.sin()) as f32; 2])
            .collect()
    }

    fn bars(by_octaves: bool, seconds: f64) -> Listen {
        Listen {
            layer: None,
            seconds,
            along: None,
            side: 0,
            what: Shown::Spectrum {
                bars: 50,
                pitches: [100.0, 10_100.0],
                by_octaves,
                range: 60.0,
            },
        }
    }

    #[test]
    fn a_tone_is_highest_in_its_own_bar() {
        for seconds in [0.03, 0.09, 1.0] {
            for by_octaves in [false, true] {
                for hertz in [450.0, 1000.0, 5400.0, 9999.0] {
                    let l = bars(by_octaves, seconds);
                    let all = l.numbers(&tone(hertz, 1.0, l.samples()));
                    let part = if by_octaves {
                        (hertz / 100.0f64).ln() / 101.0f64.ln()
                    } else {
                        (hertz - 100.0) / 10_000.0
                    };
                    let own = (part * 50.0) as usize;
                    let what = format!("{hertz} Hz in {seconds} s, {by_octaves}: {all:?}");
                    assert!(all.iter().all(|v| *v <= all[own]), "{what}");
                    assert!(all[own] > 0.99, "{what}");
                }
            }
        }
    }

    /// Ten times weaker is 20 dB, a third of the 60 that are shown.
    #[test]
    fn heights_are_decibels() {
        let l = bars(false, 0.1);
        for (strong, high) in [(1.0, 1.0), (0.1, 2.0 / 3.0), (0.01, 1.0 / 3.0), (0.0, 0.0)] {
            let all = l.numbers(&tone(2200.0, strong, l.samples()));
            assert!((all[10] - high).abs() < 0.01, "{strong}: {}", all[10]);
        }
    }

    /// Run in release, see docs/BENCH.md.
    #[test]
    #[ignore = "a measurement"]
    fn time_of_the_numbers() {
        for seconds in [0.09, 1.0] {
            let l = bars(true, seconds);
            let own = tone(440.0, 1.0, l.samples());
            let start = std::time::Instant::now();
            for _ in 0..100 {
                std::hint::black_box(l.numbers(&own));
            }
            println!("{seconds} s: {:?}", start.elapsed() / 100);
        }
    }

    #[test]
    fn a_side_is_heard_alone() {
        let l = bars(false, 0.1);
        let mut own = tone(2200.0, 1.0, l.samples());
        own.chunks_exact_mut(2).for_each(|c| c[1] = 0.0);
        let high = [0, 1, 2].map(|side| Listen { side, ..l }.numbers(&own)[10]);
        assert!(high[1] > 0.99 && high[2] == 0.0, "{high:?}");
        assert!(high[0] > 0.85 && high[0] < 0.95, "{high:?}");
    }

    #[test]
    fn no_beat_of_a_wave_is_lost() {
        let what = Shown::Wave { points: 100 };
        let l = Listen {
            what,
            ..bars(false, 0.5)
        };
        let mut own = vec![0.0; 2 * l.samples()];
        own[2 * 12_100..2 * 12_101].fill(-0.8);
        let all = l.numbers(&own);
        assert_eq!(all.len(), 100);
        assert_eq!(all.iter().position(|v| *v != 0.0), Some(50));
        assert!((all[50] + 0.8).abs() < 1e-6);
    }

    #[test]
    fn nothing_makes_a_number_that_is_none() {
        for seconds in [0.0, 1e-9, 0.001, 1.0, 1e9] {
            for n in [1, 3, 1024] {
                for what in [
                    Shown::Wave { points: n },
                    Shown::Spectrum {
                        bars: n,
                        pitches: [24_000.0, 1.0],
                        by_octaves: true,
                        range: 1.0,
                    },
                    Shown::Spectrum {
                        bars: n,
                        pitches: [24_000.0; 2],
                        by_octaves: false,
                        range: 120.0,
                    },
                ] {
                    let l = Listen {
                        what,
                        ..bars(false, seconds)
                    };
                    let mut own = tone(300.0, 1e30, l.samples());
                    own[0] = f32::NAN;
                    own[3] = f32::INFINITY;
                    let all = l.numbers(&own);
                    assert_eq!(all.len(), n);
                    assert!(all.iter().all(|v| v.is_finite()), "{l:?}");
                }
            }
        }
    }
}
