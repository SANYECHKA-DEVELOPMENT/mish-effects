// SPDX-License-Identifier: GPL-3.0-only
//! Following points of a layer's picture, or what is inside a mask of it: which tracker is
//! worked with, and the thread that goes through the frames.
//!
//! The thread has a graphics device and a media helper of its own, as the time column has, so
//! the window does not wait. What it finds is shown as it comes and becomes one change of the
//! project at the end.

pub mod mask;
pub mod panel;
pub mod shape;
pub mod view;

use crate::i18n::{tr, trf};
use crate::profiler::{Bench, bench};
use crate::why::why;
use crate::worker::Worker;
use mish_anim::time::{is_active, layer_time};
use mish_anim::track::{Follow, Seen, Smooth, Steady};
use mish_core::drawing::Mask;
use mish_core::layer::{AutoOrient, BlendMode, LayerKind, props};
use mish_core::project::{Comp, ItemKind};
use mish_core::property::{PropNode, path};
use mish_core::track::{TrackPoint, TrackSample, Tracker};
use mish_core::value::BezierPath;
use mish_core::{Command, Id, Layer, LayerRef, Project, Property, Time, Value};
use mish_render::{CancelToken, Media, NoMedia, Output, RenderSettings, region_pixels};
use mish_track::{
    Area, CameraTracker, Lost, Motion, Picture, PointTracker, RegionTracker, ShapeTracker, Stand,
};
use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, Sender};

/// What the panel asks of the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    /// Follow the points of the tracker from the current frame.
    Track {
        back: bool,
        one: bool,
    },
    /// Find the shapes of a mask again on both sides of the current frame.
    Around,
    Stop,
    /// Make the keyframes.
    Apply,
}

/// What the track is for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Use {
    /// Another layer goes along.
    #[default]
    Follow,
    /// The film itself is held.
    Steady,
}

/// What is followed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Subject {
    #[default]
    Points,
    /// What is inside a mask, which goes along.
    Mask,
    /// All of the picture, for the movement of the camera.
    Film,
}

/// The same with the one that is meant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum One {
    Tracker(usize),
    Mask(Id),
    Film,
}

/// How a run ended before the last frame.
#[derive(Clone, Debug, PartialEq)]
pub enum End {
    /// Of the point by its number; a mask is one thing.
    Lost {
        frame: i64,
        point: usize,
        why: Lost,
    },
    Failed(String),
}

enum News {
    Step { run: u64, frame: i64, found: Found },
    End { run: u64, end: Option<End> },
}

enum Found {
    Points(Vec<TrackSample>),
    Path(BezierPath),
    /// At its layer time.
    Shape(Time, BezierPath),
    Seen(Seen),
}

enum Job {
    Points {
        areas: Vec<Area>,
        /// Where the points are in the first frame.
        places: Vec<[f64; 2]>,
    },
    Mask {
        path: BezierPath,
        motion: Motion,
        reach: f64,
    },
    Shape {
        parts: Vec<shape::Part>,
        reach: f64,
    },
    Film,
}

struct Question {
    run: u64,
    project: Project,
    comp: Id,
    size: [u32; 2],
    job: Job,
    frames: Vec<i64>,
    /// Layer times of these.
    times: Vec<Time>,
    cancel: CancelToken,
}

struct Thread {
    questions: Option<Sender<Box<Question>>>,
    news: Receiver<News>,
    _worker: Worker,
}

impl Drop for Thread {
    fn drop(&mut self) {
        // Ends the thread, for which the worker waits.
        self.questions = None;
    }
}

enum Moving {
    Points {
        index: usize,
        /// The tracker as it was, to put the result in the place of.
        before: Tracker,
        now: Tracker,
    },
    Mask(Box<mask::Moving>),
    Film(Film),
}

/// How the camera moved in the film of a layer.
struct Film {
    /// What was looked at.
    project: Project,
    seen: Vec<Seen>,
}

/// Properties by their paths.
pub type Made = Vec<(Vec<String>, Property)>;

/// What a film was given to be smooth, and what it had before.
pub struct Smoothed {
    pub before: Made,
    pub made: Made,
}

/// Points or a mask on their way.
struct Run {
    number: u64,
    at: LayerRef,
    what: Moving,
    apart: Time,
    /// Layer times of the frames, in the order they are gone through.
    times: Vec<Time>,
    /// Frames done and all of them.
    done: [usize; 2],
    cancel: CancelToken,
}

