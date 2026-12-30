// SPDX-License-Identifier: GPL-3.0-only
//! Themes and languages chosen in the settings.

use super::workspace_tests::{Store, window};
use crate::i18n::Lang;
use crate::settings::Settings;
use crate::theme::Theme;
use egui::accesskit::Role;
use egui_kittest::kittest::Queryable;

#[test]
fn a_theme_is_chosen_in_the_settings_and_kept() {
    let mut h = window();
    h.state_mut().run(crate::actions::Action::Settings);
    h.run_steps(3);
    h.get_by_role_and_label(Role::Tab, "Appearance").click();
    h.run_steps(3);
    let swatch = |t: Theme| (Role::RadioButton, t.name());
    // The first group again at the end.
    let groups = Theme::groups();
    for (key, themes) in groups.iter().skip(1).chain(&groups[..1]) {
        let name = crate::i18n::tr_in(crate::i18n::Lang::En, key);
        h.get_by_role_and_label(Role::Tab, name).click();
        h.run_steps(3);
        for t in themes {
            let (role, name) = swatch(*t);
            h.get_by_role_and_label(role, name);
        }
    }
    let (role, name) = swatch(Theme::Dracula);
    let button = h.get_by_role_and_label(role, name);
    button.scroll_to_me();
    h.run_steps(8);
    h.get_by_role_and_label(role, name).click();
    h.run_steps(3);
    assert_eq!(h.state().theme(), Theme::Dracula);
    let panel = h.ctx.global_style().visuals.panel_fill;
    assert_eq!(panel, Theme::Dracula.palette().panel);

    let mut store = Store::default();
    eframe::App::save(h.state_mut(), &mut store);
    assert_eq!(Settings::load(&store).theme, Theme::Dracula);
}

#[test]
fn the_size_of_the_text_is_chosen_from_a_list_and_kept() {
    let mut h = window();
    let state = crate::settings_window::State::at(crate::settings_window::Page::Size);
    h.state_mut().dialog = crate::dialogs::Dialog::Settings(state);
    h.run_steps(10);
    let list = |h: &egui_kittest::Harness<'_, _>| {
        let node = h.get_by_role_and_label(Role::ComboBox, "Text size");
        node.rect()
    };
    assert!(list(&h).is_positive());
    h.get_by_role_and_label(Role::ComboBox, "Text size").click();
    h.run_steps(4);
    // From the smallest to the largest there is room for.
    for size in ["8 pt", "10.5 pt", "18 pt"] {
        assert!(h.query_by_label(size).is_some(), "{size}");
    }
    // It opens at the one that is chosen, and this one is further down.
    h.get_by_label("16 pt").scroll_to_me();
    h.run_steps(20);
    h.get_by_label("16 pt").click();
    h.run_steps(4);
    let points = h.state().settings.letters.size * crate::settings::TEXT_POINTS;
    assert!((points - 16.0).abs() < 1e-3, "{points}");

    let mut store = Store::default();
    eframe::App::save(h.state_mut(), &mut store);
    assert_eq!(
        Settings::load(&store).letters.size,
        h.state().settings.letters.size
    );
}

/// A picture of the user's own is chosen, seen behind the panels and not behind the composition,
/// made fainter, and taken away; and one that is gone says so.
#[test]
fn a_picture_of_the_users_own_is_behind_the_panels() {
    let dir = super::scenario::Folder::new("mish-own-picture");
    let file = dir.join("mine.png");
    let red = image::RgbaImage::from_pixel(64, 40, image::Rgba([220, 40, 40, 255]));
    red.save(&file).expect("written");
    let mut h = window();
    let page = crate::settings_window::State::at(crate::settings_window::Page::Look);
    h.state_mut().dialog = crate::dialogs::Dialog::Settings(page);
    h.run_steps(10);
    let name = "Own picture in the background";
    let press = |h: &mut egui_kittest::Harness<'_, _>, name: &str| {
        h.get_by_role_and_label(Role::Button, name).scroll_to_me();
        h.run_steps(20);
        h.get_by_role_and_label(Role::Button, name).click();
        h.run_steps(4);
    };
    // How strongly it is painted, for each place that it is in: it has a texture of its own,
    // the last one that was made.
    let painted = |h: &egui_kittest::Harness<'_, _>| -> Vec<u8> {
        let textures = h.ctx.tex_manager();
        let textures = textures.read();
        let own = textures.allocated().find(|(_, m)| m.name == "backdrop");
        let Some(own) = own.map(|(id, _)| *id) else {
            return Vec::new();
        };
        let tint = |s: &egui::epaint::ClippedShape| match &s.shape {
            egui::Shape::Mesh(m) if m.texture_id == own => Some(m.vertices[0].color.a()),
            egui::Shape::Rect(r) => {
                let brush = r.brush.as_ref()?;
                (brush.fill_texture_id == own).then_some(r.fill.a())
            }
            _ => None,
        };
        h.output().shapes.iter().filter_map(tint).collect()
    };
    let wait = |h: &mut egui_kittest::Harness<'_, _>| {
        for _ in 0..200 {
            std::thread::sleep(std::time::Duration::from_millis(5));
            h.run_steps(1);
        }
    };
    assert_eq!(painted(&h), [0; 0]);
    crate::files::CHOSEN.set(Some(file.clone()));
    press(&mut h, name);
    wait(&mut h);
    let own = h.state().settings.backdrop.clone();
    assert_eq!(own.file.as_deref(), file.to_str());
    let with = painted(&h);
    assert!(with.len() > 4, "in every panel: {with:?}");

    h.state_mut().settings.backdrop.strength = crate::backdrop::LEAST;
    h.run_steps(2);
    let fainter = painted(&h);
    assert_eq!(fainter.len(), with.len());
    assert!(fainter.iter().max() < with.iter().min(), "{fainter:?}");

    let mut store = Store::default();
    eframe::App::save(h.state_mut(), &mut store);
    assert_eq!(Settings::load(&store).backdrop, h.state().settings.backdrop);

    press(&mut h, "Take the picture away");
    assert_eq!(h.state().settings.backdrop.file, None);
    assert_eq!(painted(&h), [0; 0]);

    let gone = dir.join("gone.png").to_string_lossy().into_owned();
    h.state_mut().settings.backdrop.file = Some(gone);
    wait(&mut h);
    let why = "It cannot be shown: the file or folder was not found";
    assert!(h.query_by_label(why).is_some(), "it says why");
    assert_eq!(painted(&h), [0; 0]);
}

