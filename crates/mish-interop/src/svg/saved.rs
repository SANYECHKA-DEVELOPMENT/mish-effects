// SPDX-License-Identifier: GPL-3.0-only
//! The pictures inside an SVG file as files of their own: footage is always a file.

use super::{Drawing, LeftOut, What};
use std::ffi::OsString;
use std::io::{Error, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};

/// No folder has more pictures than this of files with the same name.
const MOST: usize = 10_000;

impl Drawing {
    /// Writes the pictures into a folder beside `file`, the drawing, that is named after it. One
    /// that is there already, from an import before, is taken as it is; no other file is
    /// touched. Gives the path of each in the order of [`Drawing::pictures`].
    pub fn save_pictures(&self, file: &Path) -> Vec<Result<PathBuf, Error>> {
        let mut name = OsString::from(file.file_stem().unwrap_or_default());
        name.push("-pictures");
        let dir = file.with_file_name(name);
        let mut next = 1;
        let each = self.pictures.iter().map(|p| {
            std::fs::create_dir_all(&dir)?;
            while next <= MOST {
                let to = dir.join(format!("{next}.{}", p.kind));
                next += 1;
                let new = std::fs::File::options()
                    .write(true)
                    .create_new(true)
                    .open(&to);
                match new {
                    Ok(mut f) => {
                        let written = f.write_all(&p.data);
                        if written.is_err() {
                            drop(f);
                            // Half a picture is of no use, and it is ours.
                            let _ = std::fs::remove_file(&to);
                        }
                        return written.map(|()| to);
                    }
                    Err(e) if e.kind() == ErrorKind::AlreadyExists => {
                        if holds(&to, &p.data) {
                            return Ok(to);
                        }
                    }
                    Err(e) => return Err(e),
                }
            }
            Err(ErrorKind::AlreadyExists.into())
        });
        each.collect()
    }

    /// Say that a picture did not become footage.
    pub fn lost_picture(&mut self, name: &str) {
        let known = self.left_out.iter_mut().find(|l| l.what == What::Picture);
        if let Some(l) = known {
            l.times += 1;
            return;
        }
        self.left_out.push(LeftOut {
            what: What::Picture,
            times: 1,
            at: name.to_owned(),
        });
    }
}

/// Whether a file is these bytes and no more.
fn holds(file: &Path, data: &[u8]) -> bool {
    let Ok(f) = std::fs::File::open(file) else {
        return false;
    };
    let as_long = f.metadata().is_ok_and(|m| m.len() == data.len() as u64);
    let mut there = Vec::new();
    as_long
        && f.take(data.len() as u64)
            .read_to_end(&mut there)
            .is_ok_and(|_| there == data)
}
