// SPDX-License-Identifier: GPL-3.0-only
//! The log of the renders: what was begun, how it ended and how long it took. It is a text file
//! in the program's data folder, so it is there after a crash as well.

use std::io::Write;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// Lines that are kept of earlier times.
const MOST: usize = 1000;

#[derive(Debug, Default)]
pub struct Log {
    path: Option<PathBuf>,
    lines: Vec<String>,
    /// It is shown in place of the queue.
    pub open: bool,
}

/// A moment in the time of Greenwich, to the second.
fn stamp(t: SystemTime) -> String {
    let s = t.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    let (days, s) = (s / 86_400, s % 86_400);
    // Years begin in March here, so a leap day is the last of one.
    let z = days + 719_468;
    let (era, doe) = (z / 146_097, z % 146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = era * 400 + yoe + u64::from(month <= 2);
    let (h, m, s) = (s / 3600, s / 60 % 60, s % 60);
    format!("{year}-{month:02}-{day:02} {h:02}:{m:02}:{s:02} UTC")
}

impl Log {
    /// With what an earlier window wrote there.
    pub fn at(path: PathBuf) -> Log {
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
        if lines.len() > MOST {
            lines.drain(..lines.len() - MOST);
            let _ = std::fs::write(&path, lines.join("\n") + "\n");
        }
        Log {
            path: Some(path),
            lines,
            open: false,
        }
    }

    pub fn add(&mut self, what: &str) {
        let line = format!("{}  {what}", stamp(SystemTime::now()));
        if let Some(path) = &self.path {
            let file = std::fs::File::options()
                .create(true)
                .append(true)
                .open(path);
            // A disk that is full must not end the render.
            let _ = file.and_then(|mut f| writeln!(f, "{line}"));
        }
        self.lines.push(line);
    }

    /// Oldest first.
    pub fn lines(&self) -> &[String] {
        &self.lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn a_moment_is_written_as_in_a_calendar() {
        for (s, want) in [
            (0, "1970-01-01 00:00:00 UTC"),
            (951_782_400, "2000-02-29 00:00:00 UTC"),
            (1_798_761_599, "2026-12-31 23:59:59 UTC"),
            (1_798_761_600, "2027-01-01 00:00:00 UTC"),
        ] {
            assert_eq!(stamp(UNIX_EPOCH + Duration::from_secs(s)), want);
        }
    }

    #[test]
    fn the_log_outlives_the_window_and_does_not_grow_for_ever() {
        let dir = crate::app::scenario::Folder::new("mish-log");
        let path = dir.join("renders.txt");
        let mut a = Log::at(path.clone());
        a.add("one");
        drop(a);
        let b = Log::at(path.clone());
        assert!(b.lines().len() == 1 && b.lines()[0].ends_with("  one"));
        std::fs::write(&path, "x\n".repeat(MOST + 50)).expect("written");
        assert_eq!(Log::at(path.clone()).lines().len(), MOST);
        let kept = std::fs::read_to_string(&path).expect("read");
        assert_eq!(kept.lines().count(), MOST);
    }
}
