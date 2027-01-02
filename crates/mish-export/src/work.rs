// SPDX-License-Identifier: GPL-3.0-only
//! What a render keeps on the disk until it is whole, so that one that was cut off can go on: a
//! folder beside the file, with the finished pieces of a film or the numbers of the pictures that
//! are written, and a note of what they belong to. Only a render of the same thing goes on from
//! them; any other begins anew.

use mish_media::planar::Planar;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs::File;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const NOTE: &str = "render.json";
const LOCK: &str = "lock";
const DONE: &str = "done.txt";
/// A finished file before it gets its name.
const WHOLE: &str = "whole";
/// In the name of a file that is being written.
const HALF: &str = "part";

/// Who encoded the pieces: what another one makes cannot follow them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Encoded {
    pub by: String,
    pub takes: Option<Planar>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct Note {
    /// Of all that decides what the file will be.
    print: String,
    encoded: Option<Encoded>,
}

#[derive(Debug)]
pub struct Work {
    dir: PathBuf,
    /// Held while this process renders here. Closed before the folder is removed.
    lock: Option<File>,
    note: Note,
    done: Mutex<Option<File>>,
}

fn beside(out: &Path, more: &str) -> PathBuf {
    let name = out.file_name().unwrap_or_default().to_string_lossy();
    out.with_file_name(format!("{name}.rendering{more}"))
}

/// Whether a file in such a folder was made here.
fn ours(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or("");
    let number = !stem.is_empty() && stem.bytes().all(|b| b.is_ascii_digit());
    number || stem == WHOLE || [NOTE, LOCK, DONE].contains(&name)
}

fn names(dir: &Path) -> Vec<String> {
    let all = std::fs::read_dir(dir).into_iter().flatten().flatten();
    all.map(|e| e.file_name().to_string_lossy().into_owned())
        .collect()
}

enum Taken {
    Mine(Option<File>),
    /// Another render is at it, or the folder is somebody's own.
    Not,
}

fn take(dir: &Path) -> io::Result<Taken> {
    match std::fs::create_dir(dir) {
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
            if !dir.join(NOTE).is_file() && !names(dir).iter().all(|n| ours(n)) {
                return Ok(Taken::Not);
            }
        }
        r => r?,
    }
    let file = File::create(dir.join(LOCK))?;
    match file.try_lock() {
        Ok(()) => Ok(Taken::Mine(Some(file))),
        Err(std::fs::TryLockError::WouldBlock) => Ok(Taken::Not),
        // Some disks of a network have no locks.
        Err(std::fs::TryLockError::Error(_)) => Ok(Taken::Mine(None)),
    }
}

