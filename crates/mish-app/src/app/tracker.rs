// SPDX-License-Identifier: GPL-3.0-only
//! What the Tracker panel asks of the window.

use super::MishApp;
use crate::i18n::{tr, trf};
use crate::tracker::{Ask, null};
use mish_anim::track::{Refused, first_place, follow};
use mish_core::{Command, Id, LayerRef};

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
            Ask::Apply => self.follow_track(at, frame),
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
        if came.void {
            self.notice = Some(tr("tracker-changed").to_owned());
        }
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
                let named = |id: Id| comp.layers.get(&id).map_or("", |l| l.name.as_str());
                self.notice = Some(match e {
                    Refused::Nothing => tr("tracker-nothing").to_owned(),
                    Refused::Own => trf("tracker-expression", &[("name", layer.name.into())]),
                    Refused::Expression(id) => trf(
                        "tracker-expression",
                        &[("name", named(id).to_owned().into())],
                    ),
                    Refused::Flat => tr("tracker-flat").to_owned(),
                });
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
                let set = |(path, prop)| Command::SetProperty { at: to, path, prop };
                let commands = made.into_iter().map(set).collect();
                let label = "cmd-follow-track".into();
                s.apply_in(Command::Batch { label, commands }, None);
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