pub struct Trackers {
    pub subject: Subject,
    pub way: mask::Way,
    pub smooth: Smooth,
    /// So that the numbers can be changed without looking at the film again.
    films: HashMap<LayerRef, Film>,
    /// So that this is not smoothed once more, but anew.
    pub smoothed: HashMap<LayerRef, Smoothed>,
    /// Which mask is worked with, for each layer.
    masks: HashMap<LayerRef, Id>,
    pub what_for: Use,
    pub steady: Steady,
    pub follow: Follow,
    /// The layer that is to follow; a new null without one.
    pub onto: Option<Id>,
    /// Which of its trackers is worked with, for each layer.
    chosen: HashMap<LayerRef, usize>,
    /// The layer last worked with in each composition: it stays in the panel while the layer
    /// that is to follow is selected.
    last: HashMap<Id, Id>,
    selected: Option<Id>,
    /// Where and why the last run ended early.
    ended: Option<(LayerRef, One, End)>,
    run: Option<Run>,
    runs: u64,
    thread: Option<Thread>,
    /// When the panel was last on screen: the boxes in the picture are there with it.
    drawn: u64,
}

impl Default for Trackers {
    fn default() -> Trackers {
        Trackers {
            subject: Subject::Points,
            way: mask::Way::default(),
            smooth: Smooth {
                still: false,
                seconds: 1.0,
                rotation: true,
                scale: true,
                fill: true,
                most: 1.3,
            },
            films: HashMap::new(),
            smoothed: HashMap::new(),
            masks: HashMap::new(),
            what_for: Use::Follow,
            steady: Steady {
                across: true,
                down: true,
                rotation: false,
                scale: false,
                middle: true,
                fill: true,
            },
            follow: Follow {
                position: true,
                rotation: true,
                scale: true,
            },
            onto: None,
            chosen: HashMap::new(),
            last: HashMap::new(),
            selected: None,
            ended: None,
            run: None,
            runs: 0,
            thread: None,
            drawn: 0,
        }
    }
}

/// What came since the last look.
#[derive(Default)]
pub struct Came {
    /// The frame to show.
    pub frame: Option<(Id, i64)>,
    pub change: Option<Command>,
    /// How the camera moved in this film is known now.
    pub film: Option<LayerRef>,
    /// The tracker was changed meanwhile, so that what was found has no place.
    pub void: bool,
}

/// Points can be followed in what comes from outside: films and other compositions.
pub fn can_track(p: &Project, l: &Layer) -> bool {
    let kind = matches!(l.kind, LayerKind::Footage { .. } | LayerKind::Comp { .. });
    kind && crate::timeline::has_picture(p, l) && size(p, l).is_some()
}

/// The size of a layer's picture in its own pixels.
pub fn size(p: &Project, l: &Layer) -> Option<[f64; 2]> {
    // As wide as it is drawn in a composition with its own shape of pixels.
    let own = match &l.kind {
        LayerKind::Footage { item } => match &p.items.get(item)?.kind {
            ItemKind::Footage(f) => f.meta.as_ref().map(|m| [m.width, m.height])?,
            _ => return None,
        },
        LayerKind::Comp { item } => {
            let s = &p.comp(*item)?.settings;
            [s.width, s.height]
        }
        _ => return None,
    };
    (own[0] > 0 && own[1] > 0).then(|| own.map(f64::from))
}

/// The size of a layer's picture as it lies in a composition.
pub fn size_in(p: &Project, comp: &Comp, l: &Layer) -> Option<[f64; 2]> {
    let wide = mish_anim::nesting::stretch_in(p, l, &comp.settings);
    size(p, l).map(|s| [s[0] * wide, s[1]])
}

/// A project in which the composition is nothing but the picture of one layer, untouched, and as
/// large as that; with its size.
fn alone(p: &Project, comp_id: Id, layer: Id) -> Option<(Project, [u32; 2])> {
    let mut p = p.clone();
    let c = p.comp(comp_id)?;
    let l = c.layers.get(&layer)?;
    let most = f64::from(mish_core::project::MAX_COMP_SIDE);
    let size = size_in(&p, c, l)?.map(|v| v.ceil().clamp(1.0, most) as u32);
    let mut l = l.clone();
    // Without all that is done to it. Its time stays: time remapping is not among the transform.
    let plain = Layer::new("", l.kind.clone(), l.in_point, l.out_point);
    for group in [props::MASKS, props::EFFECTS] {
        l.props.0.remove(group);
    }
    if let Some(PropNode::Group(t)) = plain.props.0.get(props::TRANSFORM) {
        let t = PropNode::Group(t.clone());
        l.props.0.insert(props::TRANSFORM.into(), t);
    }
    l.masks.clear();
    l.effects.clear();
    (l.position_separated, l.auto_orient) = (false, AutoOrient::Off);
    (l.parent, l.track_matte) = (None, None);
    (l.blend_mode, l.preserve_transparency) = (BlendMode::Normal, false);
    l.switches = mish_core::layer::Switches::default();
    let mut c: Comp = c.clone();
    c.layers = [(layer, l)].into_iter().collect();
    c.order = [layer].into_iter().collect();
    (c.settings.width, c.settings.height) = (size[0], size[1]);
    c.settings.background = [0.0; 3];
    let item = p.items.get_mut(&comp_id)?;
    item.kind = ItemKind::Comp(c);
    Some((p, size))
}

