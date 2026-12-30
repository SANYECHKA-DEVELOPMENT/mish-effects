// SPDX-License-Identifier: GPL-3.0-only
//! Updates as the user meets them: the first-run question, the note in the status bar, the
//! window with the changes, and the newer version that is got from it. The answers and the
//! packages come from servers in the test.

use super::{Launch, MishApp};
use crate::dialogs::After;
use crate::dialogs::Dialog;
use crate::i18n::Lang;
use crate::session::Session;
use crate::updates::fetch::tests::site;
use crate::updates::install::{Failed, Waiting};
use crate::updates::tests::server;
use crate::updates::trust::tests::{key, list};
use crate::updates::trust::{self, Package};
use crate::updates::{File, Mode, PAGE, Release, Stage, State};
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const NEW: &str = r###"[{"tag_name":"v7.1.0","html_url":"https://github.com/SANYECHKA-DEVELOPMENT/mish-effects/releases/tag/v7.1.0",
    "body":"## Timeline\r\n- Layers can be grouped\r\n- Long names of layers, compositions and footage are cut in the middle, so that their numbers at the end stay readable in narrow columns"},
    {"tag_name":"v7.0.0","body":"First public version."}]"###;

fn window(url: String) -> Harness<'static, MishApp> {
    let mut h = Harness::builder()
        .with_size(egui::vec2(1440.0, 900.0))
        .build_eframe(|cc| {
            let mut app = MishApp::new(
                cc,
                Launch {
                    session: Some(Session::untitled()),
                    adapter: "test".into(),
                    lang: Some(Lang::En),
                    ..Launch::default()
                },
            );
            app.updates.use_server(url);
            app
        });
    h.run_steps(3);
    h
}

fn click(h: &mut Harness<'_, MishApp>, label: &str) {
    h.get_by_label(label).click();
    h.run_steps(4);
}

fn wait(h: &mut Harness<'_, MishApp>) {
    let start = Instant::now();
    while *h.state().updates.state() == State::Checking {
        assert!(start.elapsed() < Duration::from_secs(20), "no answer");
        std::thread::sleep(Duration::from_millis(5));
        h.run_steps(1);
    }
    h.run_steps(3);
}

#[test]
fn the_first_run_asks_and_the_status_bar_tells() {
    let mut h = window(server("200 OK", NEW));
    h.state_mut().settings.welcomed = false;
    h.state_mut().settings.updates = None;
    h.state_mut().dialog = Dialog::Welcome;
    h.run_steps(3);
    // No answer is chosen beforehand, and nothing is asked over the network before it.
    let start = h.get_by_role_and_label(Role::Button, "Start");
    assert!(start.accesskit_node().is_disabled());
    click(&mut h, "Start");
    assert_eq!(h.state().dialog, Dialog::Welcome);
    assert_eq!(*h.state().updates.state(), State::Unknown);
    click(&mut h, "When the program starts");
    assert_eq!(*h.state().updates.state(), State::Unknown);
    click(&mut h, "Start");
    assert!(h.state().settings.answered());
    assert_eq!(h.state().settings.updates, Some(Mode::AtStart));
    wait(&mut h);
    // Work is not interrupted: a line in the status bar, the window on request.
    assert_eq!(h.state().dialog, Dialog::None);
    click(&mut h, "Version 7.1.0 is available");
    assert_eq!(h.state().dialog, Dialog::Update);
    h.get_by_label("Layers can be grouped");
    h.get_by_label("First public version.");
    h.get_by_label("Open download page").click();
    let mut opened = None;
    for _ in 0..4 {
        h.step();
        for c in &h.output().platform_output.commands {
            if let egui::OutputCommand::OpenUrl(u) = c {
                opened = Some(u.url.clone());
            }
        }
    }
    assert_eq!(opened, Some(format!("{PAGE}/tag/v7.1.0")));
    assert_eq!(h.state().dialog, Dialog::None);
}

