// SPDX-License-Identifier: GPL-3.0-only
//! What the Tracker panel asks of the window.

use super::MishApp;
use crate::i18n::{tr, trf};
use crate::tracker::shape::Reach;
use crate::tracker::{Ask, Made, Smoothed, Subject, Use, null, size_in};
use mish_anim::track::{LARGEST, Refused, first_place, follow, smooth, steady};
use mish_core::{Command, Comp, LayerRef};
use std::collections::BTreeMap;

impl MishApp {
    /// The layer whose points are followed, in the open composition.
    fn tracked(&mut self) -> Option<LayerRef> {
        let comp = self.active_comp?;
        let p = self.session.as_ref()?.doc.project();
        let selected = self.timelines.get(&comp);
        let selected = selected.and_then(|t| t.selected.first().copied());
        let layer = self.trackers.layer(p, comp, selected)?;
        Some(LayerRef { comp, layer })
    }

    pub(super) fn track(&mut self, ask: Ask) {
        let Some(at) = self.tracked() else { return };
        let frame = self.times.get(&at.comp).copied().unwrap_or(0);
        match ask {
            Ask::Stop => self.trackers.stop(),
            Ask::Track { back, one } => {
                self.playback = None;
                if let Some(s) = &self.session {
                    let p = s.doc.project();
                    self.trackers.start(&self.ctx, p, at, frame, back, one);
                }
            }
            Ask::Around => {
                self.playback = None;
                if let Some(s) = &self.session {
                    let p = s.doc.project();
                    self.trackers
                        .find_shapes(&self.ctx, p, at, frame, Reach::Around);
                }
            }
            Ask::Apply if self.trackers.subject == Subject::Film => {
                self.playback = None;
                let Some(s) = &self.session else { return };
                let p = s.doc.project();
                if self.trackers.film(p, at).is_some() {
                    self.smooth_film(at);
                } else {
                    self.trackers.start(&self.ctx, p, at, frame, false, false);
                }
            }
            Ask::Apply => match self.trackers.what_for {
                Use::Follow => self.follow_track(at, frame),
                Use::Steady => self.hold_film(at, frame),
            },
        }
    }

    /// Take what was found: show the frame it is at, and at the end put it into the project.
    pub(super) fn poll_trackers(&mut self) {
        let p = self.session.as_ref().map(|s| s.doc.project());
        let came = self.trackers.poll(p);
        if let Some((comp, frame)) = came.frame {
            self.times.insert(comp, frame);
        }
        if let (Some(c), Some(s)) = (came.change, &mut self.session) {
            s.apply_in(c, None);
        }
        if let Some(at) = came.film {
            self.smooth_film(at);
        }
        if came.void {
            self.notice = Some(tr("tracker-changed").to_owned());
        }
    }

    /// Take the shaking out of a film of which it is known how the camera moved.
    fn smooth_film(&mut self, at: LayerRef) {
        let frame = self.times.get(&at.comp).copied().unwrap_or(0);
        let Some(s) = &mut self.session else { return };
        let p = s.doc.project();
        let Some(comp) = p.comp(at.comp) else { return };
        let Some(l) = comp.layers.get(&at.layer).filter(|l| !l.switches.lock) else {
            return;
        };
        let (Some(seen), Some(size)) = (self.trackers.film(p, at), size_in(p, comp, l)) else {
            return;
        };
        // If this was done before, and nothing since, it is done anew and not once more.
        let done = self.trackers.smoothed.get(&at).filter(|d| {
            let mut made = d.made.iter();
            made.all(|(path, prop)| l.props.get(path) == Some(prop))
        });
        let mut set: BTreeMap<Vec<String>, _> = BTreeMap::new();
        let mut comp = comp.clone();
        if let (Some(d), Some(l)) = (done, comp.layers.get_mut(&at.layer)) {
            for (path, prop) in &d.before {
                l.props.insert(path, prop.clone());
                set.insert(path.clone(), prop.clone());
            }
        }
        let now = comp.settings.frame_rate.frame_to_time(frame);
        let held = match smooth(&comp, at.layer, seen, size, self.trackers.smooth, now) {
            Ok(h) => h,
            Err(e) => {
                self.notice = Some(refusal(&comp, &l.name, e));
                return;
            }
        };
        let percent = (held.larger * 100.0).round() as i64;
        let mut notice = if held.open {
            trf("tracker-smooth-open", &[("percent", percent.into())])
        } else if percent > 100 {
            trf("tracker-smooth-larger", &[("percent", percent.into())])
        } else {
            tr("tracker-smooth-done").to_owned()
        };
        let cuts = seen.iter().skip(1).filter(|s| s.cut).count() as i64;
        if cuts > 0 {
            notice.push(' ');
            notice.push_str(&trf("tracker-smooth-cuts", &[("count", cuts.into())]));
        }
        set.extend(held.props);
        let made: Made = set.into_iter().collect();
        let own = &comp.layers[&at.layer];
        let had = |(path, _): &(Vec<String>, _)| Some((path.clone(), own.props.get(path)?.clone()));
        let before: Made = made.iter().filter_map(had).collect();
        if s.apply_in(all_of(at, made.clone(), "cmd-smooth"), None) {
            let done = Smoothed { before, made };
            self.trackers.smoothed.insert(at, done);
            self.notice = Some(notice);
        }
    }