impl Trackers {
    /// The panel is drawn in this pass.
    fn seen(&mut self, ctx: &egui::Context) {
        let now = ctx.cumulative_pass_nr();
        if now > self.drawn + 1 {
            // The picture was perhaps drawn before the panel.
            ctx.request_repaint();
        }
        self.drawn = now;
    }

    pub fn is_shown(&self, ctx: &egui::Context) -> bool {
        ctx.cumulative_pass_nr() <= self.drawn + 1
    }

    /// The layer whose trackers are worked with: the selected one, or else the last one. A
    /// layer that is selected after it is the one to follow.
    pub fn layer(&mut self, p: &Project, comp_id: Id, selected: Option<Id>) -> Option<Id> {
        let comp = p.comp(comp_id)?;
        if let Some(run) = self.run.as_ref().filter(|r| r.at.comp == comp_id) {
            return Some(run.at.layer);
        }
        let can = |id: &Id| comp.layers.get(id).is_some_and(|l| can_track(p, l));
        let last = self.last.get(&comp_id).copied().filter(can);
        if selected != self.selected {
            self.selected = selected;
            // With its trackers one goes on, whatever else is selected.
            let keep = last.filter(|l| !comp.layers[l].trackers.is_empty());
            match (selected, keep) {
                (Some(s), Some(l))
                    if s != l
                        && comp.layers.get(&s).is_some_and(|s| s.trackers.is_empty())
                        && !can(&s) =>
                {
                    self.onto = Some(s);
                    return last;
                }
                _ => {}
            }
        }
        let now = selected.filter(can).or(last)?;
        self.last.insert(comp_id, now);
        Some(now)
    }

    /// The tracker of a layer that is worked with, as it is now.
    pub fn current(&self, at: LayerRef, l: &Layer) -> Option<(usize, Tracker)> {
        if let Some(r) = self.run.as_ref().filter(|r| r.at == at)
            && let Moving::Points { index, now, .. } = &r.what
        {
            return Some((*index, now.clone()));
        }
        let last = l.trackers.len().checked_sub(1)?;
        let i = self.chosen.get(&at).copied().unwrap_or(last).min(last);
        Some((i, l.trackers.get(i)?.clone()))
    }

    /// The mask that is on its way.
    fn moving(&self, at: LayerRef) -> Option<&mask::Moving> {
        let r = self.run.as_ref().filter(|r| r.at == at)?;
        match &r.what {
            Moving::Mask(m) => Some(m),
            _ => None,
        }
    }

    pub fn choose(&mut self, at: LayerRef, index: usize) {
        self.chosen.insert(at, index);
        self.ended = None;
    }

    pub fn is_running(&self) -> bool {
        self.run.is_some()
    }

    /// Frames done and all of them.
    pub fn progress(&self) -> Option<[usize; 2]> {
        self.run.as_ref().map(|r| r.done)
    }

    /// Why it ended early, if that was this one.
    pub fn ended(&self, at: LayerRef, one: One) -> Option<&End> {
        let e = self.ended.as_ref();
        e.filter(|(a, o, _)| (*a, *o) == (at, one)).map(|e| &e.2)
    }

