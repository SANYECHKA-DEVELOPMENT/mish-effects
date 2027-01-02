// SPDX-License-Identifier: GPL-3.0-only
//! Film in interlaced video: 24 pictures a second were spread over 60 fields.
//!
//! Four pictures of film A, B, C, D fill five frames of video: A A, B B, B C, C D, D D, each
//! written as its first and its second field (3:2 pulldown). The cameras that record 24 frames on
//! tape write A A, B B, B C, C C, D D. Taken apart by the same rule both give the film back: A, B
//! and D are whole frames, and C is the first field of the fourth frame with the second field of
//! the third.

use crate::time::FrameRate;

/// Frames of video after which it begins again.
pub const CYCLE: u8 = 5;

/// For each place in the cycle where a file may begin, the first picture of film that is there.
const FIRST: [u64; 5] = [0, 1, 2, 3, 3];

/// Where a file begins in the cycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Film {
    /// Which frame of the file, of the first five, holds picture A.
    pub start: u8,
}

/// The frames of video that a picture of film is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Made {
    pub frame: u64,
    /// The second field comes from this frame.
    pub second: Option<u64>,
}

impl Film {
    /// The place in the cycle of the first frame.
    fn place(self) -> u64 {
        u64::from((CYCLE - self.start % CYCLE) % CYCLE)
    }

    /// How many pictures of film there are in so many frames of video.
    pub fn count(self, frames: u64) -> u64 {
        let end = frames.saturating_add(self.place());
        let of_rest = [0, 1, 2, 2, 3][(end % 5) as usize];
        let all = (end / 5).saturating_mul(4).saturating_add(of_rest);
        all.saturating_sub(FIRST[self.place() as usize]).max(1)
    }

    /// What picture `n` of the film is made of.
    pub fn picture(self, n: u64) -> Made {
        let n = n.saturating_add(FIRST[self.place() as usize]);
        let cycle = (n / 4).saturating_mul(5);
        let at = |k: u64| cycle.saturating_add(k).saturating_sub(self.place());
        match n % 4 {
            2 => Made {
                frame: at(3),
                second: Some(at(2)),
            },
            k => Made {
                frame: at([0, 1, 3, 4][k as usize]),
                second: None,
            },
        }
    }

    /// Whether video of this rate can carry film like that: 29.97 or 30 frames a second.
    pub fn fits(rate: f64) -> bool {
        (rate / 30.0 - 1.0).abs() < 0.002
    }

    /// How fast the film plays that is in video of this rate.
    pub fn rate(video: FrameRate) -> FrameRate {
        let (n, d) = (u64::from(video.num()) * 4, u64::from(video.den()) * 5);
        let (mut a, mut b) = (n, d);
        while b > 0 {
            (a, b) = (b, a % b);
        }
        let of = |v: u64| u32::try_from(v / a.max(1)).unwrap_or(0);
        FrameRate::new(of(n), of(d)).unwrap_or(FrameRate::FPS_24)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The fields of a video with film in it that begins at `place` of the cycle, as numbers of
    /// pictures of film.
    fn video(place: usize, frames: usize, advanced: bool) -> Vec<[u64; 2]> {
        let of = |n: usize| {
            let q = (n / 5) as u64 * 4;
            let c = if advanced { [2, 2] } else { [2, 3] };
            [[0, 0], [1, 1], [1, 2], c, [3, 3]][n % 5].map(|k| q + k)
        };
        (place..place + frames).map(of).collect()
    }

    #[test]
    fn every_picture_comes_back_whole_wherever_a_file_begins() {
        for advanced in [false, true] {
            for start in 0..CYCLE {
                let film = Film { start };
                for frames in 2..40 {
                    let v = video((5 - start as usize) % 5, frames, advanced);
                    let count = film.count(frames as u64);
                    let mut before = None;
                    for n in 0..count {
                        let m = film.picture(n);
                        let first = v[m.frame as usize][0];
                        let second = v[m.second.unwrap_or(m.frame) as usize][1];
                        assert_eq!(first, second, "{start}: {n} of {frames}");
                        assert!(before.is_none_or(|b| b + 1 == first), "one is left out");
                        before = Some(first);
                    }
                    let last = film.picture(count);
                    let there = last.frame < frames as u64;
                    assert!(!there, "{start}: more than {count} in {frames}");
                }
            }
        }
    }

    #[test]
    fn rates_are_exact() {
        assert_eq!(Film::rate(FrameRate::FPS_29_97), FrameRate::FPS_23_976);
        assert_eq!(Film::rate(FrameRate::FPS_30), FrameRate::FPS_24);
        assert!(Film::fits(30.0) && Film::fits(30000.0 / 1001.0));
        assert!(!Film::fits(25.0) && !Film::fits(59.94));
        // Damaged numbers are no reason to stop.
        let film = Film { start: 200 };
        assert!(film.count(u64::MAX) > 0 && film.picture(u64::MAX).frame > 0);
    }
}
