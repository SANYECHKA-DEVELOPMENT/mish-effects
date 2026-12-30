// SPDX-License-Identifier: GPL-3.0-only
//! Looking for a newer version among the project's public releases.
//!
//! This is the only request the program makes. It is made when the user asks for it, or at
//! start if they chose that; it says nothing about the user or their projects. The answer
//! comes from outside, so links in it are followed only to the project's own release pages.
//!
//! A copy that came from a release can get the newer one from here: the package is downloaded
//! (`fetch`), taken only if the project signed for it (`trust`), made ready beside the program
//! and put in its place when the program leaves (`install`). A copy that was built by hand is
//! shown the page of the release.

pub mod fetch;
pub mod install;
pub mod trust;

use fetch::{Fetch, Step, Why};
use install::{Failed, Waiting};
use semver::Version;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;
use trust::Package;

const RELEASES: &str =
    "https://api.github.com/repos/SANYECHKA-DEVELOPMENT/mish-effects/releases?per_page=30";
/// Where releases are read about and downloaded.
// NOTE: with capitals, as GitHub writes it in its answers: links in them are compared with this.
pub const PAGE: &str = "https://github.com/SANYECHKA-DEVELOPMENT/mish-effects/releases";
/// The whole request, from the name lookup to the last byte.
const LIMIT: Duration = Duration::from_secs(15);
const MAX_ANSWER: u64 = 4 * 1024 * 1024;
/// Characters of one release's notes that are shown.
const MAX_NOTES: usize = 20_000;

/// When to look for updates. There is no default: the first run asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    /// Only when asked to.
    Manual,
    /// Every time the program starts.
    AtStart,
}

/// A version newer than this one.
#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub version: Version,
    /// What changed, as Markdown.
    pub notes: String,
    pub page: String,
    /// What can be downloaded of it: only files of the project's own releases.
    pub files: Vec<File>,
}

