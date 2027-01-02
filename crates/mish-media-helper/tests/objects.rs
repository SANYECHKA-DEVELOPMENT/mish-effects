// SPDX-License-Identifier: GPL-3.0-only
//! Objects in OpenEXR files, and pictures that are a layer of one.

mod common;
#[path = "common/exr.rs"]
mod made;

use common::*;
use exr::prelude::Compression;
use made::{BORDER, HIGH, LEFT, MATERIAL, Made, RIGHT, WIDE, write};
use mish_media::client::{Handle, MediaClient, OpenOptions};
use mish_media::objects::{Found, Wanted, id_of, written};
use mish_media::to_rgba;

const SOFTWARE: OpenOptions = OpenOptions {
    sequence: None,
    hardware: false,
};

type Rgba = Vec<[f32; 4]>;

fn shown(c: &mut MediaClient, h: Handle, frame: u64, wanted: &Wanted) -> Rgba {
    let made = c.objects(h, frame, wanted, |desc, bytes| {
        assert_eq!([desc.width, desc.height], [WIDE as u32, HIGH as u32]);
        let mut out = vec![0.0; WIDE * HIGH * 4];
        to_rgba(desc, bytes, &mut out).expect("a picture");
        out.as_chunks::<4>().0.to_vec()
    });
    made.expect("objects")
}

fn matte(set: &str, names: &[&str]) -> Wanted {
    let mut ids: Vec<u32> = names.iter().map(|n| id_of(n)).collect();
    ids.sort_unstable();
    Wanted {
        set: set.into(),
        ids,
        colors: false,
    }
}

/// How much of a pixel the object on the left covers.
fn left(x: usize, y: usize) -> f32 {
    let own = |v: usize, all: usize| (BORDER..all - BORDER).contains(&v);
    match x {
        _ if !own(x, WIDE) || !own(y, HIGH) => 0.0,
        ..31 => 1.0,
        31 | 32 => 0.25,
        _ => 0.0,
    }
}

fn same(got: &Rgba, want: impl Fn(usize, usize) -> f32, what: &str) {
    for y in 0..HIGH {
        for x in 0..WIDE {
            let (g, w) = (got[y * WIDE + x][0], want(x, y));
            assert!((g - w).abs() < 1e-4, "{what}: {g}, not {w} at {x}, {y}");
        }
    }
}

#[test]
fn objects_are_found_as_they_were_written() {
    let mut c = client();
    let all = [
        Compression::Uncompressed,
        Compression::RLE,
        Compression::ZIP1,
        Compression::ZIP16,
        Compression::PIZ,
    ];
    let kinds = all.map(|compression| Made {
        compression,
        ..Made::default()
    });
    let more = [
        Made {
            plain: true,
            ..Made::default()
        },
        Made {
            parts: Some(0),
            ..Made::default()
        },
    ];
    for (i, m) in kinds.into_iter().chain(more).enumerate() {
        let what = format!("{m:?}");
        let file = dir("media-objects").join(format!("kind-{i}.exr"));
        write(&file, m);
        let (h, info) = c.open(&file, SOFTWARE).expect(&what);
        let v = info.video.expect(&what);
        assert_eq!([v.width, v.height], [WIDE as u32, HIGH as u32], "{what}");
        // The picture itself, wherever in the file it is.
        let seen = c.video(h, 0, |desc, bytes| {
            let mut out = vec![0.0; WIDE * HIGH * 4];
            to_rgba(desc, bytes, &mut out).expect("a picture");
            out.as_chunks::<4>().0.to_vec()
        });
        same(&seen.expect(&what), left, &what);

        let view = if m.plain { "" } else { "View." };
        let object = format!("{view}CryptoObject");
        let material = format!("{view}CryptoMaterial");
        same(&shown(&mut c, h, 0, &matte(&object, &[LEFT])), left, &what);
        let own = |x: usize, y: usize| {
            let inside =
                (BORDER..WIDE - BORDER).contains(&x) && (BORDER..HIGH - BORDER).contains(&y);
            if inside { 1.0 } else { 0.0 }
        };
        let right = |x, y| own(x, y) - left(x, y);
        same(
            &shown(&mut c, h, 0, &matte(&object, &[RIGHT])),
            right,
            &what,
        );
        let both = matte(&object, &[LEFT, RIGHT]);
        same(&shown(&mut c, h, 0, &both), own, &what);
        same(
            &shown(&mut c, h, 0, &matte(&object, &[MATERIAL])),
            |_, _| 0.0,
            &what,
        );
        // The first set is the one of materials.
        same(&shown(&mut c, h, 0, &matte("", &[MATERIAL])), own, &what);

        let sets = vec![material, object.clone()];
        let mut at = |x: usize| {
            let at = [(x as f64 + 0.5) / WIDE as f64, 0.5];
            let Found { sets: all, object } = c.object_at(h, 0, &object, at).expect(&what);
            assert_eq!(all, sets, "{what}");
            object
        };
        assert_eq!(at(10).as_deref(), Some(LEFT), "{what}");
        assert_eq!(at(31).as_deref(), Some(RIGHT), "{what}: it covers more");
        assert_eq!(at(50).as_deref(), Some(RIGHT), "{what}");
        assert_eq!(at(0), None, "{what}: nothing was written there");
        c.close(h);
    }
    assert_eq!(c.restarts(), 0);
}

