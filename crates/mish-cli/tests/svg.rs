// SPDX-License-Identifier: GPL-3.0-only
//! SVG files as the program draws them once they are shape layers, beside the same files as
//! Chrome drew them (`tests/svg/chrome` of `mish-interop`) and as resvg draws them now.

use mish_core::project::{CompSettings, Footage, MotionBlur};
use mish_core::time::FLICKS_PER_SECOND;
use mish_core::{FrameRate, Id, ItemKind, Project, Time};
use mish_interop::svg::{self, Drawing, Names};
use mish_render::{Image, Media};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

fn files() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../mish-interop/tests/svg")
}

fn engine() -> Option<mish_render::Engine> {
    let color = Arc::new(mish_color::Ocio::new());
    match mish_render::Engine::new(mish_gpu::AdapterChoice::Auto, color) {
        Ok(e) => Some(e),
        Err(e) => {
            assert!(
                std::env::var("MISH_REQUIRE_GPU").as_deref() != Ok("1"),
                "no GPU: {e}"
            );
            eprintln!("skipping: no GPU here ({e})");
            None
        }
    }
}

/// A picture of 8 bits for each of red, green, blue and alpha.
struct Picture {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

impl Picture {
    fn save(&self, name: &str) {
        let to = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        image::save_buffer(
            &to,
            &self.rgba,
            self.width,
            self.height,
            image::ColorType::Rgba8,
        )
        .expect("writes");
    }
}

/// The pictures of a drawing, by their footage.
struct Inside(BTreeMap<Id, Arc<Image>>);

impl Media for Inside {
    fn frame(&self, item: Id, _seconds: f64) -> Option<Arc<Image>> {
        self.0.get(&item).cloned()
    }
}

fn decoded(data: &[u8]) -> Arc<Image> {
    let p = image::load_from_memory(data)
        .expect("a picture")
        .to_rgba32f();
    Arc::new(Image::new(p.width(), p.height(), p.into_raw()))
}

/// The file as layers in a composition on white, drawn by the program.
fn ours(engine: &mut mish_render::Engine, data: &[u8]) -> (Picture, Drawing) {
    let mut p = Project::new();
    let comp = p.peek_id();
    let drawing = svg::read(data, &Names::default()).expect("reads");
    let like = CompSettings {
        width: 1,
        height: 1,
        pixel_aspect: [1, 1],
        frame_rate: FrameRate::FPS_30,
        duration: Time(FLICKS_PER_SECOND),
        start_time: Time::ZERO,
        background: [1.0; 3],
        motion_blur: MotionBlur::default(),
    };
    let footage: Vec<_> = (0..drawing.pictures.len())
        .map(|i| Some(Footage::file(i.to_string())))
        .collect();
    for c in drawing.commands(comp, "drawing", None, &like, &footage) {
        c.apply(&mut p).expect("the project takes it");
    }
    let pictures = p.items.iter().filter_map(|(id, item)| {
        let ItemKind::Footage(f) = &item.kind else {
            return None;
        };
        let n: usize = f.path.parse().ok()?;
        Some((*id, decoded(&drawing.pictures[n].data)))
    });
    let media = Inside(pictures.collect());
    let settings = mish_render::RenderSettings::default();
    let (width, height, rgba) = engine
        .render_rgba8(&p, comp, 0, &settings, &media)
        .expect("renders");
    let picture = Picture {
        width,
        height,
        rgba,
    };
    (picture, drawing)
}

/// The file on white, drawn by resvg.
fn theirs(data: &[u8]) -> Picture {
    use resvg::{tiny_skia, usvg};
    let options = usvg::Options::default();
    let tree = usvg::Tree::from_data(data, &options, &usvg::Resolvers::default()).expect("reads");
    let size = tree.size().to_int_size();
    let mut pixmap = tiny_skia::Pixmap::new(size.width(), size.height()).expect("a size");
    pixmap.fill(tiny_skia::Color::WHITE);
    resvg::render(
        &tree,
        tiny_skia::Transform::identity(),
        &mut pixmap.as_mut(),
    );
    Picture {
        width: size.width(),
        height: size.height(),
        rgba: pixmap.take(),
    }
}

/// The mean difference of a channel in the piece of 8 by 8 pixels where it is largest: a small
/// figure that is wrong is lost in the mean of a whole picture.
fn worst(a: &Picture, b: &Picture) -> f64 {
    const SIDE: usize = 8;
    let (w, h) = (a.width as usize, a.height as usize);
    let mut sums = vec![0u32; w.div_ceil(SIDE) * h.div_ceil(SIDE)];
    let both = a.rgba.chunks_exact(4).zip(b.rgba.chunks_exact(4));
    for (i, (p, q)) in both.enumerate() {
        let d: u32 = (0..3).map(|c| u32::from(p[c].abs_diff(q[c]))).sum();
        sums[i / w / SIDE * w.div_ceil(SIDE) + i % w / SIDE] += d;
    }
    let most = sums.into_iter().max().unwrap_or(0);
    f64::from(most) / (SIDE * SIDE * 3) as f64
}

/// How far two pictures are apart: the mean difference of a channel, of 255, and the part of
/// the pixels where a channel differs by more than `much`.
fn apart(a: &Picture, b: &Picture, much: u8) -> (f64, f64) {
    assert_eq!((a.width, a.height), (b.width, b.height), "the same size");
    let (mut sum, mut far) = (0u64, 0u64);
    for (p, q) in a.rgba.chunks_exact(4).zip(b.rgba.chunks_exact(4)) {
        let d = [0, 1, 2].map(|i| p[i].abs_diff(q[i]));
        sum += d.iter().map(|d| u64::from(*d)).sum::<u64>();
        far += u64::from(d.iter().any(|d| *d > much));
    }
    let pixels = f64::from(a.width) * f64::from(a.height);
    (sum as f64 / (pixels * 3.0), far as f64 / pixels)
}

/// The picture that Chrome made of a test file.
fn in_chrome(name: &str) -> Picture {
    let file = files().join("chrome").join(format!("{name}.png"));
    let p = image::open(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
    let p = p.to_rgba8();
    Picture {
        width: p.width(),
        height: p.height(),
        rgba: p.into_raw(),
    }
}

/// Every test file with its name: ours, and those that other programs wrote.
fn tests() -> Vec<(String, PathBuf)> {
    let mut out = Vec::new();
    for dir in ["", "cairo", "poppler"] {
        let mut here: Vec<PathBuf> = std::fs::read_dir(files().join(dir))
            .expect("the folder")
            .filter_map(|e| Some(e.ok()?.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "svg"))
            .collect();
        here.sort();
        for p in here {
            let stem = p.file_stem().map(|s| s.to_string_lossy().into_owned());
            let name = [dir, stem.as_deref().unwrap_or("")].join("-");
            out.push((name.trim_start_matches('-').to_owned(), p));
        }
    }
    assert!(out.len() > 10, "the files are there");
    out
}

/// The drawings of the project itself.
fn brand() -> Vec<(String, PathBuf)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/brand");
    let names = [
        "icon",
        "icon-mono",
        "project",
        "wordmark-dark",
        "social-preview",
    ];
    let each = names.iter();
    each.map(|n| (format!("brand-{n}"), dir.join(format!("{n}.svg"))))
        .collect()
}

/// The mean difference of a channel that is still the same picture, of 255, and the part of
/// the pixels that may differ by more than a tenth. What is left is the edges: two programs
/// that find out how much of a pixel a shape covers do not give the same number.
const MEAN: f64 = 0.5;
const FAR: f64 = 0.005;
/// The mean difference in the worst piece of 8 by 8 pixels.
const WORST: f64 = 12.0;

#[test]
fn files_of_other_programs_look_as_they_should() {
    let Some(mut engine) = engine() else { return };
    let mut wrong = Vec::new();
    let drawings = tests().into_iter().map(|f| (f, true));
    for ((name, path), tested) in drawings.chain(brand().into_iter().map(|f| (f, false))) {
        let data = std::fs::read(&path).expect("the file");
        let (a, drawing) = ours(&mut engine, &data);
        let left: Vec<svg::What> = drawing.left_out.iter().map(|l| l.what).collect();
        // resvg has no fonts here.
        let mut others = match name.as_str() {
            "text" => Vec::new(),
            _ => vec![("resvg", theirs(&data))],
        };
        if tested {
            others.push(("chrome", in_chrome(&name)));
        }
        for (who, b) in others {
            let (mean, far) = apart(&a, &b, 24);
            let worst = worst(&a, &b);
            let said = format!(
                "{name} beside {who}: mean {mean:.3}, far {:.3} %, worst {worst:.1}, left out {left:?}",
                far * 100.0
            );
            println!("{said}");
            if !left.is_empty() || mean > MEAN || far > FAR || worst > WORST {
                a.save(&format!("svg-{name}-ours.png"));
                b.save(&format!("svg-{name}-{who}.png"));
                wrong.push(said);
            }
        }
    }
    let tmp = env!("CARGO_TARGET_TMPDIR");
    assert!(
        wrong.is_empty(),
        "not the same picture, see {tmp}:\n{}",
        wrong.join("\n")
    );
}