/// A file of a release.
#[derive(Clone, Debug, PartialEq)]
pub struct File {
    pub name: String,
    pub url: String,
    pub size: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Problem {
    /// No answer, with the reason for the curious.
    NoConnection(String),
    /// The server wants fewer requests from this address.
    TooMany,
    BadAnswer(String),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum State {
    #[default]
    Unknown,
    Checking,
    Newest,
    /// Newer versions, the newest first; never empty.
    Found(Vec<Release>),
    Failed(Problem),
}

/// What makes a package ready beside the program: `install::prepare`, or what a test says.
type Prepare = fn(Package, &Path, &Path, &Path) -> Result<Waiting, Failed>;

/// How far a newer version is on its way into the place of this copy.
#[derive(Debug, Default)]
enum Coming {
    #[default]
    No,
    Getting(Fetch),
    /// With the package that is made ready.
    Preparing(Receiver<Result<Waiting, Failed>>, PathBuf),
    Ready(Waiting),
    NotFetched(Why),
    NotPlaced(Failed, PathBuf),
}

/// The same, as the window tells it.
#[derive(Clone, Debug, PartialEq)]
pub enum Stage {
    /// It can be got from here, and nothing was asked for yet.
    Offered,
    /// The signed list of the release is asked for.
    Asking,
    /// So many bytes of the package are there, of so many.
    Getting {
        done: u64,
        of: u64,
    },
    /// The package is whole and ours, and is made ready beside the program.
    Preparing,
    /// It takes the place of the program when the program leaves.
    Ready,
    NotFetched(Why),
    /// The package is whole and ours and lies there, but it is not put in place from here.
    NotPlaced(Failed, PathBuf),
}

#[derive(Debug)]
pub struct Updates {
    url: String,
    ctx: egui::Context,
    state: State,
    rx: Option<Receiver<State>>,
    /// How this copy came to the computer and where it is, if a release can take its place.
    here: Option<(Package, PathBuf)>,
    /// Those that may have signed a release.
    keys: Vec<[u8; 32]>,
    /// Where a package lies until it is in place.
    folder: PathBuf,
    prepare: Prepare,
    coming: Coming,
}

/// Beside what the program can make again.
fn folder() -> PathBuf {
    let kept = crate::keeper::folder().and_then(|f| Some(f.parent()?.join("updates")));
    kept.unwrap_or_else(|| std::env::temp_dir().join("mish-effects-updates"))
}

/// Make the package ready beside the program, away from the window: a whole program is copied.
fn make_ready(
    prepare: Prepare,
    (package, at): (Package, PathBuf),
    file: PathBuf,
    room: PathBuf,
    ctx: egui::Context,
) -> Coming {
    let (tx, rx) = mpsc::channel();
    let from = file.clone();
    let work = move || {
        let _ = tx.send(prepare(package, &from, &at, &room));
        ctx.request_repaint();
    };
    // Not waited for when the window closes: what it leaves half made is thrown away by the
    // next one that is made ready.
    let started = std::thread::Builder::new()
        .name("update".into())
        .spawn(work);
    match started {
        Ok(_) => Coming::Preparing(rx, file),
        Err(e) => Coming::NotPlaced(Failed::Other(e.to_string()), file),
    }
}

/// The version of this build.
pub fn current() -> Version {
    // Cargo accepts only versions that parse.
    Version::parse(env!("CARGO_PKG_VERSION")).unwrap_or(Version::new(0, 0, 0))
}

impl Updates {
    pub fn new(ctx: egui::Context) -> Updates {
        Updates {
            url: RELEASES.to_owned(),
            ctx,
            state: State::Unknown,
            rx: None,
            here: install::here(),
            keys: trust::KEYS.to_vec(),
            folder: folder(),
            prepare: install::prepare,
            coming: Coming::No,
        }
    }

    pub fn state(&self) -> &State {
        &self.state
    }

    /// The newest version, if it is newer than this one.
    pub fn newer(&self) -> Option<&Release> {
        match &self.state {
            State::Found(list) => list.first(),
            _ => None,
        }
    }

    /// Ask in the background; a check under way is not started again.
    pub fn check(&mut self) {
        if self.rx.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let (url, ctx) = (self.url.clone(), self.ctx.clone());
        // Not waited for when the window closes: it touches nothing that is torn down.
        let started = std::thread::Builder::new()
            .name("updates".into())
            .spawn(move || {
                let state = match ask(&url).and_then(|text| newer_than(&current(), &text)) {
                    Ok(list) if list.is_empty() => State::Newest,
                    Ok(list) => State::Found(list),
                    Err(p) => State::Failed(p),
                };
                let _ = tx.send(state);
                ctx.request_repaint();
            });
        match started {
            Ok(_) => {
                self.rx = Some(rx);
                self.state = State::Checking;
            }
            Err(e) => self.state = State::Failed(Problem::NoConnection(e.to_string())),
        }
    }

    /// Take the answer if it has come, and what became of a version on its way.
    pub fn poll(&mut self) {
        self.follow();
        let Some(rx) = &self.rx else { return };
        match rx.try_recv() {
            Ok(state) => self.state = state,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => {
                self.state = State::Failed(Problem::NoConnection(String::new()));
            }
        }
        self.rx = None;
    }

    /// How far the newest version is on its way here. `None` for a copy that nothing of a
    /// release can take the place of.
    pub fn stage(&self) -> Option<Stage> {
        self.here.as_ref()?;
        Some(match &self.coming {
            Coming::No => Stage::Offered,
            Coming::Getting(fetch) => match fetch.step() {
                Step::Getting { done, of } => Stage::Getting {
                    done: *done,
                    of: *of,
                },
                // What comes after the last byte is taken by `follow`.
                _ => Stage::Asking,
            },
            Coming::Preparing(..) => Stage::Preparing,
            Coming::Ready(_) => Stage::Ready,
            Coming::NotFetched(why) => Stage::NotFetched(why.clone()),
            Coming::NotPlaced(why, file) => Stage::NotPlaced(why.clone(), file.clone()),
        })
    }

    /// Get the newest version and make it ready. One that is on its way goes on.
    pub fn get(&mut self) {
        let under_way = matches!(
            self.coming,
            Coming::Getting(_) | Coming::Preparing(..) | Coming::Ready(_)
        );
        let (Some((package, _)), Some(release), false) = (&self.here, self.newer(), under_way)
        else {
            return;
        };
        // What earlier tries left there.
        let _ = std::fs::remove_dir_all(&self.folder);
        let (ctx, folder, keys) = (self.ctx.clone(), self.folder.clone(), self.keys.clone());
        self.coming = Coming::Getting(Fetch::start(ctx, release, *package, folder, keys));
    }

    /// Give a download up: what is there of the package is thrown away.
    pub fn stop(&mut self) {
        if let Coming::Getting(fetch) = &self.coming {
            fetch.stop();
            self.coming = Coming::No;
        }
    }

    /// Show the package that is not put in place from here, for its owner to install it.
    pub fn show_package(&self) {
        if let Coming::NotPlaced(_, file) = &self.coming
            && let Err(e) = install::show(file)
        {
            eprintln!("warning: {} is not shown: {e}", file.display());
        }
    }

    /// The program leaves: a version that waits takes its place, and with `again` the program
    /// is started once more.
    pub fn leave(&mut self, again: bool) {
        if let Coming::Ready(waiting) = std::mem::take(&mut self.coming)
            && let Err(why) = waiting.take_place(again)
        {
            eprintln!("warning: the newer version is not in place: {why:?}");
        }
        if again
            && let Some((package, at)) = &self.here
            && let Err(e) = install::start_again(*package, at)
        {
            eprintln!("warning: the program is not started again: {e}");
        }
    }

    fn follow(&mut self) {
        let next = match &mut self.coming {
            Coming::Getting(fetch) => {
                fetch.poll();
                match (fetch.step().clone(), &self.here) {
                    (Step::Ready(file), Some(here)) => {
                        let (room, ctx) = (self.folder.clone(), self.ctx.clone());
                        make_ready(self.prepare, here.clone(), file, room, ctx)
                    }
                    (Step::Ready(_), None) => Coming::No,
                    (Step::Failed(why), _) => Coming::NotFetched(why),
                    (Step::Asking | Step::Getting { .. }, _) => return,
                }
            }
            Coming::Preparing(rx, file) => match rx.try_recv() {
                Ok(Ok(waiting)) => Coming::Ready(waiting),
                Ok(Err(why)) => Coming::NotPlaced(why, file.clone()),
                Err(mpsc::TryRecvError::Empty) => return,
                Err(mpsc::TryRecvError::Disconnected) => {
                    Coming::NotPlaced(Failed::Other(String::new()), file.clone())
                }
            },
            _ => return,
        };
        self.coming = next;
    }

    #[cfg(test)]
    pub fn use_server(&mut self, url: String) {
        self.url = url;
    }

    /// As if GitHub had told of these versions.
    #[cfg(test)]
    pub fn use_found(&mut self, list: Vec<Release>) {
        self.state = State::Found(list);
    }

    /// As a copy that came from a release would have it: where it is, who signs for it, where
    /// packages go and what makes them ready.
    #[cfg(test)]
    pub fn use_copy(
        &mut self,
        here: (Package, PathBuf),
        keys: Vec<[u8; 32]>,
        folder: PathBuf,
        prepare: Prepare,
    ) {
        (self.here, self.keys) = (Some(here), keys);
        (self.folder, self.prepare) = (folder, prepare);
    }
}

/// How long a part of a request may take.
struct Patience {
    /// All of it, from the name lookup to the last byte.
    whole: Option<Duration>,
    /// Until the answer begins.
    answer: Option<Duration>,
}

fn request(
    url: &str,
    accept: &str,
    wait: Patience,
) -> Result<ureq::http::Response<ureq::Body>, Problem> {
    use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
    let tls = TlsConfig::builder()
        .provider(TlsProvider::Rustls)
        .root_certs(RootCerts::PlatformVerifier)
        .unversioned_rustls_crypto_provider(Arc::new(rustls::crypto::aws_lc_rs::default_provider()))
        .build();
    ureq::get(url)
        .config()
        .tls_config(tls)
        // A redirect must not lead to an unprotected address either.
        .https_only(url.starts_with("https:"))
        .timeout_global(wait.whole)
        .timeout_recv_response(wait.answer)
        .build()
        .header("Accept", accept)
        .call()
        .map_err(problem)
}

fn problem(e: ureq::Error) -> Problem {
    match e {
        ureq::Error::StatusCode(403 | 429) => Problem::TooMany,
        ureq::Error::StatusCode(_) | ureq::Error::BodyExceedsLimit(_) => {
            Problem::BadAnswer(e.to_string())
        }
        e => Problem::NoConnection(e.to_string()),
    }
}

fn ask(url: &str) -> Result<String, Problem> {
    let wait = Patience {
        whole: Some(LIMIT),
        answer: None,
    };
    request(url, "application/vnd.github+json", wait)?
        .body_mut()
        .with_config()
        .limit(MAX_ANSWER)
        .read_to_string()
        .map_err(problem)
}

/// Releases in the answer that are newer than `current`, the newest first. Drafts and tags
/// that are not versions are passed over; trial versions are offered only to trial versions.
fn newer_than(current: &Version, answer: &str) -> Result<Vec<Release>, Problem> {
    #[derive(Deserialize)]
    struct Entry {
        tag_name: String,
        #[serde(default)]
        html_url: String,
        #[serde(default)]
        body: Option<String>,
        #[serde(default)]
        draft: bool,
        #[serde(default)]
        prerelease: bool,
        #[serde(default)]
        assets: Vec<Asset>,
    }
    #[derive(Deserialize)]
    struct Asset {
        name: String,
        #[serde(default)]
        browser_download_url: String,
        #[serde(default)]
        size: u64,
    }
    let list: Vec<Entry> =
        serde_json::from_str(answer).map_err(|e| Problem::BadAnswer(e.to_string()))?;
    let mut out: Vec<Release> = list
        .into_iter()
        .filter(|e| !e.draft)
        .filter_map(|e| {
            let tag = e.tag_name.strip_prefix('v').unwrap_or(&e.tag_name);
            let version = Version::parse(tag).ok()?;
            let trial = e.prerelease || !version.pre.is_empty();
            if version <= *current || (trial && current.pre.is_empty()) {
                return None;
            }
            let ours = e.html_url.starts_with(&format!("{PAGE}/"));
            // A file is asked for only where the project's releases are, whatever the answer says.
            let files = e.assets.into_iter().filter_map(|a| {
                let from_us = a
                    .browser_download_url
                    .starts_with(&format!("{PAGE}/download/"));
                from_us.then_some(File {
                    name: a.name,
                    url: a.browser_download_url,
                    size: a.size,
                })
            });
            Some(Release {
                version,
                notes: e.body.unwrap_or_default().chars().take(MAX_NOTES).collect(),
                page: if ours { e.html_url } else { PAGE.to_owned() },
                files: files.collect(),
            })
        })
        .collect();
    out.sort_by(|a, b| b.version.cmp(&a.version));
    Ok(out)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::io::{Read, Write};

    /// A server on this computer that gives one answer and counts nothing else.
    pub(crate) fn server(status: &str, body: &str) -> String {
        let l = std::net::TcpListener::bind("127.0.0.1:0").expect("port");
        let at = l.local_addr().expect("address");
        let answer = format!(
            "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        std::thread::spawn(move || {
            if let Ok((mut s, _)) = l.accept() {
                // The request ends with an empty line.
                let (mut got, mut buf) = (Vec::new(), [0u8; 1024]);
                while !got.windows(4).any(|w| w == b"\r\n\r\n") {
                    match s.read(&mut buf) {
                        Ok(n) if n > 0 => got.extend_from_slice(&buf[..n]),
                        _ => return,
                    }
                }
                let _ = s.write_all(answer.as_bytes());
            }
        });
        format!("http://{at}/releases")
    }

    fn v(s: &str) -> Version {
        Version::parse(s).expect("version")
    }

    fn versions(current: &str, answer: &str) -> Vec<String> {
        let list = newer_than(&v(current), answer).expect("list");
        list.iter().map(|r| r.version.to_string()).collect()
    }

    const LIST: &str = r#"[
        {"tag_name":"v0.2.0","body":"two"},
        {"tag_name":"v0.10.0","body":null},
        {"tag_name":"v0.11.0-beta.1","prerelease":true},
        {"tag_name":"v0.12.0","prerelease":true},
        {"tag_name":"v9.0.0","draft":true},
        {"tag_name":"nightly"},
        {"tag_name":"0.1.0"}
    ]"#;