#[test]
fn objects_have_colours_and_the_chosen_ones_stand_out() {
    let file = dir("media-objects").join("colours.exr");
    write(&file, Made::default());
    let mut c = client();
    let (h, _) = c.open(&file, SOFTWARE).expect("open");
    let mut wanted = Wanted {
        colors: true,
        ..matte("View.CryptoObject", &[])
    };
    let all = shown(&mut c, h, 0, &wanted);
    let row = HIGH / 2 * WIDE;
    let (a, b) = (all[row + 10], all[row + 50]);
    let apart = |p: [f32; 4], q: [f32; 4]| (0..3).map(|i| (p[i] - q[i]).abs()).fold(0.0, f32::max);
    assert!(apart(a, b) > 0.2, "{a:?} and {b:?}");
    assert_eq!(all[0][..3], [0.0; 3]);
    let mixed = all[row + 31];
    for i in 0..3 {
        assert!((mixed[i] - (0.25 * a[i] + 0.75 * b[i])).abs() < 1e-3);
    }
    wanted.ids = vec![id_of(LEFT)];
    let one = shown(&mut c, h, 0, &wanted);
    assert_eq!(one[row + 10], a);
    assert!(apart(one[row + 50], [0.0; 4]) < 0.5 * apart(b, [0.0; 4]));
}

/// Without names an object still has its number, and a name still leads to it.
#[test]
fn a_file_may_have_no_names() {
    let file = dir("media-objects").join("nameless.exr");
    let named = false;
    write(
        &file,
        Made {
            named,
            ..Made::default()
        },
    );
    let mut c = client();
    let (h, _) = c.open(&file, SOFTWARE).expect("open");
    let found = c.object_at(h, 0, "View.CryptoObject", [0.2, 0.5]);
    assert_eq!(found.expect("there").object, Some(written(id_of(LEFT))));
    same(
        &shown(&mut c, h, 0, &matte("View.CryptoObject", &[LEFT])),
        left,
        "by name",
    );
}

/// FFmpeg gives black for a later part, so it is read without it.
#[test]
fn a_picture_in_a_later_part_is_not_black() {
    let file = dir("media-objects").join("later.exr");
    let parts = Some(2);
    write(
        &file,
        Made {
            parts,
            ..Made::default()
        },
    );
    let mut c = client();
    let (h, _) = c.open(&file, SOFTWARE).expect("opens");
    let seen = c.video(h, 0, |desc, bytes| {
        let mut out = vec![0.0; WIDE * HIGH * 4];
        to_rgba(desc, bytes, &mut out).expect("a picture");
        out.as_chunks::<4>().0.to_vec()
    });
    same(&seen.expect("a picture"), left, "the third part");
    let matte = matte("View.CryptoObject", &[LEFT]);
    same(&shown(&mut c, h, 0, &matte), left, "its objects");
}

