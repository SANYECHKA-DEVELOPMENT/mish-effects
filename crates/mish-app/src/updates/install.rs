// SPDX-License-Identifier: GPL-3.0-only
//! Putting a package that was checked (`fetch`) in the place of this copy of the program.
//!
//! In two parts. While the program runs, the new copy is made ready beside it: whole, known to be
//! this program, and on the same disk. When the program leaves, the copy that ran is moved aside,
//! the new one takes its name, and only then is the old one thrown away: at every moment there is
//! a whole program under that name, or the old one is put back.

use super::trust::Package;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Why the package is not in place.
#[derive(Clone, Debug, PartialEq)]
pub enum Failed {
    /// The folder of the program may not be written to by this user: the package is shown, to be
    /// installed by hand.
    NoRight,
    /// What is in the package is not this program.
    NotOurs,
    /// Something else, with what the system says.
    Other(String),
}

fn other(e: impl std::fmt::Display) -> Failed {
    Failed::Other(e.to_string())
}

fn denied(e: std::io::Error) -> Failed {
    use std::io::ErrorKind::{PermissionDenied, ReadOnlyFilesystem};
    match e.kind() {
        PermissionDenied | ReadOnlyFilesystem => Failed::NoRight,
        _ => other(e),
    }
}

/// How this copy came to the computer, and where it is. `None` for one that was built by hand:
/// nothing of a release can take its place.
pub fn here() -> Option<(Package, PathBuf)> {
    let exe = std::env::current_exe().ok()?;
    let folder = exe.parent()?;
    if cfg!(target_os = "macos") {
        // <name>.app/Contents/MacOS/<the program>
        let app = folder.parent()?.parent()?;
        let bundle = app.extension().is_some_and(|e| e == "app");
        let intel = cfg!(target_arch = "x86_64");
        let inside = folder.ends_with("Contents/MacOS");
        return (inside && bundle).then(|| (Package::Mac { intel }, app.to_path_buf()));
    }
    // The packages of the other systems are made for one kind of processor.
    if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        return linux::here(folder, Path::new("/"));
    }
    if cfg!(all(windows, target_arch = "x86_64")) {
        // The installer leaves beside the program what removes it again.
        let installed = folder.join("unins000.exe").is_file();
        return installed.then(|| (Package::Windows, folder.to_path_buf()));
    }
    None
}

/// A newer version that is whole and checked, and waits until the program leaves.
// NOTE: it does not take the place before that. A program that runs starts its helper from its
// own folder, and a newer helper need not understand an older program.
#[derive(Clone, Debug, PartialEq)]
pub enum Waiting {
    /// A whole copy of the program at `new`, on the same disk as the program at `at`.
    Copy { new: PathBuf, at: PathBuf },
    /// An installer, which puts the program in its place itself.
    Installer(PathBuf),
}

impl Waiting {
    /// Take the place of the program, which is started again if `again`. If a copy cannot take
    /// it, the program is as it was, and the copy is gone.
    pub fn take_place(&self, again: bool) -> Result<(), Failed> {
        match self {
            Waiting::Copy { new, at } => {
                let done = swap(new, at);
                if done.is_err() {
                    let _ = remove(new);
                }
                done
            }
            Waiting::Installer(file) => {
                // TODO(#143): written by the documentation of the installer and not yet seen to
                // work: try it from an installed copy on Windows before 0.2.0 is released.
                // Without its windows; `again` is ours (packaging/windows/mish-effects.iss).
                let mut installer = Command::new(file);
                installer.args(["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"]);
                if again {
                    installer.arg("/again=1");
                }
                // Not waited for: it goes on when this program is gone, which it needs.
                installer.spawn().map(|_| ()).map_err(denied)
            }
        }
    }
}

/// Make a package ready to take the place of the program at `at`. `room` is a folder for what
/// is thrown away afterwards. A package that was copied from is thrown away too.
pub fn prepare(package: Package, file: &Path, at: &Path, room: &Path) -> Result<Waiting, Failed> {
    sweep(at);
    let copy = match package {
        Package::Mac { .. } => mac::prepare(file, at, room)?,
        Package::Tar => linux::prepare(file, at)?,
        Package::Windows => return Ok(Waiting::Installer(file.to_path_buf())),
        // Only the installer of the system may write where these put the program: the package
        // is shown, to be opened with it.
        Package::Deb | Package::Rpm => return Err(Failed::NoRight),
    };
    let _ = std::fs::remove_file(file);
    Ok(copy)
}