impl Work {
    /// The folder for `out`, with what an earlier render of the same left in it.
    pub fn open(out: &Path, print: &str) -> io::Result<Work> {
        let mut dir = beside(out, "");
        let lock = match take(&dir)? {
            Taken::Mine(l) => l,
            Taken::Not => {
                dir = beside(out, &format!("-{}", std::process::id()));
                match take(&dir)? {
                    Taken::Mine(l) => l,
                    Taken::Not => return Err(io::ErrorKind::ResourceBusy.into()),
                }
            }
        };
        let read = std::fs::read(dir.join(NOTE)).ok();
        let note: Option<Note> = read.and_then(|b| serde_json::from_slice(&b).ok());
        let same = note.filter(|n| n.print == print);
        let mut w = Work {
            dir,
            lock,
            note: Note {
                print: print.to_owned(),
                encoded: None,
            },
            done: Mutex::new(None),
        };
        match same {
            Some(n) => {
                w.note = n;
                for n in names(&w.dir) {
                    let half = n.split('.').nth(1) == Some(HALF);
                    if half || n.starts_with(WHOLE) {
                        let _ = std::fs::remove_file(w.dir.join(n));
                    }
                }
            }
            None => w.clear()?,
        }
        Ok(w)
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Begin anew.
    pub fn clear(&mut self) -> io::Result<()> {
        *self.done.lock().unwrap_or_else(|e| e.into_inner()) = None;
        for n in names(&self.dir) {
            if ours(&n) && n != LOCK {
                std::fs::remove_file(self.dir.join(n))?;
            }
        }
        self.note.encoded = None;
        self.write_note()
    }

    fn write_note(&self) -> io::Result<()> {
        let half = self.dir.join(format!("0.{HALF}.json"));
        std::fs::write(&half, serde_json::to_vec(&self.note)?)?;
        std::fs::rename(half, self.dir.join(NOTE))
    }

    pub fn encoded(&self) -> Option<&Encoded> {
        self.note.encoded.as_ref()
    }

    pub fn set_encoded(&mut self, e: Encoded) -> io::Result<()> {
        self.note.encoded = Some(e);
        self.write_note()
    }

    /// A finished file by its number.
    pub fn file(&self, n: i64, ext: &str) -> PathBuf {
        self.dir.join(format!("{n:07}.{ext}"))
    }

    /// The same while it is written.
    pub fn half(&self, n: i64, ext: &str) -> PathBuf {
        self.dir.join(format!("{n:07}.{HALF}.{ext}"))
    }

    pub fn whole(&self, ext: &str) -> PathBuf {
        self.dir.join(format!("{WHOLE}.{ext}"))
    }

    /// The pictures that are written.
    pub fn done(&self) -> BTreeSet<i64> {
        let text = std::fs::read_to_string(self.dir.join(DONE)).unwrap_or_default();
        // The last line may have been cut off.
        let whole = text.rfind('\n').map_or("", |end| &text[..end]);
        whole.lines().filter_map(|l| l.parse().ok()).collect()
    }

    /// Say that a picture is written.
    pub fn did(&self, frame: i64) -> io::Result<()> {
        let mut file = self.done.lock().unwrap_or_else(|e| e.into_inner());
        if file.is_none() {
            let path = self.dir.join(DONE);
            let mut open = File::options().create(true).append(true).open(path)?;
            // After a line that was cut off.
            open.write_all(b"\n")?;
            *file = Some(open);
        }
        match file.as_mut() {
            Some(f) => f.write_all(format!("{frame}\n").as_bytes()),
            None => Ok(()),
        }
    }

    /// Whether something would be lost without it.
    fn worth(&self) -> bool {
        let piece = |n: &String| {
            let mut parts = n.split('.');
            let number = parts.next().is_some_and(|s| s.parse::<i64>().is_ok());
            number && parts.next() != Some(HALF)
        };
        names(&self.dir).iter().any(piece) || !self.done().is_empty()
    }

    /// It is not needed any more.
    pub fn remove(mut self) {
        self.empty();
    }

    fn empty(&mut self) {
        *self.done.lock().unwrap_or_else(|e| e.into_inner()) = None;
        self.lock = None;
        for n in names(&self.dir).into_iter().filter(|n| ours(n)) {
            let _ = std::fs::remove_file(self.dir.join(n));
        }
        // It stays if somebody put something there.
        let _ = std::fs::remove_dir(&self.dir);
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        if !self.worth() {
            self.empty();
        }
    }
}

/// Whether a render to `out` that did not end has left something to go on with.
pub fn waits(out: &Path) -> bool {
    let dir = beside(out, "");
    dir.join(NOTE).is_file() && names(&dir).iter().any(|n| ours(n) && !at_hand(n))
}

/// Of every such folder, whatever was done.
fn at_hand(name: &str) -> bool {
    [NOTE, LOCK].contains(&name) || name.split('.').nth(1) == Some(HALF)
}

/// Throw away what a render to `out` that did not end has left, unless one is at it now.
pub fn forget(out: &Path) {
    let dir = beside(out, "");
    if dir.join(NOTE).is_file()
        && let Ok(Taken::Mine(lock)) = take(&dir)
    {
        let note = Note::default();
        let done = Mutex::new(None);
        Work {
            dir,
            lock,
            note,
            done,
        }
        .remove();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mish-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("dir");
        dir
    }

    #[test]
    fn only_a_render_of_the_same_goes_on() {
        let dir = folder("work");
        let out = dir.join("film.mp4");
        let w = Work::open(&out, "one").expect("open");
        std::fs::write(w.file(0, "mp4"), "piece").expect("write");
        std::fs::write(w.half(1, "mp4"), "half").expect("write");
        w.did(3).expect("note");
        drop(w);
        let w = Work::open(&out, "one").expect("open");
        assert!(w.file(0, "mp4").is_file());
        assert!(!w.half(1, "mp4").exists(), "what was not finished is gone");
        w.did(4).expect("note");
        assert_eq!(w.done(), [3, 4].into());
        drop(w);
        let w = Work::open(&out, "two").expect("open");
        assert!(!w.file(0, "mp4").exists());
        assert!(w.done().is_empty());
        drop(w);
        assert_eq!(names(&dir), [""; 0], "nothing was done, nothing is kept");
        std::fs::remove_dir_all(&dir).expect("clean");
    }

    #[test]
    fn a_line_that_was_cut_off_is_no_picture() {
        let dir = folder("work-line");
        let w = Work::open(&dir.join("f.png"), "one").expect("open");
        w.did(12).expect("note");
        let path = w.dir().join(DONE);
        let mut f = File::options().append(true).open(path).expect("open");
        f.write_all(b"13").expect("write");
        assert_eq!(w.done(), [12].into());
        drop(f);
        w.remove();
        std::fs::remove_dir_all(&dir).expect("clean");
    }

    #[test]
    fn two_renders_to_one_name_and_the_files_of_others_are_kept_apart() {
        let dir = folder("work-two");
        let out = dir.join("film.mp4");
        let a = Work::open(&out, "one").expect("open");
        let b = Work::open(&out, "one").expect("open");
        assert_ne!(a.dir(), b.dir());
        std::fs::write(a.file(0, "mp4"), "piece").expect("write");
        assert!(waits(&out));
        forget(&out);
        assert!(a.file(0, "mp4").is_file(), "it is being rendered");
        let own = a.dir().join("letter.txt");
        std::fs::write(&own, "mine").expect("write");
        drop(b);
        drop(a);
        forget(&out);
        assert!(own.is_file() && !waits(&out));
        assert_eq!(names(own.parent().expect("dir")), ["letter.txt"]);
        // It is a folder of somebody now.
        let c = Work::open(&out, "one").expect("open");
        assert_ne!(Some(c.dir()), own.parent());
        drop(c);
        std::fs::remove_dir_all(&dir).expect("clean");
    }
}
