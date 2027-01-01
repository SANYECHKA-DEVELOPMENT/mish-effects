// SPDX-License-Identifier: GPL-3.0-only
//! Getting the package of a newer version. The signed list of checksums comes first; the package
//! is asked for only if it is in that list, and it is kept only if it is the file the list
//! speaks of. What comes of it is a file on the disk that may be installed.
//!
//! It runs beside the window, tells how far it is, and can be stopped.

use super::trust::{self, Package, Refused, Sum};
use super::{File, Patience, Problem, Release, problem, request};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

/// Until an answer begins; a large file may then take as long as the line needs.
const ANSWER: Duration = Duration::from_secs(20);
const LONGEST: Duration = Duration::from_secs(4 * 3600);
/// The list and its signature are a few lines.
const MAX_LIST: u64 = 256 * 1024;
/// No package is larger than this: one that says so is not ours.
const MAX_PACKAGE: u64 = 2 * 1024 * 1024 * 1024;
const PIECE: usize = 256 * 1024;

/// Why there is no package to install.
#[derive(Clone, Debug, PartialEq)]
pub enum Why {
    /// The release has no file for this copy of the program, or no signed list.
    NoFile,
    Network(Problem),
    Refused(Refused),
    /// It says it is larger than a package can be.
    TooLarge,
    /// It could not be written, with what the system says.
    Disk(String),
    Stopped,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    /// The list of checksums is asked for.
    Asking,
    /// So many bytes of the package are there, of so many.
    Getting {
        done: u64,
        of: u64,
    },
    /// The file, checked: it is the one that was released.
    Ready(PathBuf),
    Failed(Why),
}

/// A download under way, or over.
#[derive(Debug)]
pub struct Fetch {
    rx: Receiver<Step>,
    stop: Arc<AtomicBool>,
    now: Step,
}

impl Fetch {
    /// Begin to get the package of a release into `folder`. `keys` are those that may have signed
    /// its list.
    pub fn start(
        ctx: egui::Context,
        release: &Release,
        package: Package,
        folder: PathBuf,
        keys: Vec<[u8; 32]>,
    ) -> Fetch {
        let (tx, rx) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let (release, stopped) = (release.clone(), stop.clone());
        let work = move || {
            let tell = |step: Step| {
                let _ = tx.send(step);
                ctx.request_repaint();
            };
            let end = match get(&release, package, &folder, &keys, &stopped, &tell) {
                Ok(file) => Step::Ready(file),
                Err(why) => Step::Failed(why),
            };
            tell(end);
        };
        // Not waited for when the window closes: what it leaves half written has another name
        // than a package that is ready.
        let started = std::thread::Builder::new()
            .name("update".into())
            .spawn(work);
        let now = match started {
            Ok(_) => Step::Asking,
            Err(e) => Step::Failed(Why::Disk(e.to_string())),
        };
        Fetch { rx, stop, now }
    }

    pub fn step(&self) -> &Step {
        &self.now
    }

    /// Take what was told since the last look.
    pub fn poll(&mut self) {
        while let Ok(step) = self.rx.try_recv() {
            self.now = step;
        }
    }