    /// Move the film against its points.
    fn hold_film(&mut self, at: LayerRef, frame: i64) {
        let Some(s) = &mut self.session else { return };
        let p = s.doc.project();
        let Some(comp) = p.comp(at.comp) else { return };
        let Some(l) = comp.layers.get(&at.layer).filter(|l| !l.switches.lock) else {
            return;
        };
        let (Some((_, tracker)), Some(size)) = (self.trackers.current(at, l), size_in(p, comp, l))
        else {
            return;
        };
        let now = comp.settings.frame_rate.frame_to_time(frame);
        let held = match steady(comp, at.layer, &tracker, size, self.trackers.steady, now) {
            Ok(h) => h,
            Err(e) => {
                self.notice = Some(refusal(comp, &l.name, e));
                return;
            }
        };
        let percent = (held.larger * 100.0).round() as i64;
        self.notice = Some(if held.open {
            let most = (LARGEST * 100.0) as i64;
            trf("tracker-steady-open", &[("percent", most.into())])
        } else if percent > 100 {
            trf("tracker-steady-larger", &[("percent", percent.into())])
        } else {
            tr("tracker-steady-done").to_owned()
        });
        s.apply_in(all_of(at, held.props, "cmd-steady"), None);
    }

    fn follow_track(&mut self, at: LayerRef, frame: i64) {
        let name = self.layer_name(at.comp, "null-default-name");
        let Some(s) = &mut self.session else { return };
        let p = s.doc.project();
        let Some(comp) = p.comp(at.comp) else { return };
        let Some(l) = comp.layers.get(&at.layer) else {
            return;
        };
        let Some((_, tracker)) = self.trackers.current(at, l) else {
            return;
        };
        let now = comp.settings.frame_rate.frame_to_time(frame);
        let (what, onto) = (self.trackers.follow, self.trackers.onto);
        let old = onto.and_then(|id| Some((id, comp.layers.get(&id)?.clone())));
        let place = first_place(comp, at.layer, &tracker, now).unwrap_or_default();
        let layer = old
            .as_ref()
            .map_or_else(|| null(name, comp, place), |(_, l)| l.clone());
        let made = match follow(comp, at.layer, &tracker, &layer, what, now) {
            Ok(m) => m,
            Err(e) => {
                self.notice = Some(refusal(comp, &layer.name, e));
                return;
            }
        };
        self.notice = Some(trf(
            "tracker-applied",
            &[("name", layer.name.clone().into())],
        ));
        match old {
            Some((id, _)) => {
                let to = LayerRef { layer: id, ..at };
                s.apply_in(all_of(to, made, "cmd-follow-track"), None);
            }
            None => {
                let mut layer = layer;
                for (path, prop) in made {
                    layer.props.insert(&path, prop);
                }
                self.insert_layer(at.comp, layer);
            }
        }
    }
}

/// One step for all the properties of a layer.
fn all_of(at: LayerRef, made: Made, label: &str) -> Command {
    let set = |(path, prop)| Command::SetProperty { at, path, prop };
    Command::Batch {
        label: label.into(),
        commands: made.into_iter().map(set).collect(),
    }
}

/// Why there are no keyframes, in words; `own` is the name of the layer to be moved.
fn refusal(comp: &Comp, own: &str, e: Refused) -> String {
    let by_expression = |name: &str| trf("tracker-expression", &[("name", name.to_owned().into())]);
    match e {
        Refused::Nothing => tr("tracker-nothing").to_owned(),
        Refused::Own => by_expression(own),
        Refused::Expression(id) => {
            by_expression(comp.layers.get(&id).map_or("", |l| l.name.as_str()))
        }
        Refused::Flat => tr("tracker-flat").to_owned(),
    }
}