    /// Follow the points or the mask that is worked with, from `frame` on.
    pub fn start(
        &mut self,
        ctx: &egui::Context,
        p: &Project,
        at: LayerRef,
        frame: i64,
        back: bool,
        one: bool,
    ) {
        if self.run.is_some() {
            return;
        }
        self.ended = None;
        let Some(comp) = p.comp(at.comp) else { return };
        let Some(l) = comp.layers.get(&at.layer).filter(|l| !l.switches.lock) else {
            return;
        };
        let Some((project, size)) = alone(p, at.comp, at.layer) else {
            return;
        };
        let rate = comp.settings.frame_rate;
        let shown = |f: &i64| is_active(l, rate.frame_to_time(*f));
        let mut frames: Vec<i64> = if back {
            (0..=frame).rev().take_while(shown).collect()
        } else {
            (frame..comp.settings.duration_frames())
                .take_while(shown)
                .collect()
        };
        if self.subject == Subject::Film {
            // The whole film, wherever one is.
            let all = 0..comp.settings.duration_frames();
            frames = all.filter(shown).collect();
        } else if one {
            frames.truncate(2);
        }
        if frames.len() < 2 {
            return;
        }
        let times: Vec<Time> = frames
            .iter()
            .map(|f| layer_time(l, rate.frame_to_time(*f)))
            .collect();
        let apart = Time(((times[1].0 - times[0].0).abs() / 2).max(1));
        if self.subject == Subject::Mask && self.way.change == mask::Change::Shape {
            let reach = shape::Reach::On { back, one };
            self.find_shapes(ctx, p, at, frame, reach);
            return;
        }
        let Some((one, what, job)) = (match self.subject {
            Subject::Points => self.points_from(at, l, size, times[0], apart),
            Subject::Mask => self.mask_from(at, l, size, times[0]),
            Subject::Film => {
                let film = Film {
                    project: project.clone(),
                    seen: Vec::with_capacity(frames.len()),
                };
                Some((One::Film, Moving::Film(film), Job::Film))
            }
        }) else {
            return;
        };
        self.runs += 1;
        let first = usize::from(self.subject != Subject::Film);
        let steps = frames.len() - first;
        let cancel = CancelToken::new();
        let question = Question {
            run: self.runs,
            project,
            comp: at.comp,
            size,
            job,
            frames,
            times: times.clone(),
            cancel: cancel.clone(),
        };
        let run = Run {
            number: self.runs,
            at,
            what,
            apart,
            times,
            done: [0, steps],
            cancel,
        };
        self.send(ctx, one, question, run);
    }

    /// The shapes of the mask that is worked with, from the current frame on or around it.
    pub fn find_shapes(
        &mut self,
        ctx: &egui::Context,
        p: &Project,
        at: LayerRef,
        frame: i64,
        reach: shape::Reach,
    ) {
        if self.run.is_some() {
            return;
        }
        self.ended = None;
        let Some(comp) = p.comp(at.comp) else { return };
        let Some(l) = comp.layers.get(&at.layer).filter(|l| !l.switches.lock) else {
            return;
        };
        let m = self.mask(at, l).filter(|m| mask::refused(l, m).is_none());
        let (Some(m), Some((project, size))) = (m, alone(p, at.comp, at.layer)) else {
            return;
        };
        let rate = comp.settings.frame_rate;
        let all: Vec<(i64, Time)> = (0..comp.settings.duration_frames())
            .filter(|f| is_active(l, rate.frame_to_time(*f)))
            .map(|f| (f, layer_time(l, rate.frame_to_time(f))))
            .collect();
        let Some(here) = all.iter().position(|(f, _)| *f == frame) else {
            return;
        };
        let t = all[here].1;
        let next = layer_time(l, rate.frame_to_time(frame + 1));
        let apart = Time(((next.0 - t.0).abs() / 2).max(1));
        let Some(mut moving) = mask::Moving::shape(l, m.id, t) else {
            return;
        };
        // One goes on from here because it is right here.
        if reach == shape::Reach::Around || !shape::is_set(&moving.now, t, apart) {
            shape::hold(&mut moving.now, t, apart);
        }
        let parts = shape::parts(&moving.now, &all, here, reach, apart);
        let steps: usize = parts.iter().map(shape::Part::steps).sum();
        if steps == 0 {
            return;
        }
        self.runs += 1;
        let cancel = CancelToken::new();
        let question = Question {
            run: self.runs,
            project,
            comp: at.comp,
            size,
            job: Job::Shape {
                parts,
                reach: self.way.reach_in(size.map(f64::from)),
            },
            frames: Vec::new(),
            times: Vec::new(),
            cancel: cancel.clone(),
        };
        let run = Run {
            number: self.runs,
            at,
            what: Moving::Mask(Box::new(moving)),
            apart,
            times: Vec::new(),
            done: [0, steps],
            cancel,
        };
        let one = One::Mask(m.id);
        self.send(ctx, one, question, run);
    }

