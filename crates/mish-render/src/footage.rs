// SPDX-License-Identifier: GPL-3.0-only
//! Footage pictures from the media helper.
//!
//! [`FootageMedia`] implements [`Media`] for the engine: it follows the project's footage
//! items, opens files through `mish_media::MediaClient`, applies the footage timing rules
//! (`mish_media::source`) and hands the decoded frames to the engine as they are. Fields are
//! separated and rotated phone video is turned upright on the graphics card. A proxy stays as
//! small as it is and says which size it stands in for, so layers keep their geometry. A
//! file that cannot be read leaves the layer empty and reports why through [`FootageMedia::error`].

use crate::engine::{Image, Media, Planes};
use mish_core::project::{Footage, ItemKind};
use mish_core::{Id, Project};
use mish_media::client::{Handle, MediaClient, OpenOptions};
use mish_media::proto::{MediaInfo, VideoInfo};
use mish_media::source::{self, Pick};
use std::collections::{HashMap, VecDeque};
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// Decoded frames kept for reuse.
const KEEP: usize = 6;
/// But not more than this together, besides the last one: a large photograph is a gigabyte.
const KEEP_BYTES: u64 = 1 << 30;

struct Entry {
    footage: Footage,
    opened: Option<(Handle, MediaInfo)>,
    error: Option<String>,
    /// The error was a missing file: it is tried again once the file is there.
    missing: bool,
}

struct Inner {
    client: MediaClient,
    items: HashMap<Id, Entry>,
    hardware: bool,
}

/// What can be taken while another thread waits for the helper.
#[derive(Default)]
struct Ready {
    /// How many are kept, if more than [`KEEP`].
    most: usize,
    frames: VecDeque<((Id, Pick), Arc<Image>)>,
    /// How an open file is read.
    files: HashMap<Id, (VideoInfo, Footage)>,
}

pub struct FootageMedia {
    /// Whoever has both takes this one first.
    inner: Mutex<Inner>,
    ready: Mutex<Ready>,
}

impl std::fmt::Debug for FootageMedia {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FootageMedia").finish_non_exhaustive()
    }
}

pub(crate) fn source_path(f: &Footage) -> &str {
    match (&f.proxy, f.use_proxy) {
        (Some(p), true) => p,
        _ => &f.path,
    }
}

fn same_file(a: &Footage, b: &Footage) -> bool {
    source_path(a) == source_path(b) && a.sequence == b.sequence && a.use_proxy == b.use_proxy
}

impl Ready {
    fn forget(&mut self, item: Id) {
        self.frames.retain(|((i, _), _)| *i != item);
        self.files.remove(&item);
    }

    fn frame(&self, item: Id, seconds: f64) -> Option<Arc<Image>> {
        let (video, footage) = self.files.get(&item)?;
        let pick = source::pick(video, footage, seconds);
        let mut all = self.frames.iter();
        all.find(|(k, _)| *k == (item, pick))
            .map(|(_, i)| i.clone())
    }

    fn keep(&mut self, key: (Id, Pick), img: Arc<Image>) {
        self.frames.push_back((key, img));
        let bytes =
            |all: &VecDeque<(_, Arc<Image>)>| all.iter().map(|(_, i)| i.bytes()).sum::<u64>();
        while self.frames.len() > KEEP.max(self.most)
            || self.frames.len() > 1 && bytes(&self.frames) > KEEP_BYTES
        {
            self.frames.pop_front();
        }
    }
}

impl FootageMedia {
    fn ready(&self) -> MutexGuard<'_, Ready> {
        self.ready.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn new(client: MediaClient) -> FootageMedia {
        FootageMedia {
            inner: Mutex::new(Inner {
                client,
                items: HashMap::new(),
                hardware: true,
            }),
            ready: Mutex::default(),
        }
    }

    /// Software decoding only (bit-exact references, machines with flaky drivers).
    pub fn software_only(self) -> FootageMedia {
        if let Ok(mut g) = self.inner.lock() {
            g.hardware = false;
        }
        self
    }

    /// Follow the project's footage items. Changed files are reopened on next use.
    pub fn sync(&self, project: &Project) {
        let Ok(mut g) = self.inner.lock() else {
            return;
        };
        let inner = &mut *g;
        let mut ready = self.ready();
        let current: HashMap<Id, &Footage> = project
            .items
            .iter()
            .filter_map(|(id, it)| match &it.kind {
                ItemKind::Footage(f) => Some((*id, f)),
                _ => None,
            })
            .collect();
        let stale: Vec<Id> = inner
            .items
            .iter()
            .filter(|(id, e)| current.get(id).is_none_or(|f| !same_file(f, &e.footage)))
            .map(|(id, _)| *id)
            .collect();
        for id in stale {
            if let Some(Entry {
                opened: Some((h, _)),
                ..
            }) = inner.items.remove(&id)
            {
                inner.client.close(h);
            }
            ready.forget(id);
        }
        for (id, f) in current {
            if let Some(e) = inner.items.get_mut(&id) {
                if e.footage != *f {
                    // Same file, new interpretation: cached pictures may be wrong.
                    ready.forget(id);
                }
                e.footage = f.clone();
            } else {
                inner.items.insert(
                    id,
                    Entry {
                        footage: f.clone(),
                        opened: None,
                        error: None,
                        missing: false,
                    },
                );
            }
        }
    }