#[test]
fn choosing_by_hand_asks_nothing() {
    let mut h = window(server("200 OK", NEW));
    h.state_mut().settings.updates = None;
    h.state_mut().dialog = Dialog::Welcome;
    h.run_steps(3);
    click(&mut h, "Only when I ask");
    click(&mut h, "Start");
    assert_eq!(h.state().dialog, Dialog::None);
    assert_eq!(*h.state().updates.state(), State::Unknown);
    // The settings have the same choice and a button for now.
    h.state_mut().dialog = Dialog::Settings(Default::default());
    h.run_steps(3);
    // The last of the settings: it may be below what fits into the window.
    h.get_by_label("Check now").scroll_to_me();
    h.run_steps(30);
    click(&mut h, "Check now");
    assert_eq!(h.state().dialog, Dialog::Update);
    wait(&mut h);
    h.get_by_label("Open download page");
}

#[test]
fn the_menu_says_when_nothing_is_new_and_when_it_failed() {
    let mut h = window(server("200 OK", "[]"));
    click(&mut h, "Help");
    click(&mut h, "Check for Updates…");
    wait(&mut h);
    h.get_by_label("You have the newest version");
    click(&mut h, "Close");
    // Asked too often; then the next try gets through.
    h.state_mut()
        .updates
        .use_server(server("429 Slow down", ""));
    h.state_mut().run(crate::actions::Action::CheckUpdates);
    wait(&mut h);
    h.get_by_label("GitHub asks to wait. Try again in an hour.");
    h.state_mut().updates.use_server(server("200 OK", NEW));
    click(&mut h, "Try again");
    wait(&mut h);
    h.get_by_label("Open download page");
}

const MAC: Package = Package::Mac { intel: false };

