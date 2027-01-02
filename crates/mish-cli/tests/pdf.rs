// SPDX-License-Identifier: GPL-3.0-only
//! PDF files as the program draws them once they are layers, beside the same files as a PDF
//! viewer drew them (`tests/pdf/viewer` of `mish-interop`).

mod drawn;

use drawn::{apart, engine, ours, there, worst};
use mish_interop::svg::What;
use std::path::{Path, PathBuf};

fn files() -> PathBuf {
    match std::env::var_os("MISH_PDF_FILES") {
        Some(dir) => dir.into(),
        None => Path::new(env!("CARGO_MANIFEST_DIR")).join("../mish-interop/tests/pdf"),
    }
}

/// What the list says of a file, besides text that became outlines.
fn said(name: &str) -> &'static [What] {
    match name {
        "hand-meshes" => &[What::Shading],
        "hand-turned" => &[What::Pages],
        _ => &[],
    }
}

/// The mean difference of a channel that is still the same picture, of 255, and the part of
/// the pixels that may differ by more than a tenth. A little more than for SVG: what a viewer
/// blurs, resamples and turns is not what the program does to the last bit.
const MEAN: f64 = 0.7;
const FAR: f64 = 0.01;

/// The mean difference in the worst piece of 8 by 8 pixels.
fn most(name: &str) -> f64 {
    match name {
        // Its gradient is a picture of 1254 pixels on 150 of the page. Made smaller so much, its
        // upper edge fades over one pixel of the page.
        "windows-printed" => 30.0,
        _ => 12.0,
    }
}

#[test]
fn pages_look_as_in_a_viewer() {
    let Some(mut engine) = engine() else { return };
    let mut wrong = Vec::new();
    let mut seen = 0;
    for dir in ["hand", "skia", "windows"] {
        let Ok(here) = std::fs::read_dir(files().join(dir)) else {
            continue;
        };
        let mut here: Vec<PathBuf> = here.filter_map(|e| Some(e.ok()?.path())).collect();
        here.retain(|p| p.extension().is_some_and(|x| x == "pdf"));
        here.sort();
        for path in here {
            seen += 1;
            let stem = path.file_stem().expect("a name").to_string_lossy();
            let name = format!("{dir}-{stem}");
            let data = std::fs::read(&path).expect("the file");
            let (a, drawing) = ours(&mut engine, &data);
            let b = there(&files().join("viewer").join(format!("{name}.png")));
            let left: Vec<What> = drawing.left_out.iter().map(|l| l.what).collect();
            let more = left.iter().filter(|w| **w != What::Text);
            let listed = more.eq(said(&name));
            let (mean, far) = apart(&a, &b, 24);
            let worst = worst(&a, &b);
            let line = format!(
                "{name}: mean {mean:.3}, far {:.3} %, worst {worst:.1}, {} layers, left out {left:?}",
                far * 100.0,
                drawing.layers.len()
            );
            println!("{line}");
            if !listed || mean > MEAN || far > FAR || worst > most(&name) {
                a.save(&format!("pdf-{name}-ours.png"));
                b.save(&format!("pdf-{name}-viewer.png"));
                wrong.push(line);
            }
        }
    }
    assert!(seen > 10, "the files are there");
    let tmp = env!("CARGO_TARGET_TMPDIR");
    assert!(
        wrong.is_empty(),
        "not the same picture, see {tmp}:\n{}",
        wrong.join("\n")
    );
}
