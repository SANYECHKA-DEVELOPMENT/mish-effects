// SPDX-License-Identifier: GPL-3.0-only
//! Numbers and timecodes that an effect writes on the layer.

use crate::draw::{AMOUNT, BLEND, all_of_it, color, length, point};
use crate::{
    Category, Description, Input, Inside, Param, ParamKind, Pass, Picture, Values, Written, same,
};
use mish_core::time::FLICKS_PER_SECOND;

/// The fonts that come with the program, in the order of the menu.
const FONTS: [&str; 4] = [
    "IBM Plex Sans",
    "IBM Plex Sans Medium",
    "IBM Plex Sans SemiBold",
    MONO,
];
const MONO: &str = "IBM Plex Mono";
/// Half the height of its digits, and how wide each letter of [`MONO`] is, in parts of the size.
const MIDDLE: f64 = 0.349;
const ADVANCE: f64 = 0.6;

const JUSTIFY: Param = Param::new(
    "justify",
    ParamKind::Menu {
        default: 1,
        items: &["left", "center", "right"],
    },
);
const POSITION: Param = point("position", [0.5; 2]);

/// How many frames of a random number there are to a frame: one.
fn frame(v: &Values) -> i64 {
    let clock = v.clock();
    clock.now.0.div_euclid(clock.frame.0.max(1))
}

/// From -1 to 1, another in every frame and the same whenever that is drawn.
fn random(seed: u64, frame: i64) -> f64 {
    let mut h = (frame as u64).wrapping_add(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15));
    h = (h ^ (h >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    h ^= h >> 31;
    (h >> 11) as f64 / (1u64 << 52) as f64 - 1.0
}

/// `digits` with a space after every third from the right.
fn grouped(digits: &str) -> String {
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(' ');
        }
        out.push(c);
    }
    out
}

/// How a number is written.
struct Format {
    kind: u32,
    decimals: usize,
    /// As many digits before the point at least.
    digits: usize,
    grouped: bool,
    plus: bool,
}

fn number(value: f64, f: &Format) -> String {
    let size = value.abs();
    let (whole, rest) = match f.kind {
        1 => (format!("{:X}", size.round() as u64), String::new()),
        2 => {
            // Rounded first, or 59.96 seconds would be sixty.
            let unit = 10u64.pow(f.decimals as u32);
            let all = (size * unit as f64).round() as u64;
            let (s, part) = (all / unit, all % unit);
            let clock = format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60);
            let rest = match f.decimals {
                0 => String::new(),
                n => format!(".{part:0n$}"),
            };
            (clock, rest)
        }
        _ => {
            let all = format!("{size:.*}", f.decimals);
            match all.split_once('.') {
                Some((a, b)) => (a.to_owned(), format!(".{b}")),
                None => (all, String::new()),
            }
        }
    };
    let mut whole = format!("{whole:0>0$}", f.digits);
    if f.grouped && f.kind == 0 {
        whole = grouped(&whole);
    }
    let text = whole + &rest;
    // Nothing is neither more nor less.
    let is_some = text.chars().any(|c| c.is_ascii_hexdigit() && c != '0');
    let sign = match (is_some, value < 0.0, f.plus) {
        (true, true, _) => "\u{2212}",
        (true, false, true) => "+",
        _ => "",
    };
    format!("{sign}{text}")
}