/// The letters and the picture of a theme come with it and can be left out, and nothing else in
/// the settings is touched by either.
#[test]
fn a_theme_can_be_had_for_its_colours_alone() {
    let mut h = window();
    let page = crate::settings_window::State::at(crate::settings_window::Page::Look);
    h.state_mut().dialog = crate::dialogs::Dialog::Settings(page);
    let name = "Letters and picture of the theme";
    let now = |h: &egui_kittest::Harness<'_, _>| {
        let fonts = h.ctx.fonts(|f| f.definitions().font_data.clone());
        let letters = fonts.keys().any(|k| k.starts_with("theme"));
        let textures = h.ctx.tex_manager();
        let textures = textures.read();
        let picture = textures.allocated().any(|(_, m)| m.name == "backdrop");
        let mut switches = h.query_all_by_role_and_label(Role::Switch, name);
        (letters, picture, switches.next().is_some())
    };
    // A second in any case, for what should not come. The picture is read beside the window, and on
    // a machine with much else to do that takes longer.
    let look = |h: &mut egui_kittest::Harness<'_, _>, wanted: (bool, bool, bool)| {
        let start = std::time::Instant::now();
        for i in 0.. {
            std::thread::sleep(std::time::Duration::from_millis(5));
            h.run_steps(1);
            if i >= 200 && (now(h) == wanted || start.elapsed().as_secs() >= 60) {
                break;
            }
        }
        assert_eq!(now(h), wanted);
    };
    // Nothing to choose.
    look(&mut h, (false, false, false));
    let before = h.state().settings.clone();
    h.state_mut().settings.theme = Theme::Japan;
    look(&mut h, (true, true, true));
    h.get_by_role_and_label(Role::Switch, name).scroll_to_me();
    h.run_steps(20);
    h.get_by_role_and_label(Role::Switch, name).click();
    look(&mut h, (false, false, true));
    assert!(!h.state().settings.theme_look);
    h.get_by_role_and_label(Role::Switch, name).click();
    look(&mut h, (true, true, true));
    h.state_mut().settings.theme = before.theme;
    look(&mut h, (false, false, false));
    assert_eq!(h.state().settings, before);
}

/// The other tests read the window in English, so nothing is chosen here.
#[test]
fn every_language_is_in_the_list_under_its_own_name() {
    let mut h = window();
    h.state_mut().run(crate::actions::Action::Settings);
    // The window grows until everything in it fits, and moves while it does.
    h.run_steps(40);
    h.get_by_role_and_label(Role::ComboBox, "Language").click();
    h.run_steps(4);
    for l in Lang::offered() {
        let there = h.query_all_by_label(l.native_name()).count();
        assert!(there > 0, "{l:?}");
    }
}

#[test]
fn the_last_project_is_opened_only_if_that_was_asked_for() {
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/hello.mish");
    for (reopen, path, opened) in [
        (false, file.clone(), false),
        (true, file.join("gone.mish"), false),
        (true, file.clone(), true),
    ] {
        let mut h = window();
        h.state_mut().settings.reopen = reopen;
        h.state_mut().settings.last_project = path.to_str().map(str::to_owned);
        h.state_mut().open_last();
        let begun = std::time::Instant::now();
        while h.state().jobs.busy() && begun.elapsed().as_secs() < 30 {
            h.run_steps(1);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        h.run_steps(2);
        let s = h.state().session.as_ref().expect("a session");
        assert_eq!(s.path.is_some(), opened, "{reopen} {}", path.display());
    }
}
