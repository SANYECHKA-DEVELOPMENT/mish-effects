// SPDX-License-Identifier: GPL-3.0-only
//! The picture of a theme, behind the panels: a painting, a print or a drawing that belongs to
//! everybody. Where each one is from is in `assets/themes/pictures/SOURCES.md`.

use super::Theme;

macro_rules! picture {
    ($file:literal) => {
        include_bytes!(concat!(
            "../../../../assets/themes/pictures/",
            $file,
            ".jpg"
        ))
        .as_slice()
    };
}

impl Theme {
    pub fn picture(self) -> Option<&'static [u8]> {
        Some(match self {
            Theme::Japan => picture!("japan"),
            Theme::Ukraine => picture!("ukraine"),
            Theme::SafetyPin => picture!("safety-pin"),
            _ => return None,
        })
    }
}