    /// Stop the helper process now. The next frame starts a new one (used when the user
    /// cancels everything, and by tests).
    pub fn kill_helper(&self) {
        if let Ok(mut g) = self.inner.lock() {
            g.client.kill_helper();
        }
    }

    /// Forget decoded frames (memory pressure, tests).
    pub fn clear_cache(&self) {
        self.ready().frames.clear();
    }

    /// Keep so many decoded frames, for somebody who asks for them before they are needed. The
    /// limit of memory stays.
    pub fn keep_at_least(&self, frames: usize) {
        self.ready().most = frames;
    }

    /// How many times the helper had to be restarted.
    pub fn helper_restarts(&self) -> u32 {
        self.inner.lock().map_or(0, |g| g.client.restarts())
    }

    /// Why an item shows nothing, if it could not be read.
    pub fn error(&self, item: Id) -> Option<String> {
        self.inner.lock().ok()?.items.get(&item)?.error.clone()
    }

    /// What the file holds, once opened.
    pub fn info(&self, item: Id) -> Option<MediaInfo> {
        let mut g = self.inner.lock().ok()?;
        let inner = &mut *g;
        open(inner, item);
        inner
            .items
            .get(&item)?
            .opened
            .as_ref()
            .map(|(_, i)| i.clone())
    }
}

fn open(inner: &mut Inner, item: Id) {
    let hardware = inner.hardware;
    let Some(e) = inner.items.get_mut(&item) else {
        return;
    };
    let path = source_path(&e.footage).to_owned();
    if e.opened.is_some() {
        return;
    }
    if e.error.is_some() {
        // A file that was missing and has appeared since (copied in, drive mounted)
        // is opened again; other failures stay until the footage changes.
        if !(e.missing && Path::new(&path).exists()) {
            return;
        }
        e.error = None;
        e.missing = false;
    }
    let opts = OpenOptions {
        sequence: source::opened_sequence(&e.footage),
        hardware,
    };
    let sound = e.footage.meta.as_ref().is_some_and(|m| !m.has_video);
    match inner.client.open(Path::new(&path), opts) {
        Ok(o) if sound || o.1.video.is_some() => e.opened = Some(o),
        Ok(_) => e.error = Some(format!("{path} has no pictures")),
        Err(err) => {
            e.error = Some(err.to_string());
            e.missing = !Path::new(&path).exists();
        }
    }
}

impl Media for FootageMedia {
    fn frame(&self, item: Id, seconds: f64) -> Option<Arc<Image>> {
        if let Some(img) = self.ready().frame(item, seconds) {
            return Some(img);
        }
        let mut g = self.inner.lock().ok()?;
        let inner = &mut *g;
        open(inner, item);
        let e = inner.items.get(&item)?;
        let (h, info) = e.opened.as_ref()?;
        let video = info.video.as_ref()?;
        let pick = source::pick(video, &e.footage, seconds);
        {
            // Another thread may have asked for it meanwhile.
            let mut ready = self.ready();
            let file = (video.clone(), e.footage.clone());
            ready.files.insert(item, file);
            if let Some(img) = ready.frame(item, seconds) {
                return Some(img);
            }
        }
        let h = *h;
        let rotation = video.rotation;
        let target = e
            .footage
            .meta
            .as_ref()
            .filter(|m| e.footage.use_proxy && m.width > 0 && m.height > 0)
            .map(|m| (m.width, m.height));
        let decoded = inner.client.video(h, pick.frame, |desc, payload| {
            let planes = Planes::new(desc, payload, rotation, pick.field)?;
            let img = Image::from_planes(planes)?;
            Some(match target {
                Some((w, h)) => img.standing_for(w, h),
                None => img,
            })
        });
        let img = match decoded {
            Ok(Some(v)) => Arc::new(v),
            Ok(None) => {
                if let Some(e) = inner.items.get_mut(&item) {
                    e.error = Some("frame layout not understood".into());
                }
                return None;
            }
            Err(err) => {
                if let Some(e) = inner.items.get_mut(&item) {
                    e.error = Some(err.to_string());
                }
                return None;
            }
        };
        if let Some(e) = inner.items.get_mut(&item) {
            e.error = None;
        }
        self.ready().keep((item, pick), img.clone());
        Some(img)
    }
}
