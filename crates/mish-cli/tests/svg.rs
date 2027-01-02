// SPDX-License-Identifier: GPL-3.0-only
//! SVG files as the program draws them once they are shape layers, beside the same files as
//! Chrome drew them (`tests/svg/chrome` of `mish-interop`) and as resvg draws them now.

mod drawn;

use drawn::{Picture, apart, engine, ours, there, worst};
use mish_interop::svg;
use std::path::{Path, PathBuf};

fn files() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../mish-interop/tests/svg")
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

/// The picture that Chrome made of a test file.
fn in_chrome(name: &str) -> Picture {
    there(&files().join("chrome").join(format!("{name}.png")))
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