    /// Give the thread something to do.
    fn send(&mut self, ctx: &egui::Context, one: One, question: Question, run: Run) {
        let thread = self.thread.get_or_insert_with(|| {
            let (questions, rx) = mpsc::channel();
            let (tx, news) = mpsc::channel();
            let ctx = ctx.clone();
            let worker = Worker::spawn("mish-tracker", move || work(&rx, &tx, &ctx));
            Thread {
                questions: worker.is_ok().then_some(questions),
                news,
                _worker: worker.unwrap_or_default(),
            }
        });
        let sent = thread.questions.as_ref();
        if !sent.is_some_and(|q| q.send(Box::new(question)).is_ok()) {
            self.thread = None;
            let end = End::Failed(tr("viewer-stopped").to_owned());
            self.ended = Some((run.at, one, end));
            return;
        }
        self.run = Some(run);
    }

    /// The tracker that is worked with, with its points among the samples at `t`.
    fn points_from(
        &self,
        at: LayerRef,
        l: &Layer,
        size: [u32; 2],
        t: Time,
        apart: Time,
    ) -> Option<(One, Moving, Job)> {
        let (index, before) = self.current(at, l)?;
        let mut now = before.clone();
        let (mut places, mut areas) = (Vec::new(), Vec::new());
        for p in now.points.iter_mut() {
            let here = p.at(t).unwrap_or(size.map(|v| f64::from(v) / 2.0));
            let near = |s: &TrackSample| (s.time.0 - t.0).abs() < apart.0;
            if !p.samples.iter().any(near) {
                p.put(sure(t, here), apart);
            }
            places.push(here);
            areas.push(Area {
                feature: p.feature,
                reach: p.reach,
            });
        }
        let what = Moving::Points { index, before, now };
        Some((One::Tracker(index), what, Job::Points { areas, places }))
    }

    fn mask_from(
        &self,
        at: LayerRef,
        l: &Layer,
        size: [u32; 2],
        t: Time,
    ) -> Option<(One, Moving, Job)> {
        let m = self.mask(at, l).filter(|m| mask::refused(l, m).is_none())?;
        let (moving, path) = mask::Moving::new(l, m.id, t)?;
        let mask::Change::Whole(motion) = self.way.change else {
            return None;
        };
        let job = Job::Mask {
            path,
            motion,
            reach: self.way.reach_in(size.map(f64::from)),
        };
        Some((One::Mask(m.id), Moving::Mask(Box::new(moving)), job))
    }

    /// How the camera moved, if that is known of the film as it is now.
    pub fn film(&self, p: &Project, at: LayerRef) -> Option<&[Seen]> {
        let film = self.films.get(&at)?;
        let (now, _) = alone(p, at.comp, at.layer)?;
        (now.items == film.project.items && now.settings == film.project.settings)
            .then_some(&film.seen)
    }

    /// What was found until now is kept.
    pub fn stop(&self) {
        if let Some(r) = &self.run {
            r.cancel.cancel();
        }
    }

    /// Another project is open.
    pub fn reset(&mut self) {
        self.stop();
        *self = Trackers {
            subject: self.subject,
            way: self.way,
            smooth: self.smooth,
            follow: self.follow,
            what_for: self.what_for,
            steady: self.steady,
            ..Trackers::default()
        };
    }

    pub fn poll(&mut self, p: Option<&Project>) -> Came {
        let mut came = Came::default();
        let news: Vec<News> = match &self.thread {
            Some(t) => t.news.try_iter().collect(),
            None => return came,
        };
        for n in news {
            let Some(r) = &mut self.run else { break };
            match n {
                News::Step { run, frame, found } if run == r.number => {
                    r.done[0] += 1;
                    let time = r.times.get(r.done[0]).copied();
                    match (&mut r.what, found) {
                        (Moving::Points { now, .. }, Found::Points(found)) => {
                            for (p, s) in now.points.iter_mut().zip(found) {
                                p.put(s, r.apart);
                            }
                        }
                        (Moving::Mask(m), Found::Path(path)) => {
                            m.put(time.unwrap_or(m.last), path, r.apart);
                        }
                        (Moving::Mask(m), Found::Shape(time, path)) => {
                            shape::put(&mut m.now, time, path, r.apart);
                        }
                        (Moving::Film(f), Found::Seen(s)) => {
                            // The film is not gone through before one's eyes.
                            f.seen.push(s);
                            continue;
                        }
                        _ => {}
                    }
                    came.frame = Some((r.at.comp, frame));
                }
                News::End { run, end } if run == r.number => {
                    let Some(r) = self.run.take() else { break };
                    // There the point is to be put back in its place.
                    if let Some(End::Lost { frame, .. }) = &end {
                        came.frame = Some((r.at.comp, *frame));
                    }
                    let one = match &r.what {
                        Moving::Points { index, .. } => One::Tracker(*index),
                        Moving::Mask(m) => One::Mask(m.mask),
                        Moving::Film(_) => One::Film,
                    };
                    self.ended = end.map(|e| (r.at, one, e));
                    if r.done[0] == 0 {
                        continue;
                    }
                    if let Moving::Film(f) = r.what {
                        // A part of it is of no use.
                        if self.ended.is_none() && f.seen.len() == r.times.len() {
                            self.films.insert(r.at, f);
                            came.film = Some(r.at);
                        }
                        continue;
                    }
                    let l = p
                        .and_then(|p| p.comp(r.at.comp))
                        .and_then(|c| c.layers.get(&r.at.layer));
                    came.change = l.and_then(|l| in_place(r.at, l, r.what));
                    came.void = came.change.is_none();
                }
                _ => {}
            }
        }
        came
    }
}

