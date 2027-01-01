// SPDX-License-Identifier: GPL-3.0-only
//! The render queue: compositions waiting to be written to files, rendered one after
//! another on a background thread with a GPU device of its own, so the window stays
//! responsive. Progress comes back frame by frame; a render can be stopped.

use crate::i18n::{tr, trf};
use crate::why::why;
use crate::worker::Worker;
use mish_core::{Id, Project};
use mish_export::{Broken, Export, ExportError, Kind, Report, Unfit, Unread, Warning, Wrote};
use mish_media::client::MediaClient;
use mish_media::proto::VideoCodec;
use std::error::Error;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};

/// What a queue item is written as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Preset(pub Kind);

const fn film(c: VideoCodec) -> Preset {
    Preset(Kind::Movie(c))
}

impl Preset {
    pub const H264: Preset = film(VideoCodec::H264);
    pub const PRORES_422_HQ: Preset = film(VideoCodec::ProRes422Hq);

    /// In groups: films to show, films to work with, pictures that move, a file for every frame,
    /// and sound.
    pub const GROUPS: [&'static [Preset]; 5] = [
        &[
            Preset::H264,
            film(VideoCodec::Hevc),
            film(VideoCodec::HevcTen),
            film(VideoCodec::Av1),
            film(VideoCodec::Vp9),
        ],
        &[
            film(VideoCodec::ProResProxy),
            film(VideoCodec::ProResLt),
            film(VideoCodec::ProRes422),
            film(VideoCodec::ProRes422Hq),
            film(VideoCodec::ProRes4444),
            film(VideoCodec::ProRes4444Xq),
            film(VideoCodec::DnxhrLb),
            film(VideoCodec::DnxhrSq),
            film(VideoCodec::DnxhrHq),
            film(VideoCodec::DnxhrHqx),
            film(VideoCodec::Dnxhr444),
        ],
        &[
            film(VideoCodec::Gif),
            film(VideoCodec::Apng),
            film(VideoCodec::Webp),
        ],
        &[
            Preset(Kind::Png8),
            Preset(Kind::Png16),
            Preset(Kind::Exr),
            Preset(Kind::ExrLayers),
        ],
        &[Preset(Kind::Wav)],
    ];

    pub fn label_key(self) -> &'static str {
        match self.0 {
            Kind::Movie(c) => match c {
                VideoCodec::H264 => "rq-preset-h264",
                VideoCodec::Hevc => "rq-preset-hevc",
                VideoCodec::HevcTen => "rq-preset-hevc10",
                VideoCodec::Av1 => "rq-preset-av1",
                VideoCodec::Vp9 => "rq-preset-vp9",
                VideoCodec::ProResProxy => "rq-preset-prores-proxy",
                VideoCodec::ProResLt => "rq-preset-prores-lt",
                VideoCodec::ProRes422 => "rq-preset-prores",
                VideoCodec::ProRes422Hq => "rq-preset-prores422",
                VideoCodec::ProRes4444 => "rq-preset-prores4444",
                VideoCodec::ProRes4444Xq => "rq-preset-prores4444xq",
                VideoCodec::DnxhrLb => "rq-preset-dnxhr-lb",
                VideoCodec::DnxhrSq => "rq-preset-dnxhr-sq",
                VideoCodec::DnxhrHq => "rq-preset-dnxhr-hq",
                VideoCodec::DnxhrHqx => "rq-preset-dnxhr-hqx",
                VideoCodec::Dnxhr444 => "rq-preset-dnxhr-444",
                VideoCodec::Gif => "rq-preset-gif",
                VideoCodec::Apng => "rq-preset-apng",
                VideoCodec::Webp => "rq-preset-webp",
            },
            Kind::Png8 => "rq-preset-png",
            Kind::Png16 => "rq-preset-png16",
            Kind::Exr => "rq-preset-exr",
            Kind::ExrLayers => "rq-preset-exr-layers",
            Kind::Wav => "rq-preset-wav",
        }
    }

    pub fn extension(self) -> &'static str {
        match self.0 {
            // Those that any file may have.
            Kind::Movie(c) => c.files().first().copied().unwrap_or("mp4"),
            Kind::Png8 | Kind::Png16 => "png",
            Kind::Exr | Kind::ExrLayers => "exr",
            Kind::Wav => "wav",
        }
    }

    /// The preset a file name suggests.
    pub fn for_path(path: &std::path::Path) -> Preset {
        let ext = path.extension().map(|e| e.to_string_lossy());
        match ext.map(|e| e.to_ascii_lowercase()).as_deref() {
            Some("mov") => Preset::PRORES_422_HQ,
            Some("webm") => film(VideoCodec::Vp9),
            Some("gif") => film(VideoCodec::Gif),
            Some("apng") => film(VideoCodec::Apng),
            Some("webp") => film(VideoCodec::Webp),
            Some("png") => Preset(Kind::Png8),
            Some("exr") => Preset(Kind::Exr),
            Some("wav") => Preset(Kind::Wav),
            _ => Preset::H264,
        }
    }
}

