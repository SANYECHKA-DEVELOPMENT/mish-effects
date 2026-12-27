// SPDX-License-Identifier: GPL-3.0-only
//! Following points of a layer's picture: which tracker is worked with, and the thread that
//! follows its points through the frames.
//!
//! The thread has a graphics device and a media helper of its own, as the time column has, so
//! the window does not wait. What it finds is shown as it comes and becomes one change of the
//! project at the end.

pub mod panel;
pub mod view;

use crate::i18n::{tr, trf};
use crate::profiler::{Bench, bench};
use crate::why::why;
use crate::worker::Worker;
use mish_anim::time::{is_active, layer_time};
use mish_anim::track::{Follow, Steady};
use mish_core::layer::{AutoOrient, BlendMode, LayerKind, props};
use mish_core::project::{Comp, ItemKind};
use mish_core::property::{PropNode, path};
use mish_core::track::{TrackPoint, TrackSample, Tracker};
use mish_core::{Command, Id, Layer, LayerRef, Project, Property, Time, Value};
use mish_render::{CancelToken, Media, NoMedia, Output, RenderSettings, region_pixels};
use mish_track::{Area, Lost, Picture, PointTracker};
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

/// How a run ended before the last frame.
#[derive(Clone, Debug, PartialEq)]
pub enum End {
    /// Of the point by its number.
    Lost {
        frame: i64,
        point: usize,
        why: Lost,
    },
    Failed(String),
}

enum News {
    Step {
        run: u64,
        frame: i64,
        found: Vec<TrackSample>,
    },
    End {
        run: u64,
        end: Option<End>,
    },
}

struct Question {
    run: u64,
    project: Project,
    comp: Id,
    size: [u32; 2],
    tracker: Tracker,
    /// Where the points are in the first frame.
    places: Vec<[f64; 2]>,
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

/// Points on their way.
struct Run {
    number: u64,
    at: LayerRef,
    index: usize,
    /// The tracker as it was, to put the result in the place of.
    before: Tracker,
    now: Tracker,
    apart: Time,
    /// Frames done and all of them.
    done: [usize; 2],
    cancel: CancelToken,
}

pub struct Trackers {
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
    ended: Option<(LayerRef, usize, End)>,
    run: Option<Run>,
    runs: u64,
    thread: Option<Thread>,
    /// When the panel was last on screen: the boxes in the picture are there with it.
    drawn: u64,
}

impl Default for Trackers {
    fn default() -> Trackers {
        Trackers {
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
        if let Some(r) = self.run.as_ref().filter(|r| r.at == at) {
            return Some((r.index, r.now.clone()));
        }
        let last = l.trackers.len().checked_sub(1)?;
        let i = self.chosen.get(&at).copied().unwrap_or(last).min(last);
        Some((i, l.trackers.get(i)?.clone()))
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

    /// Why it ended early, if that was this tracker.
    pub fn ended(&self, at: LayerRef, index: usize) -> Option<&End> {
        let e = self.ended.as_ref();
        e.filter(|(a, i, _)| (*a, *i) == (at, index)).map(|e| &e.2)
    }

    /// Follow the points of the tracker that is worked with, from `frame` on.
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
        let Some((index, before)) = self.current(at, l) else {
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
        if one {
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
        // What the points are followed from has to be among the samples.
        let mut now = before.clone();
        let mut places = Vec::new();
        for p in now.points.iter_mut() {
            let here = p.at(times[0]).unwrap_or(size.map(|v| f64::from(v) / 2.0));
            let near = |s: &TrackSample| (s.time.0 - times[0].0).abs() < apart.0;
            if !p.samples.iter().any(near) {
                p.put(sure(times[0], here), apart);
            }
            places.push(here);
        }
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
        self.runs += 1;
        let cancel = CancelToken::new();
        let done = [0, frames.len() - 1];
        let question = Question {
            run: self.runs,
            project,
            comp: at.comp,
            size,
            tracker: now.clone(),
            places,
            frames,
            times,
            cancel: cancel.clone(),
        };
        let sent = thread.questions.as_ref();
        if !sent.is_some_and(|q| q.send(Box::new(question)).is_ok()) {
            self.thread = None;
            let end = End::Failed(tr("viewer-stopped").to_owned());
            self.ended = Some((at, index, end));
            return;
        }
        self.run = Some(Run {
            number: self.runs,
            at,
            index,
            before,
            now,
            apart,
            done,
            cancel,
        });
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
                    for (p, s) in r.now.points.iter_mut().zip(found) {
                        p.put(s, r.apart);
                    }
                    r.done[0] += 1;
                    came.frame = Some((r.at.comp, frame));
                }
                News::End { run, end } if run == r.number => {
                    let Some(r) = self.run.take() else { break };
                    // There the point is to be put back in its place.
                    if let Some(End::Lost { frame, .. }) = &end {
                        came.frame = Some((r.at.comp, *frame));
                    }
                    self.ended = end.map(|e| (r.at, r.index, e));
                    if r.done[0] == 0 {
                        continue;
                    }
                    let l = p
                        .and_then(|p| p.comp(r.at.comp))
                        .and_then(|c| c.layers.get(&r.at.layer));
                    match l {
                        Some(l) if l.trackers.get(r.index) == Some(&r.before) => {
                            came.change = Some(replaced(r.at, l, r.index, r.now));
                        }
                        _ => came.void = true,
                    }
                }
                _ => {}
            }
        }
        came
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

fn track(
    b: &mut Bench,
    q: &Question,
    mut found: impl FnMut(i64, Vec<TrackSample>),
) -> Result<(), End> {
    let areas: Vec<Area> = q
        .tracker
        .points
        .iter()
        .map(|p| Area {
            feature: p.feature,
            reach: p.reach,
        })
        .collect();
    if let Some(m) = &b.media {
        m.sync(&q.project);
    }
    let mut places = q.places.clone();
    let mut points: Vec<PointTracker> = Vec::new();
    for (i, (frame, time)) in q.frames.iter().zip(&q.times).enumerate() {
        if q.cancel.is_cancelled() {
            return Ok(());
        }
        let picture = picture(b, q, *frame, &places, &areas)?;
        let lost = |point, why| End::Lost {
            frame: *frame,
            point,
            why,
        };
        if i == 0 {
            for (n, (at, area)) in places.iter().zip(&areas).enumerate() {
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
        found(*frame, samples);
    }
    Ok(())
}

/// The part of a frame that the points can be in.
fn picture(
    b: &mut Bench,
    q: &Question,
    frame: i64,
    places: &[[f64; 2]],
    areas: &[Area],
) -> Result<Picture, End> {
    let mut from = [f64::INFINITY; 2];
    let mut to = [f64::NEG_INFINITY; 2];
    for (p, a) in places.iter().zip(areas) {
        let far = a.window();
        for i in 0..2 {
            from[i] = from[i].min(p[i] - far[i]);
            to[i] = to[i].max(p[i] + far[i]);
        }
    }
    let edge = |v: f64, i: usize| v.clamp(0.0, f64::from(q.size[i])) as u32;
    let (x, y) = (edge(from[0].floor(), 0), edge(from[1].floor(), 1));
    let (right, low) = (edge(to[0].ceil(), 0), edge(to[1].ceil(), 1));
    let settings = RenderSettings {
        motion_blur: false,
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
    let [x, y, w, h] = region_pixels(q.size, settings.region, 1).map(|v| v as usize);
    Picture::from_rgba8(w, h, &bytes)
        .and_then(|p| p.part_of([x, y], q.size.map(|v| v as usize)))
        .ok_or_else(|| End::Failed(tr("tracker-no-frame").to_owned()))
}