/// What was found as a change of the layer, if what it is for is still as it was.
fn in_place(at: LayerRef, l: &Layer, what: Moving) -> Option<Command> {
    match what {
        Moving::Points { index, before, now } => {
            (l.trackers.get(index) == Some(&before)).then(|| replaced(at, l, index, now))
        }
        Moving::Mask(m) => {
            let path = Mask::prop(m.mask, props::PATH);
            (l.props.get(&path) == Some(&m.before)).then(|| Command::Batch {
                label: "cmd-track-mask".into(),
                commands: vec![Command::SetProperty {
                    at,
                    path,
                    prop: m.now,
                }],
            })
        }
        Moving::Film(_) => None,
    }
}

/// A sample put there by hand.
pub fn sure(time: Time, at: [f64; 2]) -> TrackSample {
    TrackSample {
        time,
        at,
        confidence: 1.0,
    }
}

/// The command that puts a tracker in the place of one of a layer.
pub fn replaced(at: LayerRef, l: &Layer, index: usize, t: Tracker) -> Command {
    let mut trackers: Vec<Tracker> = l.trackers.iter().cloned().collect();
    match trackers.get_mut(index) {
        Some(old) => *old = t,
        None => trackers.push(t),
    }
    Command::SetTrackers { at, trackers }
}

/// A tracker of as many points for a picture of this size, side by side in its middle.
pub fn fresh(l: &Layer, size: [f64; 2], points: usize, tau: Time) -> Tracker {
    let name = (1i64..)
        .map(|n| trf("tracker-default-name", &[("n", n.into())]))
        .find(|n| l.trackers.iter().all(|t| t.name != *n));
    // About the same part of every picture.
    let feature = (size[0].min(size[1]) / 60.0).clamp(8.0, 40.0).round();
    let of = |i: usize| {
        let x = (i + 1) as f64 / (points + 1) as f64;
        let mut p = TrackPoint::new(tau, [size[0] * x, size[1] / 2.0]);
        p.feature = [feature; 2];
        // A camera that is turned quickly moves the picture that far from frame to frame.
        p.reach = [feature * 4.0; 2];
        p
    };
    Tracker {
        name: name.unwrap_or_default(),
        points: (0..points).map(of).collect(),
    }
}

/// A null at a place of the composition, for its whole length.
pub fn null(name: String, comp: &Comp, at: [f64; 2]) -> Layer {
    let mut l = Layer::new(name, LayerKind::Null, Time::ZERO, comp.settings.duration);
    let position = Property::spatial(Value::Vec3([at[0], at[1], 0.0]));
    l.props
        .insert(&path(&[props::TRANSFORM, props::POSITION]), position);
    l
}

fn work(rx: &Receiver<Box<Question>>, tx: &Sender<News>, ctx: &egui::Context) {
    let mut tools: Option<Bench> = None;
    while let Ok(q) = rx.recv() {
        let run = q.run;
        let tell = |n: News| {
            let _ = tx.send(n);
            ctx.request_repaint();
        };
        let ready = match tools.take() {
            Some(b) => Ok(b),
            None => bench(),
        };
        let end = match ready {
            Ok(b) => {
                let b = tools.insert(b);
                let end = track(b, &q, |frame, found| tell(News::Step { run, frame, found }));
                b.engine.clear_cache();
                b.engine.drop_spares();
                end.err()
            }
            Err(e) => Some(End::Failed(e)),
        };
        // Stopping is no accident.
        let end = end.filter(|_| !q.cancel.is_cancelled());
        tell(News::End { run, end });
    }
}