/// Start the program at `at` again once this one is gone.
pub fn start_again(package: Package, at: &Path) -> std::io::Result<()> {
    let start = match package {
        Package::Mac { .. } => "open \"$0\"",
        Package::Tar | Package::Deb | Package::Rpm => "exec \"$0/mish\"",
        // Its installer does that, if it was asked to.
        Package::Windows => return Ok(()),
    };
    // Not before this one is gone: until then the system would only bring its window forward.
    let wait = format!(
        "while kill -0 {} 2>/dev/null; do sleep 0.2; done; {start}",
        std::process::id()
    );
    Command::new("/bin/sh")
        .arg("-c")
        .arg(wait)
        .arg(at)
        .spawn()
        .map(|_| ())
}

/// Show a package in the file manager, for its owner to install it.
pub fn show(file: &Path) -> std::io::Result<()> {
    let folder = file.parent().unwrap_or(file);
    let mut manager = if cfg!(target_os = "macos") {
        // With the file itself marked.
        let mut finder = Command::new("/usr/bin/open");
        finder.arg("-R").arg(file);
        finder
    } else if cfg!(windows) {
        let mut explorer = Command::new("explorer");
        explorer.arg(folder);
        explorer
    } else {
        let mut any = Command::new("xdg-open");
        any.arg(folder);
        any
    };
    manager.spawn().map(|_| ())
}

fn run(program: &str, args: &[&std::ffi::OsStr]) -> Result<(), Failed> {
    let out = Command::new(program).args(args).output().map_err(other)?;
    if out.status.success() {
        return Ok(());
    }
    let said = String::from_utf8_lossy(&out.stderr);
    Err(Failed::Other(format!("{program}: {}", said.trim())))
}

/// What a copy is called while it is made ready, and the old one while it is moved aside.
const BESIDE: [&str; 3] = ["new", "old", "unpacked"];

/// A name beside `at`, in the same folder and so on the same disk, that nothing has yet.
fn beside(at: &Path, what: &str) -> Option<PathBuf> {
    let name = at.file_name()?.to_string_lossy();
    Some(at.with_file_name(format!(".{name}.{what}-{}", std::process::id())))
}

/// Throw away what earlier runs left beside the program, if they were ended before they could.
fn sweep(at: &Path) {
    let (Some(folder), Some(name)) = (at.parent(), at.file_name()) else {
        return;
    };
    let ours = format!(".{}.", name.to_string_lossy());
    let Ok(all) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in all.flatten() {
        let name = entry.file_name();
        let Some(rest) = name.to_str().and_then(|n| n.strip_prefix(&ours)) else {
            continue;
        };
        let left = BESIDE.iter().any(|what| {
            let number = rest.strip_prefix(what).and_then(|r| r.strip_prefix('-'));
            number.is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        });
        if left {
            let _ = remove(&entry.path());
        }
    }
}

fn remove(at: &Path) -> std::io::Result<()> {
    if at.is_dir() {
        std::fs::remove_dir_all(at)
    } else {
        std::fs::remove_file(at)
    }
}

/// Put `new` where `at` is. Both are on the same disk, so each step is one renaming. If the
/// second one fails, the first is undone.
fn swap(new: &Path, at: &Path) -> Result<(), Failed> {
    let old = beside(at, "old").ok_or(Failed::Other("the program has no name".into()))?;
    std::fs::rename(at, &old).map_err(denied)?;
    if let Err(e) = std::fs::rename(new, at) {
        // Back to what was there. If even that fails, the old one is still whole under `old`.
        let back = std::fs::rename(&old, at);
        return Err(match back {
            Ok(()) => denied(e),
            Err(b) => Failed::Other(format!(
                "{e}; and the old one stays at {}: {b}",
                old.display()
            )),
        });
    }
    // The new one is in place whatever becomes of the old one.
    let _ = remove(&old);
    Ok(())
}

/// The application in a disk image.
pub mod mac {
    use super::{Failed, Waiting, beside, denied, other, remove, run};
    use std::path::{Path, PathBuf};

    /// What the system calls this program: an application of another name is not put in its place.
    const IDENTIFIER: &str = "io.github.sanyechka-development.mish-effects";

    /// The disk image opened as a folder, and closed again when this is dropped.
    struct Opened(PathBuf);