/// A number that is given keyframes, or another in every frame.
pub static NUMBERS: Description = Description {
    id: "numbers",
    category: Category::Generate,
    params: &[
        Param::new(
            "format",
            ParamKind::Menu {
                default: 0,
                items: &["number", "hexadecimal", "time"],
            },
        ),
        Param::number("value", 0.0, [-1e12, 1e12], [-1000.0, 1000.0]),
        Param::number("decimals", 0.0, [0.0, 9.0], [0.0, 9.0]),
        Param::number("digits", 1.0, [1.0, 20.0], [1.0, 12.0]),
        Param::new("grouped", ParamKind::Switch { default: false }),
        Param::new("plus", ParamKind::Switch { default: false }),
        // So much is added to it at most, or taken away.
        Param::number("random", 0.0, [0.0, 1e12], [0.0, 1000.0]),
        Param::number("seed", 0.0, [0.0, 100_000.0], [0.0, 1000.0]),
        Param::new(
            "font",
            ParamKind::Menu {
                default: 1,
                items: &["regular", "medium", "semibold", "even"],
            },
        ),
        length("size", 120.0, 1.0, [1.0, 500.0]),
        Param::number("tracking", 0.0, [-1000.0, 10_000.0], [-100.0, 500.0]),
        POSITION,
        JUSTIFY,
        color("color", [1.0; 3]),
        BLEND,
        AMOUNT,
    ],
    shader: concat!(
        include_str!("shaders/draw.wgsl"),
        include_str!("shaders/drawn.wgsl"),
        include_str!("shaders/numbers.wgsl")
    ),
    covers: all_of_it,
    reads: same,
    passes: |v, _: &Picture| {
        let other = random(v.number("seed") as u64, frame(v)) * v.number("random");
        let f = Format {
            kind: v.choice("format"),
            decimals: v.number("decimals") as usize,
            digits: v.number("digits") as usize,
            grouped: v.is_on("grouped"),
            plus: v.is_on("plus"),
        };
        let written = Written {
            text: number(v.number("value") + other, &f),
            font: FONTS[v.choice("font") as usize % FONTS.len()],
            size: v.number("size"),
            tracking: v.number("tracking"),
            justify: v.choice("justify"),
            at: v.pair("position"),
            down: MIDDLE * v.number("size"),
        };
        write(v, written, [0.0; 4])
    },
};

/// The numbers of a second are those that a composition counts with, in whole frames: 30 for
/// 29.97.
fn timecode(frames: i64, rate: f64, drop: bool) -> String {
    let base = (rate.round() as i64).max(1);
    let mut f = frames.saturating_abs();
    // Those two that a minute leaves out, except every tenth, for the clock on the wall.
    let left_out = base / 15;
    let drops = drop && base % 30 == 0 && (rate - rate.round()).abs() > 1e-3;
    if drops {
        let minute = base * 60 - left_out;
        let ten = minute * 10 + left_out;
        let (tens, rest) = (f / ten, f % ten);
        f += left_out * 9 * tens;
        if rest >= base * 60 {
            f += left_out * (1 + (rest - base * 60) / minute);
        }
    }
    let (s, ff) = (f / base, f % base);
    let (sign, colon) = (
        if frames < 0 { "\u{2212}" } else { "" },
        if drops { ';' } else { ':' },
    );
    let n = if base > 100 { 3 } else { 2 };
    format!(
        "{sign}{:02}:{:02}:{:02}{colon}{ff:0n$}",
        s / 3600,
        s / 60 % 60,
        s % 60
    )
}

/// The time of the composition or of the layer.
pub static TIMECODE: Description = Description {
    id: "timecode",
    category: Category::Generate,
    params: &[
        Param::new(
            "format",
            ParamKind::Menu {
                default: 0,
                items: &["timecode", "frames", "seconds"],
            },
        ),
        Param::new(
            "clock",
            ParamKind::Menu {
                default: 0,
                items: &["composition", "layer"],
            },
        ),
        // Frames in a second. As many as the composition has if it is 0.
        Param::number("rate", 0.0, [0.0, 1000.0], [0.0, 120.0]),
        Param::new("drop", ParamKind::Switch { default: false }),
        // The number of the first frame.
        Param::number("start", 0.0, [-1e9, 1e9], [0.0, 1000.0]),
        length("size", 48.0, 1.0, [1.0, 200.0]),
        point("position", [0.5, 0.92]),
        JUSTIFY,
        color("color", [1.0; 3]),
        color("box_color", [0.0; 3]),
        Param::percent("box", 60.0),
        BLEND,
        AMOUNT,
    ],
    shader: concat!(
        include_str!("shaders/draw.wgsl"),
        include_str!("shaders/drawn.wgsl"),
        include_str!("shaders/timecode.wgsl")
    ),
    covers: all_of_it,
    reads: same,
    passes: |v, _: &Picture| {
        let clock = v.clock();
        let from = match (v.choice("clock"), clock.span[0].0) {
            (1, t) if t != i64::MIN => t,
            _ => 0,
        };
        let now = clock.now.0.saturating_sub(from);
        let own = FLICKS_PER_SECOND as f64 / clock.frame.0.max(1) as f64;
        let rate = match v.number("rate") {
            r if r <= 0.0 => own,
            r => r.max(0.01),
        };
        // A little more, for a frame that begins just then.
        let gone = (now as f64 / FLICKS_PER_SECOND as f64 * rate + 1e-6).floor() as i64;
        let frames = gone.saturating_add(v.number("start").round() as i64);
        let text = match v.choice("format") {
            0 => timecode(frames, rate, v.is_on("drop")),
            1 => frames.to_string().replace('-', "\u{2212}"),
            _ => number(
                frames as f64 / rate,
                &Format {
                    kind: 0,
                    decimals: 3,
                    digits: 1,
                    grouped: false,
                    plus: false,
                },
            ),
        };
        let size = v.number("size");
        let wide = text.chars().count() as f64 * ADVANCE * size;
        let left = -wide * 0.5 * f64::from(v.choice("justify"));
        let around = 0.3 * size;
        let high = MIDDLE * size + around;
        let written = Written {
            text,
            font: MONO,
            size,
            tracking: 0.0,
            justify: v.choice("justify"),
            at: v.pair("position"),
            down: MIDDLE * size,
        };
        write(
            v,
            written,
            [left - around, -high, left + wide + around, high],
        )
    },
};