    #[test]
    fn newer_versions_come_newest_first() {
        assert_eq!(versions("0.1.0", LIST), ["0.10.0", "0.2.0"]);
        assert_eq!(versions("0.0.0", LIST), ["0.10.0", "0.2.0", "0.1.0"]);
        assert!(versions("0.10.0", LIST).is_empty());
        assert!(versions("0.1.0", "[]").is_empty());
    }

    #[test]
    fn trial_versions_are_for_trial_versions() {
        let found = versions("0.11.0-alpha.1", LIST);
        assert_eq!(found, ["0.12.0", "0.11.0-beta.1"]);
    }

    #[test]
    fn links_lead_only_to_the_project() {
        let page = |url: &str| {
            let text = format!(r#"[{{"tag_name":"v1.0.0","html_url":"{url}"}}]"#);
            newer_than(&v("0.1.0"), &text).expect("list")[0]
                .page
                .clone()
        };
        let good = format!("{PAGE}/tag/v1.0.0");
        assert_eq!(page(&good), good);
        assert_eq!(page("https://example.com/releases/tag/v1.0.0"), PAGE);
        assert_eq!(page(&format!("{PAGE}.example.com/")), PAGE);
        assert_eq!(page("file:///C:/run.exe"), PAGE);
    }

    #[test]
    fn answers_and_failures_over_the_network() {
        assert_eq!(ask(&server("200 OK", LIST)).as_deref(), Ok(LIST));
        assert_eq!(ask(&server("403 Forbidden", "{}")), Err(Problem::TooMany));
        assert!(matches!(
            ask(&server("500 Oops", "")),
            Err(Problem::BadAnswer(_))
        ));
        // A port nobody listens on.
        let free = std::net::TcpListener::bind("127.0.0.1:0").expect("port");
        let url = format!("http://{}/", free.local_addr().expect("address"));
        drop(free);
        assert!(matches!(ask(&url), Err(Problem::NoConnection(_))));
        assert!(matches!(
            newer_than(&v("0.1.0"), "<html>"),
            Err(Problem::BadAnswer(_))
        ));
    }

    /// Whatever the answer says, a file is asked for only where the project's releases are.
    #[test]
    fn files_are_taken_only_from_the_releases_of_the_project() {
        let answer = format!(
            r#"[{{"tag_name":"v9.0.0","assets":[
                {{"name":"a.dmg","browser_download_url":"{PAGE}/download/v9.0.0/a.dmg","size":7}},
                {{"name":"b.dmg","browser_download_url":"https://example.com/b.dmg","size":8}},
                {{"name":"c.dmg","browser_download_url":"{PAGE}x/download/v9.0.0/c.dmg","size":9}},
                {{"name":"d.dmg"}}]}},
              {{"tag_name":"v9.1.0"}}]"#
        );
        let list = newer_than(&v("0.1.0"), &answer).expect("list");
        assert_eq!(list[0].files, []);
        let only = File {
            name: "a.dmg".into(),
            url: format!("{PAGE}/download/v9.0.0/a.dmg"),
            size: 7,
        };
        assert_eq!(list[1].files, [only]);
    }

    /// The real address: `cargo test -p mish-app real_releases -- --ignored`.
    #[test]
    #[ignore = "needs the internet"]
    fn real_releases_can_be_read() {
        let text = ask(RELEASES).expect("answer");
        newer_than(&current(), &text).expect("list");
    }
}