    /// What is there of the package is thrown away.
    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

fn small(file: &File) -> Result<Vec<u8>, Why> {
    let wait = Patience {
        whole: Some(ANSWER),
        answer: None,
    };
    request(&file.url, "application/octet-stream", wait)
        .and_then(|mut r| {
            let body = r.body_mut().with_config().limit(MAX_LIST);
            body.read_to_vec().map_err(problem)
        })
        .map_err(Why::Network)
}

/// The name a package has while it is not whole and not checked.
fn part(folder: &Path, name: &str) -> PathBuf {
    folder.join(format!("{name}.part"))
}

pub(super) fn get(
    release: &Release,
    package: Package,
    folder: &Path,
    keys: &[[u8; 32]],
    stop: &AtomicBool,
    tell: &dyn Fn(Step),
) -> Result<PathBuf, Why> {
    let name = package.file(&release.version);
    let of = |name: &str| release.files.iter().find(|f| f.name == name);
    let (Some(file), Some(sums), Some(signature)) =
        (of(&name), of(trust::SUMS), of(trust::SIGNATURE))
    else {
        return Err(Why::NoFile);
    };
    let (sums, signature) = (small(sums)?, small(signature)?);
    let signature = String::from_utf8_lossy(&signature);
    let listed = trust::listed(keys, &sums, &signature, &name).map_err(Why::Refused)?;
    if file.size > MAX_PACKAGE {
        return Err(Why::TooLarge);
    }

    let disk = |e: std::io::Error| Why::Disk(e.to_string());
    std::fs::create_dir_all(folder).map_err(disk)?;
    let (half, whole) = (part(folder, &name), folder.join(&name));
    let wait = Patience {
        whole: Some(LONGEST),
        answer: Some(ANSWER),
    };
    let mut answer = request(&file.url, "application/octet-stream", wait).map_err(Why::Network)?;
    // One byte more than it may have is an error, and not a longer file.
    let mut from = answer.body_mut().with_config().limit(MAX_PACKAGE).reader();
    let written = (|| {
        let mut to = std::fs::File::create(&half).map_err(disk)?;
        let (mut sum, mut done) = (Sum::default(), 0u64);
        let mut piece = vec![0u8; PIECE];
        loop {
            if stop.load(Ordering::Relaxed) {
                return Err(Why::Stopped);
            }
            let n = match from.read(&mut piece) {
                Ok(0) => break,
                Ok(n) => n,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(Why::Network(Problem::NoConnection(e.to_string()))),
            };
            to.write_all(&piece[..n]).map_err(disk)?;
            sum.add(&piece[..n]);
            done += n as u64;
            tell(Step::Getting {
                done,
                of: file.size.max(done),
            });
        }
        to.sync_all().map_err(disk)?;
        sum.is(&listed).map_err(Why::Refused)
    })();
    match written {
        Ok(()) => {
            std::fs::rename(&half, &whole).map_err(disk)?;
            Ok(whole)
        }
        Err(why) => {
            // Nothing that was not checked is left where a package could be taken from.
            let _ = std::fs::remove_file(&half);
            Err(why)
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::updates::trust::tests::{key, list};
    use semver::Version;
    use std::collections::HashMap;
    use std::io::{BufRead, BufReader};

    /// A server on this computer with these files, each under its name; anything else is not there.
    pub(crate) fn site(files: Vec<(&str, Vec<u8>)>) -> String {
        let l = std::net::TcpListener::bind("127.0.0.1:0").expect("port");
        let at = l.local_addr().expect("address");
        let files: HashMap<String, Vec<u8>> = files
            .into_iter()
            .map(|(n, b)| (format!("/{n}"), b))
            .collect();
        std::thread::spawn(move || {
            for s in l.incoming() {
                let Ok(mut s) = s else { return };
                let mut first = String::new();
                let mut lines = BufReader::new(s.try_clone().expect("the same connection"));
                if lines.read_line(&mut first).is_err() {
                    continue;
                }
                // The request ends with an empty line.
                let mut line = String::new();
                while lines.read_line(&mut line).is_ok_and(|n| n > 2) {
                    line.clear();
                }
                let path = first.split(' ').nth(1).unwrap_or_default();
                let (status, body) = match files.get(path) {
                    Some(b) => ("200 OK", b.as_slice()),
                    None => ("404 Not Found", &b""[..]),
                };
                let head = format!(
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = s
                    .write_all(head.as_bytes())
                    .and_then(|()| s.write_all(body));
            }
        });
        format!("http://{at}")
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mish-update-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    /// A release of 9.9.9 whose files are on a site, with the sizes they have.
    fn release(base: &str, files: &[(&str, &[u8])]) -> Release {
        Release {
            version: Version::new(9, 9, 9),
            notes: String::new(),
            page: String::new(),
            files: files
                .iter()
                .map(|(name, bytes)| File {
                    name: (*name).to_owned(),
                    url: format!("{base}/{name}"),
                    size: bytes.len() as u64,
                })
                .collect(),
        }
    }

    const NAME: &str = "MISH-Effects-9.9.9-macos-arm64.dmg";
    const MAC: Package = Package::Mac { intel: false };

    fn got(release: &Release, folder: &Path, keys: &[[u8; 32]]) -> (Result<PathBuf, Why>, u64) {
        let seen = std::sync::Mutex::new(0u64);
        let tell = |step: Step| {
            if let Step::Getting { done, of } = step {
                let mut last = seen.lock().expect("no panic");
                assert!(done > *last && done <= of, "{done} after {last} of {of}");
                *last = done;
            }
        };
        let out = get(release, MAC, folder, keys, &AtomicBool::new(false), &tell);
        (out, seen.into_inner().expect("no panic"))
    }

    #[test]
    fn a_package_that_is_listed_and_whole_is_kept() {
        let (pair, ours) = key(11);
        let package: Vec<u8> = (0..700_000u32).map(|i| (i % 253) as u8).collect();
        let (sums, signature) = list(&[(NAME, &package), ("other", b"x")], &pair);
        let all: [(&str, &[u8]); 3] = [
            (NAME, &package),
            (trust::SUMS, &sums),
            (trust::SIGNATURE, signature.as_bytes()),
        ];
        let base = site(all.iter().map(|(n, b)| (*n, b.to_vec())).collect());
        let folder = scratch("kept");
        let (file, told) = got(&release(&base, &all), &folder, &[ours]);
        let file = file.expect("a package");
        assert_eq!(file, folder.join(NAME));
        assert_eq!(std::fs::read(&file).expect("there"), package);
        assert_eq!(told, package.len() as u64, "the last word is all of it");
        assert!(!part(&folder, NAME).exists());
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn what_is_not_the_listed_file_is_not_kept() {
        let ((pair, ours), (_, theirs)) = (key(12), key(13));
        let package = vec![5u8; 90_000];
        let (sums, signature) = list(&[(NAME, &package)], &pair);
        let mut changed = package.clone();
        changed[40_000] ^= 1;
        let site_of = |package: &[u8], sums: &[u8], signature: &str| {
            let all: [(&str, &[u8]); 3] = [
                (NAME, package),
                (trust::SUMS, sums),
                (trust::SIGNATURE, signature.as_bytes()),
            ];
            let base = site(all.iter().map(|(n, b)| (*n, b.to_vec())).collect());
            release(&base, &all)
        };
        let folder = scratch("refused");
        let nothing_left = |folder: &Path| {
            let left = std::fs::read_dir(folder).map_or(0, Iterator::count);
            assert_eq!(left, 0, "nothing stays on the disk");
        };

        // One byte of the package is another one.
        let (out, _) = got(&site_of(&changed, &sums, &signature), &folder, &[ours]);
        assert_eq!(out, Err(Why::Refused(Refused::Changed)));
        nothing_left(&folder);
        // The list is signed with a key that is not ours: the package is not even asked for.
        let (out, told) = got(&site_of(&package, &sums, &signature), &folder, &[theirs]);
        assert_eq!((out, told), (Err(Why::Refused(Refused::NotOurs)), 0));
        nothing_left(&folder);
        // A list that was changed to fit the changed package.
        let (forged, _) = list(&[(NAME, &changed)], &pair);
        let (out, told) = got(&site_of(&changed, &forged, &signature), &folder, &[ours]);
        assert_eq!((out, told), (Err(Why::Refused(Refused::NotOurs)), 0));
        nothing_left(&folder);
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn a_release_without_its_files_and_a_site_that_is_gone_are_told_apart() {
        let (pair, ours) = key(14);
        let package = vec![1u8; 1000];
        let (sums, signature) = list(&[(NAME, &package)], &pair);
        let folder = scratch("missing");
        // The release has no list, or no package for this copy.
        let base = site(vec![(NAME, package.clone())]);
        let (out, _) = got(&release(&base, &[(NAME, &package)]), &folder, &[ours]);
        assert_eq!(out, Err(Why::NoFile));
        let lists: [(&str, &[u8]); 2] = [
            (trust::SUMS, &sums),
            (trust::SIGNATURE, signature.as_bytes()),
        ];
        let (out, _) = got(&release(&base, &lists), &folder, &[ours]);
        assert_eq!(out, Err(Why::NoFile));
        // The release names its files, but the site does not have them.
        let all: [(&str, &[u8]); 3] = [lists[0], lists[1], (NAME, &package)];
        let (out, _) = got(&release(&site(Vec::new()), &all), &folder, &[ours]);
        assert!(
            matches!(out, Err(Why::Network(Problem::BadAnswer(_)))),
            "{out:?}"
        );
        // A package that says it is larger than any package.
        let mut huge = release(
            &site(lists.iter().map(|(n, b)| (*n, b.to_vec())).collect()),
            &all,
        );
        huge.files[2].size = MAX_PACKAGE + 1;
        assert_eq!(got(&huge, &folder, &[ours]).0, Err(Why::TooLarge));
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn a_download_that_is_stopped_leaves_nothing() {
        let (pair, ours) = key(15);
        let package = vec![9u8; 3 * PIECE];
        let (sums, signature) = list(&[(NAME, &package)], &pair);
        let all: [(&str, &[u8]); 3] = [
            (NAME, &package),
            (trust::SUMS, &sums),
            (trust::SIGNATURE, signature.as_bytes()),
        ];
        let base = site(all.iter().map(|(n, b)| (*n, b.to_vec())).collect());
        let folder = scratch("stopped");
        let stop = AtomicBool::new(false);
        // Stopped as soon as the first piece is there.
        let tell = |step: Step| {
            if matches!(step, Step::Getting { .. }) {
                stop.store(true, Ordering::Relaxed);
            }
        };
        let out = get(&release(&base, &all), MAC, &folder, &[ours], &stop, &tell);
        assert_eq!(out, Err(Why::Stopped));
        assert_eq!(std::fs::read_dir(&folder).map_or(0, Iterator::count), 0);
        let _ = std::fs::remove_dir_all(folder);
    }
}
