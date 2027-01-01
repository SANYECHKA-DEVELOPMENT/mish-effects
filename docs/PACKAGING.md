# Installers

`cargo xtask package` builds the programs in release mode and makes the installers of the
system it runs on, in `out/package`:

| System | Files | After installing |
|---|---|---|
| macOS | `MISH-Effects-<version>-macos-<arch>.dmg` | drag the application onto the Applications link; it is in Applications, Launchpad and Spotlight, `.mish` files open with it |
| Debian, Ubuntu | `mish-effects-<version>-linux-<arch>.deb` | in the applications menu, `mish` and `mish-cli` in the terminal, `.mish` files open with it |
| Fedora | `mish-effects-<version>-linux-<arch>.rpm` | the same |
| other Linux | `mish-effects-<version>-linux-<arch>.tar.gz` | unpack anywhere, start `usr/bin/mish` |
| Windows 10, 11 | `MISH-Effects-<version>-windows-<arch>-setup.exe` | in the Start menu, `.mish` files open with it; a desktop shortcut if asked for |

Removing: drag the application to the Trash, remove the package `mish-effects`, or remove
MISH Effects in Windows' Settings → Apps.
Settings stay in the system's settings folder (`mish-effects`).

Project files have an icon of their own in Finder, Explorer and the file managers of Linux
([BRAND.md](../assets/brand/BRAND.md)), and a double click opens them. Windows and Linux
start the program with the path of the file. On macOS the application is asked with an Apple
event, which `mish-finder` hears, also when it is running already: then the open project is
replaced, after the usual question about unsaved changes.

## What is inside

The application, the command line tool and the media helper, with the FFmpeg libraries the
helper was built with. The machine's own FFmpeg is never used, and nothing else has to be
installed. For a package that is passed on they are conda-forge's (`MISH_FFMPEG=conda` in
`scripts/ci-ffmpeg.sh`), which say where the source of each library is; next to the
installer is a `-library-recipes.tar.gz` with that ([ADR 013](adr/013-libraries-and-their-source.md)). The code is in `xtask/src/package.rs` and one file per system next to it; menu
entry, file type and `Info.plist` are in `packaging/`.

- **macOS.** Every library the programs reach outside the system goes into
  `Contents/Frameworks`, all references are turned to it, and the task fails if one still
  points out of the application. `LSMinimumSystemVersion` is the newest system any part
  asks for; Homebrew's FFmpeg asks for the system it was built on.
- **Linux.** Programs and libraries are in `/usr/lib/mish-effects`. `FFMPEG_DIR` has to
  name the FFmpeg used for the build. The package asks for the glibc its parts ask for, so
  it is built on the oldest system there is; an unknown system library stops the task.
  Tools: `patchelf`, `dpkg-deb`, `rpmbuild`.
- **Windows.** The libraries are next to the programs, where Windows looks first.
  `FFMPEG_DIR` has to name the FFmpeg used for the build. The Visual C++ runtime is built
  into the programs, as a fresh Windows lacks it; an unknown system library stops the task.
  The installer needs no administrator: it installs for one person, or for everyone when
  asked. It speaks English and Russian. An update installs over the old version.
  Tool: Inno Setup 6 (`MISH_ISCC` names its `ISCC.exe` if it is somewhere unusual).

## Checks

The `package` workflow runs when something about packaging changes, or by hand. It builds
the installers, installs them on clean systems (macOS on Apple silicon and Intel, Ubuntu
22.04 and 24.04, Debian 12, Fedora, Windows Server 2025), reads a video, renders a frame, takes a picture of the
window, and removes them. The files are attached to the run and are not published.

The same on one machine, without touching Applications:

```sh
cargo xtask package
scripts/package-smoke-macos.sh out/package/*.dmg clip.mp4 "$PWD/out/apps"
```

On Windows it installs for the current person, and stops if MISH Effects is there already:

```powershell
cargo xtask package
powershell -ExecutionPolicy Bypass -File scripts/package-smoke-windows.ps1 (Get-Item out/package/*-setup.exe) clip.mp4
```

## Before a public release

- **All four systems.** The merge queue does not try the Mac with Intel. The run of the last
  night on `main` has to be green there too, or start one by hand: Actions → ci → Run workflow,
  branch `main`.
- **Signing.** Without `MISH_SIGN_IDENTITY` (a Developer ID) the macOS application is
  signed for no one: it runs, but macOS asks to allow it in System Settings → Privacy &
  Security first. Notarization is not done yet.
  The Windows installer is not signed either: SmartScreen warns about it until it is.
- **Source of the libraries.** FFmpeg, x264 and x265 are under the GPL: whoever gets the
  installer must be able to get the source of everything linked together there, in the same
  versions. Start the `package` workflow by hand: its last job makes
  `mish-effects-<version>-library-sources.tar` from the recipes of all installers. Attach
  it to the same release. On one machine:

  ```sh
  cargo xtask sources path/to/*-library-recipes.tar.gz
  ```

  An archive that its authors no longer give out, or have packed again, stops it: see
  `ELSEWHERE` and `PACKED_AGAIN` in `xtask/src/package/sources.rs`.