/// Each frame of a sequence has its own objects.
#[test]
fn a_sequence_is_read_frame_by_frame() {
    let dir = dir("media-objects");
    for n in 1..=3 {
        let compression = if n == 2 {
            Compression::PIZ
        } else {
            Compression::ZIP1
        };
        write(
            &dir.join(format!("shot_{n:03}.exr")),
            Made {
                compression,
                ..Made::default()
            },
        );
    }
    let mut c = client();
    let opts = OpenOptions {
        sequence: Some([1, 3]),
        hardware: false,
    };
    let (h, info) = c.open(&dir.join("shot_001.exr"), opts).expect("open");
    assert_eq!(info.video.expect("pictures").frames, 3);
    for n in [0, 2, 1, 0] {
        same(
            &shown(&mut c, h, n, &matte("View.CryptoObject", &[LEFT])),
            left,
            "a frame",
        );
    }
    std::fs::remove_file(dir.join("shot_003.exr")).expect("gone");
    assert!(c.objects(h, 2, &matte("", &[LEFT]), |_, _| ()).is_err());
    // It goes on after that.
    same(
        &shown(&mut c, h, 1, &matte("View.CryptoObject", &[LEFT])),
        left,
        "after",
    );
    assert_eq!(c.restarts(), 0);
}

#[test]
fn a_picture_without_objects_says_so() {
    if !have_ffmpeg() {
        return;
    }
    let mut c = client();
    for ext in ["png", "exr"] {
        let file = dir("media-objects").join(format!("none.{ext}"));
        let mut a = s(&[
            "-f",
            "lavfi",
            "-i",
            "color=red:s=64x48:r=1:d=1",
            "-frames:v",
            "1",
        ]);
        if ext == "exr" {
            a.extend(s(&["-pix_fmt", "gbrpf32le"]));
        }
        a.push(file.to_string_lossy().into_owned());
        ffmpeg(&a);
        let (h, _) = c.open(&file, SOFTWARE).expect(ext);
        assert!(
            c.objects(h, 0, &matte("", &[LEFT]), |_, _| ()).is_err(),
            "{ext}"
        );
        let found = c.object_at(h, 0, "", [0.5; 2]);
        if ext == "exr" {
            assert_eq!(found.expect(ext), Found::default());
        }
        c.video(h, 0, |_, _| ()).expect(ext);
    }
    assert_eq!(c.restarts(), 0);
}

/// Whatever is in a file, the helper stays: it would take every other file with it.
#[test]
fn a_broken_file_takes_nothing_with_it() {
    let dir = dir("media-objects");
    let whole = dir.join("whole.exr");
    write(&whole, Made::default());
    let good = std::fs::read(&whole).expect("bytes");
    let mut c = client();
    let mut rng = mish_core::testgen::Rng::new(7);
    let mut read = 0;
    for i in 0..60 {
        let mut bytes = good.clone();
        for _ in 0..=rng.below(4) {
            let at = rng.below(bytes.len());
            bytes[at] = rng.below(256) as u8;
        }
        if rng.chance(20) {
            bytes.truncate(rng.below(bytes.len()));
        }
        let file = dir.join(format!("broken-{i}.exr"));
        std::fs::write(&file, bytes).expect("written");
        if let Ok((h, _)) = c.open(&file, SOFTWARE) {
            read += u32::from(c.objects(h, 0, &matte("", &[MATERIAL]), |_, _| ()).is_ok());
            let _ = c.object_at(h, 0, "View.CryptoObject", [0.2, 0.5]);
            c.close(h);
        }
        let _ = std::fs::remove_file(&file);
    }
    assert_eq!(c.restarts(), 0);
    assert!(read > 0, "none of them was read");
}
