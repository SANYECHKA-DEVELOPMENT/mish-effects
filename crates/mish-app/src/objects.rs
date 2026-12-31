// SPDX-License-Identifier: GPL-3.0-only
//! What the objects in a rendered picture are called. Their names are in the file of the
//! footage: the render thread of the viewer reads it, and until it has, the window goes on.

use egui::Context;
use mish_core::layer::LayerKind;
use mish_core::project::{ItemKind, Project};
use mish_core::{Comp, Id, Layer};
use mish_media::objects::Found;
use std::collections::HashMap;
use std::sync::Arc;

/// A footage item and its file: ids repeat in other projects.
type File = (Id, String);

/// A place in a picture where an object may be.
#[derive(Clone)]
pub struct Question {
    pub project: Project,
    file: File,
    pub item: Id,
    pub seconds: f64,
    pub set: String,
    /// In parts of the picture.
    pub at: [f64; 2],
    /// What was clicked, and not only a look into the file.
    click: bool,
}

#[derive(Default, Clone)]
struct State {
    questions: Vec<Question>,
    /// The sets of each file. None as long as the answer is not there.
    sets: HashMap<File, Option<Arc<Vec<String>>>>,
    /// To the last click: an object, or nothing there.
    clicked: Option<Option<String>>,
}

fn change<R>(ctx: &Context, f: impl FnOnce(&mut State) -> R) -> R {
    let id = egui::Id::unique("mish-objects");
    ctx.data_mut(|d| f(d.get_temp_mut_or_default(id)))
}

fn file(project: &Project, layer: &Layer) -> Option<File> {
    let LayerKind::Footage { item } = &layer.kind else {
        return None;
    };
    match &project.items.get(item)?.kind {
        ItemKind::Footage(f) => Some((*item, f.path.clone())),
        _ => None,
    }
}

/// The layer whose file has the objects for an effect of `own`.
pub fn layer(comp: &Comp, own: Id, other: Option<Id>) -> Option<&Layer> {
    comp.layers.get(&other.unwrap_or(own))
}

/// The sets of objects in the file of a layer. None as long as it is being read.
pub fn sets(ctx: &Context, project: &Project, layer: Option<&Layer>) -> Option<Arc<Vec<String>>> {
    let Some(file) = layer.and_then(|l| file(project, l)) else {
        return Some(Arc::default());
    };
    let known = change(ctx, |s| s.sets.get(&file).cloned());
    if let Some(sets) = known {
        return sets;
    }
    ask(ctx, project, file, 0.0, "", [0.5; 2], false);
    None
}

/// Look for the object at this place. The answer is for [`clicked`].
pub fn click(
    ctx: &Context,
    project: &Project,
    layer: &Layer,
    seconds: f64,
    set: &str,
    at: [f64; 2],
) {
    if let Some(file) = file(project, layer) {
        ask(ctx, project, file, seconds, set, at, true);
    }
}

fn ask(
    ctx: &Context,
    project: &Project,
    file: File,
    seconds: f64,
    set: &str,
    at: [f64; 2],
    click: bool,
) {
    let q = Question {
        project: project.clone(),
        item: file.0,
        file,
        seconds,
        set: set.to_owned(),
        at,
        click,
    };
    change(ctx, |s| {
        s.sets.entry(q.file.clone()).or_default();
        s.questions.push(q);
    });
    ctx.request_repaint();
}

/// What nobody has looked for yet.
pub fn questions(ctx: &Context) -> Vec<Question> {
    change(ctx, |s| std::mem::take(&mut s.questions))
}

/// The answer to a question. Without one the file could not be read.
pub fn answer(ctx: &Context, q: Question, found: Option<Found>) {
    let found = found.unwrap_or_default();
    change(ctx, |s| {
        s.sets.insert(q.file, Some(Arc::new(found.sets)));
        if q.click {
            s.clicked = Some(found.object);
        }
    });
    ctx.request_repaint();
}

/// The object that was clicked, once, if its name is known by now.
pub fn clicked(ctx: &Context) -> Option<String> {
    change(ctx, |s| s.clicked.take()).flatten()
}