/// Goes through the frames.
fn track(b: &mut Bench, q: &Question, found: impl FnMut(i64, Found)) -> Result<(), End> {
    if let Some(m) = &b.media {
        m.sync(&q.project);
    }
    match &q.job {
        Job::Points { areas, places } => track_points(b, q, areas, places.clone(), found),
        Job::Mask {
            path,
            motion,
            reach,
        } => track_mask(b, q, path, *motion, *reach, found),
        Job::Shape { parts, reach } => track_shape(b, q, parts, *reach, found),
        Job::Film => track_film(b, q, found),
    }
}

fn track_points(
    b: &mut Bench,
    q: &Question,
    areas: &[Area],
    mut places: Vec<[f64; 2]>,
    mut found: impl FnMut(i64, Found),
) -> Result<(), End> {
    let mut points: Vec<PointTracker> = Vec::new();
    for (i, (frame, time)) in q.frames.iter().zip(&q.times).enumerate() {
        if q.cancel.is_cancelled() {
            return Ok(());
        }
        let mut all = [[f64::INFINITY; 2], [f64::NEG_INFINITY; 2]];
        for (p, a) in places.iter().zip(areas) {
            let far = a.window();
            for i in 0..2 {
                all[0][i] = all[0][i].min(p[i] - far[i]);
                all[1][i] = all[1][i].max(p[i] + far[i]);
            }
        }
        let picture = picture(b, q, *frame, all, 1)?;
        let lost = |point, why| End::Lost {
            frame: *frame,
            point,
            why,
        };
        if i == 0 {
            for (n, (at, area)) in places.iter().zip(areas).enumerate() {
                points.push(PointTracker::new(&picture, *at, *area).map_err(|e| lost(n, e))?);
            }
            continue;
        }
        let mut samples = Vec::with_capacity(points.len());
        for (n, p) in points.iter_mut().enumerate() {
            let f = p.next(&picture).map_err(|e| lost(n, e))?;
            places[n] = f.at;
            samples.push(TrackSample {
                time: *time,
                at: f.at,
                confidence: f.confidence.clamp(0.0, 1.0),
            });
        }
        found(*frame, Found::Points(samples));
    }
    Ok(())
}

fn track_mask(
    b: &mut Bench,
    q: &Question,
    path: &BezierPath,
    motion: Motion,
    reach: f64,
    mut found: impl FnMut(i64, Found),
) -> Result<(), End> {
    let outline = mask::outline(path);
    let mut region: Option<RegionTracker> = None;
    for frame in &q.frames {
        if q.cancel.is_cancelled() {
            return Ok(());
        }
        let lost = |why| End::Lost {
            frame: *frame,
            point: 0,
            why,
        };
        match &mut region {
            None => {
                let p = picture(b, q, *frame, RegionTracker::window(&outline, reach), 1)?;
                let new = RegionTracker::new(&p, &outline, motion, reach);
                region = Some(new.map_err(lost)?);
            }
            Some(r) => {
                let p = picture(b, q, *frame, r.next_window(), 1)?;
                let (warp, _) = r.next(&p).map_err(lost)?;
                found(*frame, Found::Path(mask::carried(path, &warp)));
            }
        }
    }
    Ok(())
}

fn track_shape(
    b: &mut Bench,
    q: &Question,
    parts: &[shape::Part],
    reach: f64,
    mut found: impl FnMut(i64, Found),
) -> Result<(), End> {
    for part in parts {
        let n = part.frames.len();
        // From one end; the shape at the other one is known, if there is one.
        let there: Vec<usize> = (0..if part.to.is_some() { n - 1 } else { n }).collect();
        let mut one = vec![None; n];
        let lost = follow_shape(b, q, part, &part.from, &there, reach, |i, path| {
            found(part.frames[i], Found::Shape(part.times[i], path.clone()));
            one[i] = Some(path);
        })?;
        let Some(to) = &part.to else {
            match lost {
                Some(e) => return Err(e),
                None => continue,
            }
        };
        let back: Vec<usize> = (1..n).rev().collect();
        // The frame that was reached from there.
        let mut reached = n - 1;
        follow_shape(b, q, part, to, &back, reach, |i, path| {
            reached = i;
            let way = i as f64 / (n - 1) as f64;
            let path = match &one[i] {
                Some(first) => shape::mixed(first, &path, way),
                None => path,
            };
            found(part.frames[i], Found::Shape(part.times[i], path));
        })?;
        // What neither side reached is what is to be shown.
        if let Some(e) = lost
            && one[1..reached].iter().any(Option::is_none)
        {
            return Err(e);
        }
    }
    Ok(())
}