/// `frame` is the box behind the letters, counted from their place.
fn write(v: &Values, written: Written, frame: [f64; 4]) -> Vec<Pass> {
    if v.number("amount") <= 0.0 && v.choice("blend") != 2 {
        return Vec::new();
    }
    vec![
        Pass::filling(Inside::Text(written)),
        Pass {
            inputs: vec![Input::Source, Input::Pass(0)],
            numbers: frame.map(|v| v as f32),
            work: 2.0,
            ..Pass::new(if frame == [0.0; 4] {
                "fs_numbers"
            } else {
                "fs_timecode"
            })
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_written_as_asked() {
        let f = |kind, decimals, digits, grouped, plus| Format {
            kind,
            decimals,
            digits,
            grouped,
            plus,
        };
        for (v, f, want) in [
            (0.0, f(0, 0, 1, false, true), "0"),
            (-0.4, f(0, 0, 1, false, false), "0"),
            (-0.4, f(0, 1, 1, false, false), "\u{2212}0.4"),
            (1_234_567.891, f(0, 2, 1, true, true), "+1 234 567.89"),
            (999.0, f(0, 0, 1, true, false), "999"),
            (7.0, f(0, 0, 5, true, false), "00 007"),
            (255.0, f(1, 3, 4, false, false), "00FF"),
            (59.96, f(2, 1, 1, false, false), "0:01:00.0"),
            (3_725.25, f(2, 2, 1, false, false), "1:02:05.25"),
            (
                1e12,
                f(0, 9, 20, true, true),
                "+00 000 001 000 000 000 000.000000000",
            ),
        ] {
            assert_eq!(number(v, &f), want);
        }
    }

    /// Two numbers of a minute are left out, except every tenth minute.
    #[test]
    fn a_timecode_keeps_up_with_the_clock() {
        let film = 30_000.0 / 1001.0;
        for (frames, want) in [
            (0, "00:00:00;00"),
            (1799, "00:00:59;29"),
            (1800, "00:01:00;02"),
            (3597, "00:01:59;29"),
            (3598, "00:02:00;02"),
            (17_981, "00:09:59;29"),
            (17_982, "00:10:00;00"),
            (107_892, "01:00:00;00"),
        ] {
            assert_eq!(timecode(frames, film, true), want);
        }
        assert_eq!(timecode(3600, 2.0 * film, true), "00:01:00;04");
        assert_eq!(timecode(1800, film, false), "00:01:00:00");
        // Nothing is left out where the clock is right by itself.
        assert_eq!(timecode(1800, 30.0, true), "00:01:00:00");
        assert_eq!(timecode(-25, 24.0, false), "\u{2212}00:00:01:01");
        assert_eq!(timecode(119, 120.0, false), "00:00:00:119");
    }

    #[test]
    fn random_numbers_are_even_and_the_same_again() {
        let all: Vec<f64> = (0..1000).map(|i| random(3, i)).collect();
        assert!(all.iter().all(|v| (-1.0..1.0).contains(v)));
        assert!((all.iter().sum::<f64>() / 1000.0).abs() < 0.05);
        assert_eq!(all[7], random(3, 7));
        assert_ne!(all[7], random(4, 7));
    }
}
