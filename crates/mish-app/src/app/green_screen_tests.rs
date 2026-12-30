// SPDX-License-Identifier: GPL-3.0-only
//! The scenario of 0.2, played through the window: somebody before a green screen, from the
//! footage to a finished film. The screen is keyed with a colour taken from the picture, the
//! edge is drawn in, a background is put behind, a title goes with a tracked point, and the
//! film is rendered, saved and opened again.
//!
//! Needs ffmpeg, the media helper and a GPU; without them it skips, unless
//! MISH_REQUIRE_FFMPEG=1 or MISH_REQUIRE_GPU=1.

use super::handle_tests::Bench;
use super::scenario::{Dropped, Folder, ready, wait};
use super::tracker_tests::{click, opened, settle};
use crate::i18n::tr;
use crate::panels::Panel;
use crate::session::{Access, Session};
use egui::{Event, Key, Modifiers, Pos2, Role, Vec2};
use egui_kittest::kittest::Queryable;
use mish_core::effect::Effect;
use mish_core::{Id, Layer, Value};
use std::path::Path;
use std::process::Command;
use std::time::Duration;

const CLIP: &str = "actor.mp4";
const BACK: &str = "street.png";
const SKIN: [u8; 3] = [0xb4, 0x5a, 0x3c];
const STREET: [u8; 3] = [0x20, 0x38, 0x80];

/// Where the middle of the subject is in a frame. It is 120 wide and 200 high.
fn middle(f: usize) -> [usize; 2] {
    let y = 180.0 + (12.0 * (f as f64 / 8.0).sin()).round();
    [320 + 3 * f, y as usize]
}

fn ffmpeg(args: &[&str], out: &Path) {
    let made = Command::new("ffmpeg")
        .args(["-y", "-v", "error"])
        .args(args)
        .arg(out)
        .status();
    assert!(made.is_ok_and(|s| s.success()));
}

/// A cloth that is lit unevenly and has noise, and somebody who walks before it.
fn footage(out: &Path) {
    let cloth = "color=c=black:s=640x360:r=25:d=2,format=gbrp,\
        geq=r='30+12*X/W':g='150+30*X/W':b='52+10*Y/H',noise=alls=5:allf=t[cloth]";
    let actor = "color=c=0xb45a3c:s=120x200:r=25:d=2,format=gbrp,\
        drawbox=x=36:y=76:w=24:h=24:c=0xc8c8c8:t=fill,\
        drawbox=x=60:y=100:w=24:h=24:c=0x302028:t=fill[actor]";
    // By the time: the number of the first frame is not the same in every version.
    let walk = "[cloth][actor]overlay=x='260+round(75*t)':y='80+round(12*sin(25*t/8))':format=gbrp";
    let graph = format!("{cloth};{actor};{walk}");
    ffmpeg(
        &[
            "-filter_complex",
            &graph,
            "-c:v",
            "libx264",
            "-crf",
            "14",
            "-pix_fmt",
            "yuv420p",
        ],
        out,
    );
}

fn frame(film: &Path, n: usize) -> Vec<[u8; 3]> {
    let o = Command::new("ffmpeg")
        .args(["-v", "error", "-i"])
        .arg(film)
        .args(["-vf", &format!("select=eq(n\\,{n})"), "-frames:v", "1"])
        .args(["-f", "rawvideo", "-pix_fmt", "rgb24", "-"])
        .output()
        .expect("ffmpeg");
    assert_eq!(o.stdout.len(), 640 * 360 * 3, "frame {n}");
    let (all, _) = o.stdout.as_chunks::<3>();
    all.to_vec()
}

fn near(a: [u8; 3], b: [u8; 3]) -> bool {
    a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 14)
}

/// The middle of what is light above the subject, whose top is at `top`: of the title. The faint
/// rims of its letters are among it, for the brightest alone change from frame to frame.
fn title(px: &[[u8; 3]], top: usize) -> [f64; 2] {
    let px = &px[..640 * top];
    let is = |(_, p): &(usize, &[u8; 3])| p.iter().all(|c| *c > 150);
    let at: Vec<usize> = px.iter().enumerate().filter(is).map(|(i, _)| i).collect();
    assert!(at.len() > 50, "the title is seen: {}", at.len());
    let sum = |f: fn(usize) -> usize| at.iter().map(|i| f(*i)).sum::<usize>() as f64;
    let n = at.len() as f64;
    [sum(|i| i % 640) / n, sum(|i| i / 640) / n]
}