    impl Opened {
        fn new(image: &Path, at: PathBuf) -> Result<Opened, Failed> {
            std::fs::create_dir_all(&at).map_err(other)?;
            let flags = [
                "attach",
                "-nobrowse",
                "-readonly",
                "-noautoopen",
                "-mountpoint",
            ];
            let mut args: Vec<&std::ffi::OsStr> = flags.iter().map(|f| f.as_ref()).collect();
            args.extend([at.as_os_str(), image.as_os_str()]);
            run("/usr/bin/hdiutil", &args)?;
            Ok(Opened(at))
        }
    }

    impl Drop for Opened {
        fn drop(&mut self) {
            let at = self.0.as_os_str();
            if run("/usr/bin/hdiutil", &["detach".as_ref(), at]).is_err() {
                let _ = run(
                    "/usr/bin/hdiutil",
                    &["detach".as_ref(), at, "-force".as_ref()],
                );
            }
            let _ = std::fs::remove_dir(&self.0);
        }
    }

    /// The one application in a folder.
    fn application(folder: &Path) -> Result<PathBuf, Failed> {
        let all = std::fs::read_dir(folder).map_err(other)?;
        let mut apps = all
            .filter_map(|e| Some(e.ok()?.path()))
            .filter(|p| p.extension().is_some_and(|e| e == "app") && p.is_dir());
        match (apps.next(), apps.next()) {
            (Some(app), None) => Ok(app),
            _ => Err(Failed::NotOurs),
        }
    }

    /// Is it this program, and whole enough to be started?
    fn is_ours(app: &Path) -> bool {
        let list = std::fs::read_to_string(app.join("Contents/Info.plist")).unwrap_or_default();
        let named = list.contains(&format!("<string>{IDENTIFIER}</string>"));
        let programs = std::fs::read_dir(app.join("Contents/MacOS"));
        named && programs.is_ok_and(|mut all| all.next().is_some())
    }

    /// Copy the application of a disk image beside the one at `app`. `room` is a folder for the
    /// image to be opened in.
    pub fn prepare(image: &Path, app: &Path, room: &Path) -> Result<Waiting, Failed> {
        let opened = Opened::new(image, room.join(format!("opened-{}", std::process::id())))?;
        let from = application(&opened.0)?;
        if !is_ours(&from) {
            return Err(Failed::NotOurs);
        }
        let new = beside(app, "new").ok_or(Failed::NotOurs)?;
        if new.exists() {
            remove(&new).map_err(denied)?;
        }
        // Made first, to learn from the system itself whether this user may write there.
        std::fs::create_dir(&new).map_err(denied)?;
        // `ditto` keeps what a plain copy loses: links inside the application, and its signature.
        if let Err(e) = run("/usr/bin/ditto", &[from.as_os_str(), new.as_os_str()]) {
            let _ = remove(&new);
            return Err(e);
        }
        let at = app.to_path_buf();
        Ok(Waiting::Copy { new, at })
    }
}

/// The archive for Linux, and the two kinds of packages its systems install themselves.
pub mod linux {
    use super::{Failed, Package, Waiting, beside, denied, other, remove, run};
    use std::path::{Path, PathBuf};

    /// Where the programs are in what a package brings. Only this folder is replaced: it is ours
    /// by its name, wherever the archive was unpacked and whatever else lies around it.
    const HOME: &str = "usr/lib/mish-effects";
    const PROGRAM: &str = "mish";

    /// Which package the program in `folder` came from. `root` is where the system begins.
    pub fn here(folder: &Path, root: &Path) -> Option<(Package, PathBuf)> {
        if !folder.ends_with(HOME) {
            return None;
        }
        if folder != root.join(HOME) {
            return Some((Package::Tar, folder.to_path_buf()));
        }
        // Installed by the system: the one that keeps a list of our files did it.
        let deb = root.join("var/lib/dpkg/info/mish-effects.list").exists();
        let rpm = ["var/lib/rpm", "usr/lib/sysimage/rpm"]
            .iter()
            .any(|base| root.join(base).exists());
        let package = match (deb, rpm) {
            (true, _) => Package::Deb,
            (false, true) => Package::Rpm,
            (false, false) => return None,
        };
        Some((package, folder.to_path_buf()))
    }

    /// The one folder in a folder.
    fn only(folder: &Path) -> Result<PathBuf, Failed> {
        let mut all = std::fs::read_dir(folder).map_err(other)?;
        match (all.next(), all.next()) {
            (Some(Ok(one)), None) if one.path().is_dir() => Ok(one.path()),
            _ => Err(Failed::NotOurs),
        }
    }