/// How it went is kept as it was reported, and said when it is shown: it follows the language
/// of the window.
#[derive(Clone, Debug)]
pub enum State {
    Queued,
    Rendering { done: i64, total: i64 },
    Done(Report),
    Failed(Failure),
    Stopped,
}

impl State {
    fn of(r: Result<Report, ExportError>) -> State {
        match r {
            Ok(r) => State::Done(r),
            Err(ExportError::Stopped) => State::Stopped,
            Err(e) => State::Failed(Failure::of(e)),
        }
    }

    pub fn is_queued(&self) -> bool {
        matches!(self, State::Queued)
    }
}

#[derive(Clone, Debug)]
pub enum Failure {
    /// The thread ended in the middle of it.
    Crashed,
    Error(Arc<dyn Error + Send + Sync>),
}

impl Failure {
    pub fn of(e: impl Error + Send + Sync + 'static) -> Failure {
        Failure::Error(Arc::new(e))
    }

    /// The reason, to be put after a colon.
    pub fn told(&self) -> String {
        match self {
            Failure::Crashed => tr("rq-crashed").to_owned(),
            Failure::Error(e) => why(&**e),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Item {
    pub id: u64,
    pub comp: Id,
    pub name: String,
    pub out: PathBuf,
    pub preset: Preset,
    /// Without the background of the composition. Only for formats with alpha.
    pub transparent: bool,
    /// Frames `[from, to)`.
    pub range: [i64; 2],
    pub state: State,
}

impl Item {
    pub fn set_preset(&mut self, preset: Preset) {
        self.preset = preset;
        self.transparent = preset.0.usually_transparent();
    }

    /// Why it cannot be rendered as it is set, if so.
    pub fn unfit(&self, project: &Project) -> Option<Unfit> {
        self.preset.0.unfit(project.comp(self.comp)?)
    }
}

enum Msg {
    Started(u64),
    Progress(u64, i64, i64),
    Finished(u64, State),
    Idle,
    /// What the encoders on this computer can write.
    Formats(Vec<VideoCodec>),
}

/// Says that the render thread is done, also when it panics.
struct Leaving {
    tx: Sender<Msg>,
    ctx: egui::Context,
}

impl Drop for Leaving {
    fn drop(&mut self) {
        let _ = self.tx.send(Msg::Idle);
        self.ctx.request_repaint();
    }
}

struct Running {
    stop: Arc<AtomicBool>,
    /// Waited for when this is dropped.
    _thread: Worker,
}

pub struct Queue {
    pub items: Vec<Item>,
    next: u64,
    worker: Option<Running>,
    /// Asked for with the first item. Nothing is left out before it is known.
    formats: Option<Vec<VideoCodec>>,
    asking: Option<Worker>,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    ctx: egui::Context,
}

impl Queue {
    pub fn new(ctx: egui::Context) -> Queue {
        let (tx, rx) = mpsc::channel();
        Queue {
            items: Vec::new(),
            next: 1,
            worker: None,
            formats: None,
            asking: None,
            tx,
            rx,
            ctx,
        }
    }

    pub fn add(&mut self, comp: Id, name: String, out: PathBuf, range: [i64; 2]) -> u64 {
        self.ask_formats();
        let id = self.next;
        self.next += 1;
        let preset = Preset::for_path(&out);
        self.items.push(Item {
            id,
            comp,
            name,
            out,
            preset,
            transparent: preset.0.usually_transparent(),
            range,
            state: State::Queued,
        });
        id
    }

    fn ask_formats(&mut self) {
        if self.asking.is_some() {
            return;
        }
        let (tx, ctx) = (self.tx.clone(), self.ctx.clone());
        self.asking = Worker::spawn("mish-formats", move || {
            // If it cannot be asked it cannot write either, and says so then.
            if let Ok(all) = MediaClient::for_writing().and_then(|mut c| c.formats()) {
                let _ = tx.send(Msg::Formats(all));
                ctx.request_repaint();
            }
        })
        .ok();
    }

    /// Whether this computer can write it. A copy of FFmpeg may lack an encoder.
    pub fn offers(&self, p: Preset) -> bool {
        match (p.0, &self.formats) {
            (Kind::Movie(c), Some(all)) => all.contains(&c),
            _ => true,
        }
    }

    pub fn rendering(&self) -> bool {
        self.worker.is_some()
    }

    /// Items that would be rendered now: queued, and able to be written as they are set.
    fn ready(&self, project: &Project) -> impl Iterator<Item = &Item> {
        self.items
            .iter()
            .filter(|i| i.state.is_queued() && i.unfit(project).is_none())
    }

    pub fn can_start(&self, project: &Project) -> bool {
        self.ready(project).next().is_some()
    }

    /// Render every item of `project` that is ready, in order.
    pub fn start(&mut self, project: &Project) {
        if self.worker.is_some() {
            return;
        }
        let jobs: Vec<Item> = self.ready(project).cloned().collect();
        if jobs.is_empty() {
            return;
        }
        let project = project.clone();
        let ids: Vec<u64> = jobs.iter().map(|j| j.id).collect();
        let started = self.launch(move |tx, ctx, flag| {
            let engine = mish_render::Engine::new(
                mish_gpu::AdapterChoice::Auto,
                Arc::new(mish_color::Ocio::new()),
            );
            let mut engine = match engine {
                Ok(e) => Some(e),
                Err(e) => {
                    let failed = State::Failed(Failure::of(e));
                    for j in &jobs {
                        let _ = tx.send(Msg::Finished(j.id, failed.clone()));
                    }
                    None
                }
            };
            for job in jobs {
                let Some(engine) = engine.as_mut() else { break };
                if flag.load(Ordering::Relaxed) {
                    let _ = tx.send(Msg::Finished(job.id, State::Stopped));
                    continue;
                }
                let _ = tx.send(Msg::Started(job.id));
                ctx.request_repaint();
                let x = Export {
                    kind: job.preset.0,
                    from: job.range[0],
                    to: job.range[1],
                    hardware: true,
                    audio: None,
                    transparent: Some(job.transparent),
                    allow_missing: false,
                };
                let mut progress = |done: i64, total: i64| {
                    let _ = tx.send(Msg::Progress(job.id, done, total));
                    ctx.request_repaint();
                    !flag.load(Ordering::Relaxed)
                };
                let out = if job.preset.0.is_sequence() {
                    numbered(&job.out)
                } else {
                    job.out.clone()
                };
                if let Some(dir) = out.parent() {
                    let _ = std::fs::create_dir_all(dir);
                }
                let r = mish_export::export(engine, &project, job.comp, &out, &x, &mut progress);
                let _ = tx.send(Msg::Finished(job.id, State::of(r)));
                ctx.request_repaint();
            }
        });
        if let Err(e) = started {
            let failed = State::Failed(Failure::of(e));
            for id in ids {
                self.set(id, failed.clone());
            }
        }
    }

    fn launch(
        &mut self,
        work: impl FnOnce(&Sender<Msg>, &egui::Context, &AtomicBool) + Send + 'static,
    ) -> std::io::Result<()> {
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let leaving = Leaving {
            tx: self.tx.clone(),
            ctx: self.ctx.clone(),
        };
        let thread = Worker::spawn("mish-render-queue", move || {
            // Dropped after everything the work owns, its device too: whoever hears the
            // news may exit.
            let leaving = leaving;
            work(&leaving.tx, &leaving.ctx, &flag);
        })?;
        self.worker = Some(Running {
            stop,
            _thread: thread,
        });
        Ok(())
    }

    pub fn stop(&self) {
        if let Some(w) = &self.worker {
            w.stop.store(true, Ordering::Relaxed);
        }
    }

    /// Take the worker's news.
    pub fn poll(&mut self) {
        for m in self.rx.try_iter().collect::<Vec<_>>() {
            match m {
                Msg::Started(id) => self.set(id, State::Rendering { done: 0, total: 0 }),
                Msg::Progress(id, done, total) => self.set(id, State::Rendering { done, total }),
                Msg::Finished(id, state) => self.set(id, state),
                Msg::Formats(all) => self.formats = Some(all),
                Msg::Idle => {
                    self.worker = None;
                    // Begun and never finished: the thread panicked.
                    for i in &mut self.items {
                        if matches!(i.state, State::Rendering { .. }) {
                            i.state = State::Failed(Failure::Crashed);
                        }
                    }
                }
            }
        }
    }

    fn set(&mut self, id: u64, s: State) {
        if let Some(i) = self.items.iter_mut().find(|i| i.id == id) {
            i.state = s;
        }
    }

    pub fn remove(&mut self, id: u64) {
        self.items
            .retain(|i| i.id != id || matches!(i.state, State::Rendering { .. }));
    }
}

impl Drop for Queue {
    fn drop(&mut self) {
        self.stop();
    }
}

/// What a render wrote and what went wrong on the way, in the language of the window.
pub fn told(r: &Report) -> String {
    let frames = |n: i64| trf("comp-frames", &[("n", n.into())]);
    let mut said = match &r.wrote {
        Wrote::Frames(n) => frames(*n),
        Wrote::Movie {
            frames: n,
            video,
            audio,
        } => {
            let with = match audio {
                Some(audio) => format!("{video} + {audio}"),
                None => video.clone(),
            };
            let names = [("frames", frames(*n).into()), ("with", with.into())];
            trf("rq-with", &names)
        }
        Wrote::Sound { seconds } => {
            let seconds = (seconds * 100.0).round() / 100.0;
            let time = format!("{seconds}{}", tr("unit-seconds"));
            trf("rq-sound", &[("time", time.into())])
        }
    };
    let mut broken = 0_i64;
    let mut warnings = Vec::new();
    for w in &r.warnings {
        match w {
            Warning::Without(files) => warnings.push(named("rq-without", files)),
            Warning::Expression(_) => broken += 1,
        }
    }
    if broken > 0 {
        warnings.push(trf("expression-problems", &[("n", broken.into())]));
    }
    for w in warnings {
        said = trf("rq-but", &[("what", said.into()), ("warning", w.into())]);
    }
    said
}

/// Which expressions did not work and why, one in a line: too much to be always there.
pub fn details(r: &Report) -> Vec<String> {
    const MOST: usize = 8;
    let broken = r.warnings.iter().filter_map(|w| match w {
        Warning::Expression(b) => Some(b),
        Warning::Without(_) => None,
    });
    let line = |b: &Broken| format!("{} ({}): {}", b.layer, b.comp, b.problem.message);
    let mut all: Vec<String> = broken.clone().take(MOST).map(line).collect();
    if broken.count() > MOST {
        all.push("…".into());
    }
    all
}

/// A message about footage, which goes by its names in the project.
pub fn named(key: &str, files: &[Unread]) -> String {
    let names: Vec<&str> = files.iter().map(|f| f.name.as_str()).collect();
    trf(key, &[("files", names.join(", ").into())])
}

/// An image sequence's file pattern: `name_#####.ext`.
fn numbered(out: &std::path::Path) -> PathBuf {
    if out.to_string_lossy().contains('#') {
        return out.to_path_buf();
    }
    let stem = out
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let ext = out
        .extension()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    out.with_file_name(format!("{stem}_#####.{ext}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wait(q: &mut Queue) {
        // NOTE: a panic prints where it came from, and to find that out took 16 s on a busy
        // Windows runner. This is only here so that a queue that hangs does not hang the test.
        let start = std::time::Instant::now();
        while q.rendering() && start.elapsed().as_secs() < 90 {
            std::thread::sleep(std::time::Duration::from_millis(2));
            q.poll();
        }
        assert!(!q.rendering(), "the queue is free again");
    }

    #[test]
    fn a_render_that_panics_fails_and_frees_the_queue() {
        let mut q = Queue::new(egui::Context::default());
        let a = q.add(Id(1), "a".into(), "a.mp4".into(), [0, 10]);
        q.add(Id(1), "b".into(), "b.mp4".into(), [0, 10]);
        q.launch(move |tx, _, _| {
            let _ = tx.send(Msg::Started(a));
            let _ = tx.send(Msg::Progress(a, 3, 10));
            panic!("a test of a render that panics");
        })
        .expect("thread");
        wait(&mut q);
        let State::Failed(why) = &q.items[0].state else {
            panic!("{:?}", q.items[0].state);
        };
        assert_eq!(why.told(), tr("rq-crashed"));
        assert!(q.items[1].state.is_queued(), "can be rendered next");
    }

    /// A render that was stopped did not fail.
    #[test]
    fn how_an_export_ended_is_told_from_its_error() {
        let wrote = Wrote::Frames(1);
        let report = Report {
            wrote,
            warnings: Vec::new(),
        };
        assert!(matches!(State::of(Ok(report)), State::Done(_)));
        assert!(matches!(
            State::of(Err(ExportError::Stopped)),
            State::Stopped
        ));
        let State::Failed(why) = State::of(Err(ExportError::NoComp)) else {
            panic!("it failed");
        };
        assert_eq!(why.told(), tr("why-no-comp"));
    }

    #[test]
    fn presets_follow_file_names() {
        assert_eq!(
            Preset::for_path(std::path::Path::new("a.mov")),
            Preset::PRORES_422_HQ
        );
        assert_eq!(
            Preset::for_path(std::path::Path::new("a.MP4")),
            Preset::H264
        );
        assert_eq!(
            Preset::for_path(std::path::Path::new("a.exr")),
            Preset(Kind::Exr)
        );
        let all = || Preset::GROUPS.into_iter().flatten().copied();
        // All that there is, each once and by a name of its own.
        for (name, kind) in mish_export::KINDS {
            assert_eq!(all().filter(|p| p.0 == kind).count(), 1, "{name}");
        }
        let names: std::collections::BTreeSet<_> = all().map(Preset::label_key).collect();
        assert_eq!(names.len(), all().count());
        for p in all() {
            let file = std::path::Path::new("a").with_extension(p.extension());
            assert_eq!(Preset::for_path(&file).extension(), p.extension(), "{p:?}");
        }
        assert_eq!(
            numbered(std::path::Path::new("/o/f.png")),
            PathBuf::from("/o/f_#####.png")
        );
    }
}