/// Follow a shape through some frames of a part, the first of which is where it is known. Where
/// it was lost, if it was.
fn follow_shape(
    b: &mut Bench,
    q: &Question,
    part: &shape::Part,
    from: &BezierPath,
    way: &[usize],
    reach: f64,
    mut found: impl FnMut(usize, BezierPath),
) -> Result<Option<End>, End> {
    let line = shape::line(from);
    let mut tracker: Option<ShapeTracker> = None;
    for i in way {
        if q.cancel.is_cancelled() {
            return Ok(None);
        }
        let frame = part.frames[*i];
        let lost = |why| End::Lost {
            frame,
            point: 0,
            why,
        };
        let window = match &tracker {
            None => ShapeTracker::window(&line, reach),
            Some(t) => t.next_window(),
        };
        let p = picture(b, q, frame, window, 1)?;
        match &mut tracker {
            None => match ShapeTracker::new(p, &line, reach) {
                Ok(t) => tracker = Some(t),
                Err(e) => return Ok(Some(lost(e))),
            },
            Some(t) => match t.next(p) {
                Ok((line, _)) => found(*i, shape::laid(from, &line)),
                Err(e) => return Ok(Some(lost(e))),
            },
        }
    }
    Ok(None)
}

/// The longer side of the pictures in which the camera is followed. All of them is looked at,
/// which is exact enough at this size.
const ENOUGH: u32 = 700;

fn track_film(b: &mut Bench, q: &Question, mut found: impl FnMut(i64, Found)) -> Result<(), End> {
    let mut camera = CameraTracker::new();
    let smaller = q.size[0].max(q.size[1]).div_ceil(ENOUGH).max(1);
    let all = [[0.0; 2], q.size.map(f64::from)];
    for (frame, time) in q.frames.iter().zip(&q.times) {
        if q.cancel.is_cancelled() {
            return Ok(());
        }
        let stand = camera.next(picture(b, q, *frame, all, smaller)?);
        let s = stand.unwrap_or(Stand::STILL);
        let seen = Seen {
            time: *time,
            turn: s.turn,
            shift: s.shift.map(|v| v * f64::from(smaller)),
            cut: stand.is_none(),
        };
        found(*frame, Found::Seen(seen));
    }
    Ok(())
}

/// The part of a frame between two corners, so many times smaller.
fn picture(
    b: &mut Bench,
    q: &Question,
    frame: i64,
    [from, to]: [[f64; 2]; 2],
    smaller: u32,
) -> Result<Picture, End> {
    let edge = |v: f64, i: usize| v.clamp(0.0, f64::from(q.size[i])) as u32;
    let (x, y) = (edge(from[0].floor(), 0), edge(from[1].floor(), 1));
    let (right, low) = (edge(to[0].ceil(), 0), edge(to[1].ceil(), 1));
    let settings = RenderSettings {
        motion_blur: false,
        downsample: smaller,
        region: Some([x, y, right.saturating_sub(x), low.saturating_sub(y)]),
        ..RenderSettings::default()
    };
    let failed = |e: &(dyn std::error::Error + 'static)| End::Failed(why(e));
    let media: &dyn Media = match &b.media {
        Some(m) => m,
        None => &NoMedia,
    };
    let rate = q.project.comp(q.comp).map(|c| c.settings.frame_rate);
    let t = rate.map_or(Time::ZERO, |r| r.frame_to_time(frame));
    let f = b
        .engine
        .render(&q.project, q.comp, t, &settings, media, &q.cancel)
        .map_err(|e| failed(&e))?;
    if !f.complete {
        return Err(End::Failed(tr("tracker-no-frame").to_owned()));
    }
    let out = Output::png(&q.project, b.engine.color()).map_err(|e| failed(&e))?;
    let texture = b.engine.output(&f, &out).map_err(|e| failed(&e))?;
    let bytes = b
        .engine
        .gpu()
        .read_texture_rgba8(&texture)
        .map_err(|e| failed(&e))?;
    let [x, y, w, h] = region_pixels(q.size, settings.region, smaller).map(|v| v as usize);
    Picture::from_rgba8(w, h, &bytes)
        .and_then(|p| p.part_of([x, y], q.size.map(|v| v.div_ceil(smaller) as usize)))
        .ok_or_else(|| End::Failed(tr("tracker-no-frame").to_owned()))
}