    /// Unpack the archive beside the folder of the programs at `at`, and keep that folder of it.
    pub fn prepare(archive: &Path, at: &Path) -> Result<Waiting, Failed> {
        let names = (beside(at, "unpacked"), beside(at, "new"));
        let (Some(unpacked), Some(new)) = names else {
            return Err(Failed::NotOurs);
        };
        for old in [&unpacked, &new] {
            if old.exists() {
                remove(old).map_err(denied)?;
            }
        }
        std::fs::create_dir(&unpacked).map_err(denied)?;
        let made = (|| {
            let args: [&std::ffi::OsStr; 4] = [
                "-xzf".as_ref(),
                archive.as_os_str(),
                "-C".as_ref(),
                unpacked.as_os_str(),
            ];
            run("tar", &args)?;
            let home = only(&unpacked)?.join(HOME);
            if !home.join(PROGRAM).is_file() {
                return Err(Failed::NotOurs);
            }
            std::fs::rename(&home, &new).map_err(denied)
        })();
        let _ = remove(&unpacked);
        let at = at.to_path_buf();
        made.map(|()| Waiting::Copy { new, at })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mish-install-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a folder");
        dir
    }

    /// A folder with one file that says which copy it is.
    fn copy(at: &Path, says: &str) {
        std::fs::create_dir_all(at).expect("a folder");
        std::fs::write(at.join("which"), says).expect("a file");
    }

    fn says(at: &Path) -> String {
        std::fs::read_to_string(at.join("which")).unwrap_or_default()
    }