- **The release itself.** Actions → package → Run workflow, branch `main`, "Make a draft
  release". It builds and tries the installers once more, makes the archive of sources and
  puts all of it with checksums into a draft (`scripts/release-draft.sh`), whose text is
  `packaging/release-notes.md`. Look at the draft under Releases and publish it there: the
  tag is made then. The list of checksums is signed with the key of the updates (see
  below). GitHub signs every file as built in this repository from this commit
  (`gh attestation verify <file> --repo SANYECHKA-DEVELOPMENT/mish-effects`); macOS and
  Windows do not look at that signature. The release is from the workflow, so no one of us stands beside it as
  its author.
- **Later** (docs/ROADMAP.md, phase 16): one image for both kinds of Mac, AppImage,
  Flatpak, ARM Linux.

## A trial version

A version with a dash, such as `0.2.0-rc.1`, is a trial one: it is released to try something on
real computers before the release it leads to, first of all the update from inside the program,
which needs two releases to be tried at all.

- **In the packages** it is written as each system takes it. macOS and Windows compare numbers
  only, so `CFBundleVersion` and the version of the installer are `0.2.0`; what the user sees is
  the whole of it. For `dpkg` and `rpm` it is `0.2.0~rc.1`, which they sort before `0.2.0`; the
  names of the files keep the dash, as the program asks for them.
- **The release** is marked as a pre-release by `scripts/release-draft.sh`, with the text of
  `packaging/release-notes-trial.md`. GitHub does not show it as the latest, and the links to
  the latest release in the README go on leading to the one before.
- **The program** offers a trial version only to a copy that is a trial version itself, and to
  such a copy the release it leads to as well: `0.2.0-rc.1` is offered `0.2.0-rc.2`, and then
  `0.2.0`.
- **To make one:** set the version in `Cargo.toml`, merge, run the `package` workflow with
  "Make a draft release", and publish the draft. For the next one do the same with the next
  number, then go through "Download and install" on each system from the one before.

## Updates from inside the program

A copy that came from a release gets the next one itself: "Download and install" in the
window that tells of a newer version ([ADR 051](adr/051-updates-from-inside.md)). The code
is in `crates/mish-app/src/updates/`.

- **What a release must have.** `SHA256SUMS.txt`, and `SHA256SUMS.txt.sig` with its
  signature: Ed25519, 128 hexadecimal digits. `scripts/release-draft.sh` makes both, and
  stops if the secret `MISH_UPDATE_KEY` of the repository is not there. The public half of
  that key is in `updates/trust.rs`. A package is taken only if the list is signed with it,
  names the package, and the sum is the one of the file that came.
- **The names of the packages** are part of this: `Package::file` in `updates/trust.rs`
  says which file a copy asks for. A package under another name is not found by the
  versions that are out already.
- **By hand**, with OpenSSL 3 or newer (the one that comes with macOS does not know this
  kind of key):

  ```sh
  cat > mish-update-key.pub <<'KEY'
  -----BEGIN PUBLIC KEY-----
  MCowBQYDK2VwAyEAM9JnW8eVyExY64Yk4BFeic4lenhEJ9RQrgOVJJvCdVw=
  -----END PUBLIC KEY-----
  KEY
  xxd -r -p SHA256SUMS.txt.sig > sums.sig
  openssl pkeyutl -verify -pubin -inkey mish-update-key.pub -rawin -in SHA256SUMS.txt -sigfile sums.sig
  shasum -a 256 -c SHA256SUMS.txt --ignore-missing
  ```

- **How it gets into place.** While the program runs, the new copy is only made ready
  beside it; it takes the place when the program leaves. macOS copies the application of the
  disk image. The archive for Linux replaces its `usr/lib/mish-effects` and nothing else.
  Windows runs the installer with `/VERYSILENT`, and with `/again=1` the installer starts
  the program again. With a `.deb` or an `.rpm`, and where the user may not write, the
  checked package is shown in its folder and nothing is installed.
- **Without a window.** `mish --update` does the same from a terminal or a script, and with
  `--restart` it starts the program afterwards. It ends with 0 when the newer version is in
  place or there is none, with 1 when it failed, and with 3 when the checked package has to be
  installed by hand: where that lies is the last line it says. `mish --version` says which
  version a copy is.
- **After a release, try it.** The `try-update` workflow, started by hand with the tag of the
  release before, installs that release on a machine of each system and has it update itself
  to the newest one with `mish --update`: the disk image on macOS and the installer on Windows
  with a start afterwards, the archive and the `.deb` on Linux. The tests cover the download,
  the signature and the swap, but not the systems' own tools; this does. It cannot be tried
  before two releases are out, which is what trial versions are for.
- **Another key.** `KEYS` in `updates/trust.rs` is a list. A release that brings a second
  key in it is still signed with the old one; the ones after it are signed with the new
  one, and the old one leaves the list a few releases later. The key written out above
  changes with it.