/// A program in a folder of the test, with a file that says which copy it is.
fn program(name: &str) -> (PathBuf, PathBuf) {
    let dir = std::env::temp_dir().join(format!("mish-window-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let at = dir.join("home/Program.app");
    std::fs::create_dir_all(&at).expect("a folder");
    std::fs::write(at.join("which"), "old").expect("a file");
    (dir, at)
}

fn which(at: &Path) -> String {
    std::fs::read_to_string(at.join("which")).unwrap_or_default()
}

/// Version 7.1.0 on a site of the test: `package` is what the site gives under the name of the
/// package, `signed` is what its list was signed for.
fn release(package: &[u8], signed: &[u8], key_of: u8) -> (Release, [u8; 32]) {
    let version = semver::Version::new(7, 1, 0);
    let name = MAC.file(&version);
    let (pair, public) = key(key_of);
    let (sums, signature) = list(&[(&name, signed)], &pair);
    let all: [(&str, &[u8]); 3] = [
        (&name, package),
        (trust::SUMS, &sums),
        (trust::SIGNATURE, signature.as_bytes()),
    ];
    let base = site(all.iter().map(|(n, b)| (*n, b.to_vec())).collect());
    let files = all.iter().map(|(name, bytes)| File {
        name: (*name).to_owned(),
        url: format!("{base}/{name}"),
        size: bytes.len() as u64,
    });
    let release = Release {
        version,
        notes: "- Layers can be grouped".into(),
        page: format!("{PAGE}/tag/v7.1.0"),
        files: files.collect(),
    };
    (release, public)
}

/// What makes a package ready in the test: a folder beside the program, and the package in it
/// says which copy it is.
fn beside(_: Package, file: &Path, at: &Path, _: &Path) -> Result<Waiting, Failed> {
    let other = |e: std::io::Error| Failed::Other(e.to_string());
    let new = at.with_file_name(".Program.app.new");
    std::fs::create_dir_all(&new).map_err(other)?;
    std::fs::copy(file, new.join("which")).map_err(other)?;
    let at = at.to_path_buf();
    Ok(Waiting::Copy { new, at })
}

fn no_right(_: Package, _: &Path, _: &Path, _: &Path) -> Result<Waiting, Failed> {
    Err(Failed::NoRight)
}

type Prepare = fn(Package, &Path, &Path, &Path) -> Result<Waiting, Failed>;

/// The window of a copy that came from a release, which knows of version 7.1.0.
fn offered(
    dir: &Path,
    at: &Path,
    found: (Release, [u8; 32]),
    prepare: Prepare,
) -> Harness<'static, MishApp> {
    let mut h = window(server("200 OK", "[]"));
    let (release, public) = found;
    let updates = &mut h.state_mut().updates;
    updates.use_copy(
        (MAC, at.to_path_buf()),
        vec![public],
        dir.join("packages"),
        prepare,
    );
    updates.use_found(vec![release]);
    h.state_mut().dialog = Dialog::Update;
    h.run_steps(3);
    h
}

/// Until the version on its way is there, or is known not to come.
fn arrive(h: &mut Harness<'_, MishApp>) -> Stage {
    let start = Instant::now();
    loop {
        let stage = h.state().updates.stage().expect("a copy of a release");
        let on_its_way = matches!(
            stage,
            Stage::Asking | Stage::Getting { .. } | Stage::Preparing
        );
        if !on_its_way {
            h.run_steps(3);
            return stage;
        }
        assert!(start.elapsed() < Duration::from_secs(20), "{stage:?}");
        std::thread::sleep(Duration::from_millis(5));
        h.run_steps(1);
    }
}

#[test]
fn a_newer_version_is_got_from_the_window_and_is_there_after_leaving() {
    let (dir, at) = program("got");
    let mut h = offered(&dir, &at, release(b"new", b"new", 31), beside);
    let told = h.get_all_by_label("Version 7.1.0 is available").count();
    assert_eq!(told, 2, "the window and the status bar");
    h.get_by_label("Layers can be grouped");
    // The page stays one click away for whoever wants to do it by hand.
    h.get_by_label("Open download page");
    click(&mut h, "Download and install");
    assert_eq!(arrive(&mut h), Stage::Ready);
    h.get_by_label("Version 7.1.0 is ready. It replaces this one when the program closes.");
    assert!(h.query_by_label("Download and install").is_none());
    // Work goes on in the old one, and the status bar remembers.
    assert_eq!(which(&at), "old");
    click(&mut h, "Close");
    assert_eq!(h.state().dialog, Dialog::None);
    click(&mut h, "Version 7.1.0 is ready: restart to use it");
    assert_eq!(h.state().dialog, Dialog::Update);

    // Unsaved work is asked about before the program leaves, as on any other way out.
    let s = h.state_mut().session.as_mut().expect("session");
    let id = s.doc.project().peek_id();
    let unsaved = mish_core::command::Command::AddComp {
        id,
        name: "Unsaved".into(),
        parent: None,
        settings: crate::dialogs::default_comp(),
    };
    s.apply_in(unsaved, None);
    click(&mut h, "Restart now");
    assert_eq!(h.state().dialog, Dialog::Unsaved(After::Restart));
    assert!(!h.state().start_again && !h.state().allow_close);
    assert_eq!(which(&at), "old");
    click(&mut h, "Don't Save");
    assert!(h.state().start_again && h.state().allow_close);

    // The window is gone: now the new one takes the place, and nothing else is left there.
    h.state_mut().updates.leave(false);
    assert_eq!(which(&at), "new");
    let left = std::fs::read_dir(dir.join("home")).map_or(0, Iterator::count);
    assert_eq!(left, 1, "only the program");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn what_is_not_the_released_file_is_not_installed_and_the_window_says_so() {
    // The site gives another file than the one the list was signed for.
    let (dir, at) = program("changed");
    let mut h = offered(&dir, &at, release(b"changed", b"new", 32), beside);
    click(&mut h, "Download and install");
    assert!(matches!(arrive(&mut h), Stage::NotFetched(_)));
    h.get_by_label("Could not download the update");
    h.get_by_label("The downloaded file is not the one that was released. It was thrown away.");
    h.get_by_label("Try again");
    h.get_by_label("Open download page");
    let kept = std::fs::read_dir(dir.join("packages")).map_or(0, Iterator::count);
    assert_eq!(kept, 0, "nothing of it stays on the disk");
    // Leaving changes nothing either.
    h.state_mut().updates.leave(false);
    assert_eq!(which(&at), "old");
    let _ = std::fs::remove_dir_all(dir);

    // A list signed by somebody else.
    let (dir, at) = program("theirs");
    let (found, _) = release(b"new", b"new", 33);
    let (_, another) = key(34);
    let mut h = offered(&dir, &at, (found, another), beside);
    click(&mut h, "Download and install");
    assert!(matches!(arrive(&mut h), Stage::NotFetched(_)));
    h.get_by_label(
        "The files of this release are not signed by the project. Nothing was installed.",
    );
    assert_eq!(which(&at), "old");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn where_the_program_may_not_be_replaced_the_checked_package_is_offered() {
    let (dir, at) = program("no-right");
    let mut h = offered(&dir, &at, release(b"new", b"new", 35), no_right);
    click(&mut h, "Download and install");
    let Stage::NotPlaced(Failed::NoRight, package) = arrive(&mut h) else {
        panic!("{:?}", h.state().updates.stage());
    };
    // The package is whole and stays, to be installed by hand.
    assert_eq!(std::fs::read(&package).expect("a package"), b"new");
    h.get_by_label("Show the package");
    h.get_by_label("Open download page");
    assert!(h.query_by_label("Restart now").is_none());
    h.state_mut().updates.leave(false);
    assert_eq!(which(&at), "old");
    let _ = std::fs::remove_dir_all(dir);
}

/// A copy that was built by hand is only shown the page: nothing of a release can replace it.
#[test]
fn a_copy_built_by_hand_is_shown_the_page() {
    let mut h = window(server("200 OK", "[]"));
    let (found, _) = release(b"new", b"new", 36);
    h.state_mut().updates.use_found(vec![found]);
    h.state_mut().dialog = Dialog::Update;
    h.run_steps(3);
    assert_eq!(h.state().updates.stage(), None);
    h.get_by_label("Open download page");
    assert!(h.query_by_label("Download and install").is_none());
}

/// A site that gives a third of a large file and then keeps silent.
fn slow() -> String {
    use std::io::{Read, Write};
    let l = std::net::TcpListener::bind("127.0.0.1:0").expect("port");
    let at = l.local_addr().expect("address");
    std::thread::spawn(move || {
        if let Ok((mut s, _)) = l.accept() {
            let (mut got, mut buf) = (Vec::new(), [0u8; 1024]);
            while !got.windows(4).any(|w| w == b"\r\n\r\n") {
                match s.read(&mut buf) {
                    Ok(n) if n > 0 => got.extend_from_slice(&buf[..n]),
                    _ => return,
                }
            }
            let head = "HTTP/1.1 200 OK\r\nContent-Length: 157286400\r\n\r\n";
            let _ = s.write_all(head.as_bytes());
            let _ = s.write_all(&vec![0u8; 52_428_800]);
            std::thread::sleep(Duration::from_secs(30));
        }
    });
    format!("http://{at}/package")
}

#[test]
#[ignore = "writes pictures to look at, into the folder MISH_LOOK"]
fn pictures_of_a_newer_version_on_its_way() {
    let out = PathBuf::from(std::env::var_os("MISH_LOOK").expect("a folder"));
    // The longest words and the other direction of writing among them.
    for lang in [Lang::En, Lang::Ru, Lang::De, Lang::Ar] {
        let save = |h: &mut Harness<'_, MishApp>, what: &str| {
            h.state_mut().settings.language = Some(lang);
            h.run_steps(4);
            let img = h.render().expect("a picture");
            let file = out.join(format!("update-{}-{what}.png", lang.key()));
            img.save(file).expect("written");
        };
        let tr = |key: &str| crate::i18n::tr_in(lang, key);

        let (dir, at) = program("look");
        let mut h = offered(&dir, &at, release(b"new", b"new", 41), beside);
        save(&mut h, "offered");
        click(&mut h, tr("update-install"));
        arrive(&mut h);
        save(&mut h, "ready");

        let mut h = offered(&dir, &at, release(b"changed", b"new", 42), beside);
        save(&mut h, "offered");
        click(&mut h, tr("update-install"));
        arrive(&mut h);
        save(&mut h, "changed");

        let mut h = offered(&dir, &at, release(b"new", b"new", 43), no_right);
        save(&mut h, "offered");
        click(&mut h, tr("update-install"));
        arrive(&mut h);
        save(&mut h, "no-right");

        // A package that comes slowly.
        let (mut found, public) = release(b"new", b"new", 44);
        found.files[0].url = slow();
        found.files[0].size = 157_286_400;
        let mut h = offered(&dir, &at, (found, public), beside);
        save(&mut h, "offered");
        click(&mut h, tr("update-install"));
        let start = Instant::now();
        while !matches!(h.state().updates.stage(), Some(Stage::Getting { done, .. }) if done > 40_000_000)
        {
            assert!(start.elapsed() < Duration::from_secs(20), "nothing comes");
            std::thread::sleep(Duration::from_millis(20));
            h.run_steps(1);
        }
        save(&mut h, "getting");
        click(&mut h, tr("button-close"));
        save(&mut h, "getting-status");
        let _ = std::fs::remove_dir_all(dir);
    }
}