fn layers(b: &Bench, comp: Id) -> Vec<(Id, Layer)> {
    let s = b.h.state().session.as_ref().expect("session");
    let c = s.doc.project().comp(comp).expect("comp");
    c.layers_in_order().map(|(id, l)| (id, l.clone())).collect()
}

fn named(b: &Bench, comp: Id, name: &str) -> (Id, Layer) {
    let mut all = layers(b, comp).into_iter();
    all.find(|(_, l)| l.name == name).expect("the layer")
}

fn press(b: &mut Bench, m: Modifiers, key: Key) {
    b.h.key_press_modifiers(m, key);
    b.h.run_steps(3);
}

fn write(b: &mut Bench, text: &str) {
    b.h.event(Event::Text(text.into()));
    b.h.run_steps(2);
}

fn choose(b: &mut Bench, layer: &str) {
    b.h.get_by_role_and_label(Role::Row, layer).click();
    b.h.run_steps(4);
}

fn menu(b: &mut Bench, name: &str, item: &str) {
    b.h.get_by_label(name).click();
    b.h.run_steps(3);
    click(b, item);
}

/// An effect found by its name and put on the selected layer.
fn effect(b: &mut Bench, name: &str) {
    press(b, Modifiers::COMMAND | Modifiers::SHIFT, Key::F);
    press(b, Modifiers::COMMAND, Key::A);
    write(b, name);
    press(b, Modifiers::NONE, Key::Enter);
}

/// A number typed into its field, in the panel that is on top. Of two fields with one name, which
/// a key and the effect for its edge have, the one of the later effect.
fn number(b: &mut Bench, field: &str, value: &str) {
    b.h.query_all_by_label(field)
        .last()
        .expect("the field")
        .scroll_to_me();
    b.h.run_steps(4);
    b.h.query_all_by_label(field)
        .last()
        .expect("the field")
        .click();
    b.h.run_steps(3);
    press(b, Modifiers::COMMAND, Key::A);
    write(b, value);
    press(b, Modifiers::NONE, Key::Enter);
}

/// Where a place of the film is on the screen, by the handles of its layer.
fn on_screen(b: &Bench, x: f32, y: f32) -> Pos2 {
    let left = b.at(&format!("Resize {CLIP} (left)"));
    let right = b.at(&format!("Resize {CLIP} (right)"));
    let scale = (right.x - left.x) / 640.0;
    left + Vec2::new(x, y - 180.0) * scale
}