    fn names(folder: &Path) -> Vec<String> {
        let all = std::fs::read_dir(folder).expect("a folder");
        let mut names: Vec<String> = all
            .map(|e| {
                e.expect("an entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        names.sort();
        names
    }

    #[test]
    fn the_new_copy_takes_the_place_and_nothing_else_is_left() {
        let dir = scratch("swap");
        let (at, new) = (dir.join("Program.app"), dir.join(".Program.app.new-1"));
        copy(&at, "old");
        copy(&new, "new");
        assert_eq!(swap(&new, &at), Ok(()));
        assert_eq!(says(&at), "new");
        assert_eq!(names(&dir), ["Program.app"]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn if_the_new_copy_is_not_there_the_old_one_is_put_back() {
        let dir = scratch("back");
        let at = dir.join("Program.app");
        copy(&at, "old");
        assert!(swap(&dir.join("nothing"), &at).is_err());
        assert_eq!(says(&at), "old");
        assert_eq!(names(&dir), ["Program.app"]);
        // And a program that is not there is not replaced by anything.
        let new = dir.join("new");
        copy(&new, "new");
        assert!(swap(&new, &dir.join("no program")).is_err());
        assert_eq!(names(&dir), ["Program.app", "new"]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn what_earlier_runs_left_beside_the_program_is_thrown_away() {
        let dir = scratch("sweep");
        let at = dir.join("Program.app");
        copy(&at, "here");
        for left in [
            ".Program.app.new-123",
            ".Program.app.old-7",
            ".Program.app.unpacked-99",
        ] {
            copy(&dir.join(left), "left");
        }
        // Not ours by their names: they stay.
        let stay = [
            ".Program.app.new-",
            ".Program.app.new-12a",
            ".Program.app.other-5",
            ".Other.app.new-5",
            "Program.app.new-5",
        ];
        for name in stay {
            copy(&dir.join(name), "stays");
        }
        sweep(&at);
        let mut left: Vec<&str> = stay.to_vec();
        left.push("Program.app");
        left.sort_unstable();
        assert_eq!(names(&dir), left);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_copy_that_waits_takes_the_place_or_goes_away() {
        let dir = scratch("waiting");
        let (at, new) = (dir.join("program"), dir.join(".program.new-1"));
        copy(&at, "old");
        copy(&new, "new");
        let waiting = |at: &Path| Waiting::Copy {
            new: new.clone(),
            at: at.to_path_buf(),
        };
        assert_eq!(waiting(&at).take_place(false), Ok(()));
        assert_eq!(says(&at), "new");
        // A program that is gone from its place: the copy does not stay behind.
        copy(&new, "newer");
        assert!(waiting(&dir.join("gone")).take_place(false).is_err());
        assert_eq!(names(&dir), ["program"]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_copy_for_linux_is_known_by_where_it_is() {
        let root = scratch("root");
        let system = root.join("usr/lib/mish-effects");
        // Built by hand, or put somewhere under another name.
        assert_eq!(linux::here(&root.join("target/debug"), &root), None);
        assert_eq!(linux::here(&root.join("usr/lib/other"), &root), None);
        // The archive, unpacked somewhere.
        let unpacked = root.join("home/me/mish-effects-1.0.0-linux-x86_64/usr/lib/mish-effects");
        let found = linux::here(&unpacked, &root);
        assert_eq!(found, Some((Package::Tar, unpacked)));
        // In the place of the system, but no system knows who put it there.
        assert_eq!(linux::here(&system, &root), None);
        std::fs::create_dir_all(root.join("usr/lib/sysimage/rpm")).expect("a folder");
        let found = linux::here(&system, &root);
        assert_eq!(found, Some((Package::Rpm, system.clone())));
        // A system with both tools: the one that has the list of our files installed it.
        std::fs::create_dir_all(root.join("var/lib/dpkg/info")).expect("a folder");
        std::fs::write(root.join("var/lib/dpkg/info/mish-effects.list"), "").expect("a file");
        let found = linux::here(&system, &root);
        assert_eq!(found, Some((Package::Deb, system)));
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn packages_of_the_system_are_left_to_the_system() {
        let dir = scratch("system");
        let at = dir.join("mish-effects");
        copy(&at, "old");
        let file = dir.join("a package");
        std::fs::write(&file, "a package").expect("a file");
        for package in [Package::Deb, Package::Rpm] {
            assert_eq!(prepare(package, &file, &at, &dir), Err(Failed::NoRight));
        }
        // An installer is the package itself, kept until the program leaves.
        let made = prepare(Package::Windows, &file, &at, &dir);
        assert_eq!(made, Ok(Waiting::Installer(file)));
        assert_eq!(names(&dir), ["a package", "mish-effects"]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[cfg(unix)]
    mod archive {
        use super::*;
        use std::os::unix::fs::PermissionsExt;
        use std::process::Command;

        /// An archive as a release has it: one folder, and the tree of a package in it. `home`
        /// says which copy it is; without it the archive has no program.
        fn archive(dir: &Path, name: &str, home: Option<&str>) -> PathBuf {
            let top = dir.join(name).join("mish-effects-9.9.9-linux-x86_64");
            std::fs::create_dir_all(top.join("usr/bin")).expect("folders");
            if let Some(says) = home {
                let home = top.join("usr/lib/mish-effects");
                copy(&home, says);
                std::fs::write(home.join("mish"), says).expect("a program");
            }
            let out = dir.join(format!("{name}.tar.gz"));
            let made = Command::new("tar")
                .arg("-czf")
                .arg(&out)
                .arg("-C")
                .arg(dir.join(name))
                .arg(".")
                .status()
                .expect("tar");
            assert!(made.success(), "no archive");
            out
        }

        /// The folder of the programs of an archive that was unpacked somewhere.
        fn unpacked(dir: &Path) -> PathBuf {
            let at = dir.join("somewhere/usr/lib/mish-effects");
            copy(&at, "old");
            // What lies around it is not touched.
            std::fs::write(dir.join("somewhere/usr/lib/mine"), "mine").expect("a file");
            at
        }

        #[test]
        fn the_programs_of_an_archive_wait_beside_the_old_ones() {
            let dir = scratch("archive");
            let at = unpacked(&dir);
            let good = archive(&dir, "good", Some("new"));
            let waiting = prepare(Package::Tar, &good, &at, &dir).expect("a copy that waits");
            // Nothing has changed yet, and nothing but the copy lies beside.
            assert_eq!(says(&at), "old");
            let beside = names(&dir.join("somewhere/usr/lib"));
            assert_eq!(beside.len(), 3, "{beside:?}");
            assert_eq!(waiting.take_place(false), Ok(()));
            assert_eq!(says(&at), "new");
            assert_eq!(
                names(&dir.join("somewhere/usr/lib")),
                ["mine", "mish-effects"]
            );

            // An archive without the program, and a file that is no archive.
            let empty = archive(&dir, "empty", None);
            let nothing = dir.join("nothing.tar.gz");
            std::fs::write(&nothing, "not an archive").expect("a file");
            assert_eq!(
                prepare(Package::Tar, &empty, &at, &dir),
                Err(Failed::NotOurs)
            );
            let made = prepare(Package::Tar, &nothing, &at, &dir);
            assert!(matches!(made, Err(Failed::Other(_))), "{made:?}");
            assert_eq!(says(&at), "new", "the program is as it was");
            assert_eq!(
                names(&dir.join("somewhere/usr/lib")),
                ["mine", "mish-effects"]
            );
            let _ = std::fs::remove_dir_all(dir);
        }

        #[test]
        fn where_nothing_may_be_written_the_package_is_left_to_the_user() {
            let dir = scratch("no-right");
            let at = unpacked(&dir);
            let good = archive(&dir, "good", Some("new"));
            let folder = dir.join("somewhere/usr/lib");
            let closed = std::fs::Permissions::from_mode(0o555);
            std::fs::set_permissions(&folder, closed).expect("rights");
            // Whoever may write everywhere is not stopped by that, and learns nothing here.
            let stopped = std::fs::create_dir(folder.join("try")).is_err();
            let made = prepare(Package::Tar, &good, &at, &dir);
            let open = std::fs::Permissions::from_mode(0o755);
            std::fs::set_permissions(&folder, open).expect("rights");
            if stopped {
                assert_eq!(made, Err(Failed::NoRight));
                assert_eq!(says(&at), "old");
                assert_eq!(names(&folder), ["mine", "mish-effects"]);
            }
            let _ = std::fs::remove_dir_all(dir);
        }
    }

    #[cfg(target_os = "macos")]
    mod mac {
        use super::*;
        use crate::updates::install::mac::prepare;
        use std::process::Command;

        /// An application that says which copy it is, named as the system knows this program or
        /// otherwise.
        fn application(at: &Path, says: &str, identifier: &str) {
            std::fs::create_dir_all(at.join("Contents/MacOS")).expect("folders");
            std::fs::write(at.join("Contents/MacOS/mish"), says).expect("a program");
            let list = format!(
                "<plist><dict><key>CFBundleIdentifier</key><string>{identifier}</string></dict></plist>"
            );
            std::fs::write(at.join("Contents/Info.plist"), list).expect("a list");
        }

        fn image(of: &Path, to: &Path) {
            let made = Command::new("/usr/bin/hdiutil")
                .args([
                    "create",
                    "-quiet",
                    "-ov",
                    "-format",
                    "UDZO",
                    "-volname",
                    "MISH Effects",
                    "-srcfolder",
                ])
                .arg(of)
                .arg(to)
                .status()
                .expect("hdiutil");
            assert!(made.success(), "no disk image");
        }

        const OURS: &str = "io.github.sanyechka-development.mish-effects";

        /// A real disk image is opened, its application put in the place of the old one, and
        /// the image closed again. An image with another program changes nothing.
        #[test]
        #[ignore = "makes and opens disk images, which a sandbox does not allow"]
        fn an_application_from_a_disk_image_takes_the_place_of_the_old_one() {
            let dir = scratch("image");
            let (inside, home, room) = (dir.join("inside"), dir.join("home"), dir.join("room"));
            application(&inside.join("MISH Effects.app"), "new", OURS);
            let app = home.join("MISH Effects.app");
            application(&app, "old", OURS);
            let good = dir.join("good.dmg");
            image(&inside, &good);

            let program = |app: &Path| {
                std::fs::read_to_string(app.join("Contents/MacOS/mish")).expect("a program")
            };
            let waiting = prepare(&good, &app, &room).expect("a copy that waits");
            // The image is closed again, and the program is the old one until it leaves.
            assert_eq!(
                names(&room),
                [""; 0],
                "the image is closed and its folder gone"
            );
            assert_eq!(program(&app), "old");
            assert_eq!(names(&home).len(), 2, "the copy lies beside");
            assert_eq!(waiting.take_place(false), Ok(()));
            assert_eq!(program(&app), "new");
            assert_eq!(names(&home), ["MISH Effects.app"]);

            // Another program in the image, and no program at all.
            let other = dir.join("other");
            application(
                &other.join("Something.app"),
                "theirs",
                "com.example.something",
            );
            let (wrong, empty_dir, empty) = (
                dir.join("wrong.dmg"),
                dir.join("empty"),
                dir.join("empty.dmg"),
            );
            image(&other, &wrong);
            std::fs::create_dir_all(&empty_dir).expect("a folder");
            std::fs::write(empty_dir.join("readme"), "nothing").expect("a file");
            image(&empty_dir, &empty);
            for bad in [&wrong, &empty] {
                assert_eq!(prepare(bad, &app, &room), Err(Failed::NotOurs));
                assert_eq!(program(&app), "new", "the program is as it was");
                assert_eq!(names(&home), ["MISH Effects.app"]);
                assert_eq!(names(&room), [""; 0]);
            }
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}
