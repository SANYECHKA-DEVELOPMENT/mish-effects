// SPDX-License-Identifier: GPL-3.0-only
//! Putting a package that was checked (`fetch`) in the place of this copy of the program.
//!
//! The copy that runs is moved aside, the new one takes its name, and only then is the old one
//! thrown away: at every moment there is a whole program under that name, or the old one is put
//! back. The program is started again by whoever asked for the update.

use super::trust::Package;
use std::path::{Path, PathBuf};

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

/// How this copy came to the computer, and where it is. `None` for one that was built by hand:
/// nothing of a release can take its place.
pub fn here() -> Option<(Package, PathBuf)> {
    let exe = std::env::current_exe().ok()?;
    if cfg!(target_os = "macos") {
        // <name>.app/Contents/MacOS/<the program>
        let app = exe.parent()?.parent()?.parent()?;
        let inside = exe.parent()?.ends_with("Contents/MacOS");
        let bundle = app.extension().is_some_and(|e| e == "app");
        let intel = cfg!(target_arch = "x86_64");
        return (inside && bundle).then(|| (Package::Mac { intel }, app.to_path_buf()));
    }
    None
}

/// A name beside `at`, in the same folder and so on the same disk, that nothing has yet.
fn beside(at: &Path, what: &str) -> Option<PathBuf> {
    let name = at.file_name()?.to_string_lossy();
    Some(at.with_file_name(format!(".{name}.{what}-{}", std::process::id())))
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
pub fn swap(new: &Path, at: &Path) -> Result<(), Failed> {
    let old = beside(at, "old").ok_or(Failed::Other("the program has no name".into()))?;
    let denied = |e: std::io::Error| match e.kind() {
        std::io::ErrorKind::PermissionDenied => Failed::NoRight,
        _ => other(e),
    };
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

#[cfg(target_os = "macos")]
pub mod mac {
    use super::{Failed, beside, other, remove, swap};
    use std::path::{Path, PathBuf};
    use std::process::Command;

    /// What the system calls this program: an application of another name is not put in its place.
    const IDENTIFIER: &str = "io.github.sanyechka-development.mish-effects";

    fn run(program: &str, args: &[&std::ffi::OsStr]) -> Result<(), Failed> {
        let out = Command::new(program).args(args).output().map_err(other)?;
        if out.status.success() {
            return Ok(());
        }
        let said = String::from_utf8_lossy(&out.stderr);
        Err(Failed::Other(format!("{program}: {}", said.trim())))
    }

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

    /// Put the application of a disk image where `app` is. `room` is a folder for the image to be
    /// opened in.
    pub fn install(image: &Path, app: &Path, room: &Path) -> Result<(), Failed> {
        let opened = Opened::new(image, room.join(format!("opened-{}", std::process::id())))?;
        let from = application(&opened.0)?;
        if !is_ours(&from) {
            return Err(Failed::NotOurs);
        }
        let new = beside(app, "new").ok_or(Failed::NotOurs)?;
        if new.exists() {
            remove(&new).map_err(other)?;
        }
        // `ditto` keeps what a plain copy loses: links inside the application, and its signature.
        if let Err(e) = run("/usr/bin/ditto", &[from.as_os_str(), new.as_os_str()]) {
            let _ = remove(&new);
            let no_right = app.parent().is_some_and(|p| {
                p.metadata().is_ok_and(|m| m.permissions().readonly()) || is_denied(&e)
            });
            return Err(if no_right { Failed::NoRight } else { e });
        }
        let done = swap(&new, app);
        if done.is_err() {
            let _ = remove(&new);
        }
        done
    }

    fn is_denied(e: &Failed) -> bool {
        matches!(e, Failed::Other(said) if said.contains("Permission denied"))
    }

    /// Start the application at `app` once this program is gone.
    pub fn start_again(app: &Path) -> std::io::Result<()> {
        let wait = format!(
            "while kill -0 {} 2>/dev/null; do sleep 0.2; done; open \"$0\"",
            std::process::id()
        );
        Command::new("/bin/sh")
            .arg("-c")
            .arg(wait)
            .arg(app)
            .spawn()
            .map(|_| ())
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

    #[cfg(target_os = "macos")]
    mod mac {
        use super::*;
        use crate::updates::install::mac::install;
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

            assert_eq!(install(&good, &app, &room), Ok(()));
            let now = std::fs::read_to_string(app.join("Contents/MacOS/mish")).expect("a program");
            assert_eq!(now, "new");
            assert_eq!(names(&home), ["MISH Effects.app"]);
            assert_eq!(
                names(&room),
                [""; 0],
                "the image is closed and its folder gone"
            );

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
                assert_eq!(install(bad, &app, &room), Err(Failed::NotOurs));
                let now =
                    std::fs::read_to_string(app.join("Contents/MacOS/mish")).expect("a program");
                assert_eq!(now, "new", "the program is as it was");
                assert_eq!(names(&home), ["MISH Effects.app"]);
                assert_eq!(names(&room), [""; 0]);
            }
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}