#[test]
fn from_a_green_screen_to_a_finished_film() {
    let _turn = super::viewer_tests::gpu_turn();
    if !ready() {
        return;
    }
    let dir = Folder::new("mish-green-screen");
    footage(&dir.join(CLIP));
    let street = "color=c=0x203880:s=640x360,format=rgb24";
    ffmpeg(
        &["-f", "lavfi", "-i", street, "-frames:v", "1"],
        &dir.join(BACK),
    );

    // 1. The footage, a composition of it, and the background under it.
    let (mut b, comp, _) = opened(dir.join(CLIP), CLIP);
    let dropped = std::sync::Arc::new(Dropped(dir.join(BACK)));
    b.h.input_mut().dropped_files.push(dropped);
    b.h.step();
    wait(&mut b.h, Duration::from_secs(30), |a| {
        let s = a.session.as_ref();
        !a.jobs.busy() && s.is_some_and(|s| s.doc.project().items.len() == 4)
    });
    b.h.get_by_label(BACK).click_secondary();
    b.h.run_steps(3);
    click(&mut b, "Add to Composition");
    menu(&mut b, "Layer", "Move Layer to Bottom");
    let order: Vec<String> = layers(&b, comp).into_iter().map(|(_, l)| l.name).collect();
    assert_eq!(order, [CLIP, BACK]);

    // 2. The key, with the colour of the cloth taken from the picture.
    choose(&mut b, CLIP);
    effect(&mut b, "Green Screen Key");
    b.h.state_mut().show_panel(Panel::EffectControls, true);
    b.h.run_steps(4);
    let color = |b: &Bench| {
        let (_, l) = named(b, comp, CLIP);
        let p = l.props.get(&Effect::prop(l.effects[0].id, "color"));
        let Some(Value::Color(c)) = p.map(|p| p.value.clone()) else {
            panic!("a colour");
        };
        c
    };
    let before = color(&b);
    let cloth = on_screen(&b, 150.0, 90.0);
    b.h.get_by_label(tr("pick-color")).click();
    b.h.run_steps(2);
    b.click(cloth, Modifiers::NONE);
    let start = std::time::Instant::now();
    while color(&b) == before {
        assert!(start.elapsed().as_secs() < 60, "no colour is taken");
        std::thread::sleep(Duration::from_millis(10));
        b.h.step();
    }
    let got = color(&b);
    for (g, want) in got.iter().zip([33.0, 157.0, 54.0]) {
        assert!((g * 255.0 - want).abs() < 14.0, "{got:?}");
    }

    // 3. The edge, drawn in further than the effect does by itself.
    effect(&mut b, "Matte Edge");
    number(&mut b, "Move Edge", "-1.5");
    let (_, film) = named(&b, comp, CLIP);
    let kinds: Vec<&str> = film.effects.iter().map(|e| e.kind.as_str()).collect();
    assert_eq!(kinds, ["screen_key", "matte_edge"]);
    let shift = film.props.get(&Effect::prop(film.effects[1].id, "shift"));
    assert_eq!(shift.map(|p| &p.value), Some(&Value::Scalar(-1.5)));

    // 4. A title over the head that goes with the subject.
    menu(&mut b, "Layer", "New Text Layer");
    let text = layers(&b, comp).remove(0).1.name;
    b.h.state_mut().show_panel(Panel::Properties, true);
    b.h.run_steps(4);
    number(&mut b, "Position Y", "50");
    choose(&mut b, CLIP);
    b.h.state_mut().show_panel(Panel::Tracker, true);
    b.h.run_steps(4);
    // A new point is in the middle of the film, where two squares on the subject meet.
    click(&mut b, "One point");
    click(&mut b, "Track forward");
    settle(&mut b);
    let (_, film) = named(&b, comp, CLIP);
    let point = &film.trackers[0].points[0];
    assert_eq!(point.samples.len(), 50);
    for (f, s) in point.samples.iter().enumerate() {
        let [x, y] = middle(f).map(|v| v as f64);
        let e = (s.at[0] - x).hypot(s.at[1] - y);
        assert!(e < 0.5, "{e} at frame {f}");
    }
    press(&mut b, Modifiers::NONE, Key::Home);
    choose(&mut b, &text);
    click(&mut b, "Create keyframes");

    // 5. Saved and rendered.
    let file = dir.join("film.mish");
    let s = b.h.state_mut().session.as_mut().expect("session");
    assert!(s.save_as_now(&file));
    let made = s.doc.project().clone();
    let out = dir.join("film.mp4");
    let queue = &mut b.h.state_mut().queue;
    queue.add(comp, "Film".into(), out.clone(), [0, 50]);
    click(&mut b, "Render Queue");
    click(&mut b, "Render");
    wait(&mut b.h, Duration::from_secs(300), |a| !a.queue.rendering());
    let state = b.h.state().queue.items[0].state.clone();
    assert!(matches!(state, crate::queue::State::Done(_)), "{state:?}");

    let first = title(&frame(&out, 0), middle(0)[1] - 104);
    for f in [0, 20, 49] {
        let px = frame(&out, f);
        let at = |x: usize, y: usize| px[y * 640 + x];
        let [x, y] = middle(f);
        // The street is where the cloth was, up to the subject, and the subject is whole.
        for (x, y) in [(20, 20), (20, 340), (620, 340), (x - 66, y), (x + 66, y)] {
            assert!(near(at(x, y), STREET), "{f}: {:?} at {x}, {y}", at(x, y));
        }
        for (x, y) in [(x - 54, y), (x + 54, y), (x, y - 90), (x, y + 90)] {
            assert!(near(at(x, y), SKIN), "{f}: {:?} at {x}, {y}", at(x, y));
        }
        // No green is left, not at the edges either. What is light is the title and the mark on the
        // subject: every encoder makes some of it a little green, and the cloth is never like that.
        let green = |p: &&[u8; 3]| p[1] > p[0].max(p[2]).saturating_add(8) && p[0].min(p[2]) < 150;
        assert_eq!(px.iter().filter(green).count(), 0, "green in frame {f}");
        // The title has gone as far as the subject.
        let (now, from) = (title(&px, y - 104), middle(0));
        let gone = [now[0] - first[0], now[1] - first[1]];
        let want = [x as f64 - from[0] as f64, y as f64 - from[1] as f64];
        let e = (gone[0] - want[0]).hypot(gone[1] - want[1]);
        assert!(e < 0.5, "the title is {e} px off in frame {f}");
    }

    let again = Session::open(&file, &Access::default()).expect("opens");
    assert_eq!(*again.doc.project(), made);
}
