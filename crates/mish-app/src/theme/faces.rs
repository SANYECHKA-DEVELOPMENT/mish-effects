// SPDX-License-Identifier: GPL-3.0-only
//! The letters of a theme: a font that goes with it, for titles and for the rest. They
//! come with the program, under the Open Font License (`assets/fonts/themes`). Numbers and timecode
//! are not among them: those keep the width of their figures, or they would jump. A font that was
//! chosen in the settings goes first, and is not changed by a theme.

use super::Theme;
use crate::i18n::Lang;

/// A font of the program, in one or two weights.
#[derive(Debug, PartialEq)]
pub struct Face {
    pub name: &'static str,
    pub regular: &'static [u8],
    pub bold: Option<&'static [u8]>,
    /// It is in one file with all its weights.
    pub axis: bool,
    /// So that its small letters are about as high as those of the usual font.
    pub scale: f32,
    pub mood: Mood,
    /// Another one for some languages. Kazakh, if this one lacks some of its letters: a word in two
    /// fonts is worse than another font. Arabic, if this one has its letters: they are to come
    /// from the system, for `i18n::rtl` has put the words in the order that is right for those.
    /// All of them have the letters of the other languages in Latin and Cyrillic.
    pub but: &'static [(Lang, &'static Face)],
}

/// What a font is like. Languages in other scripts are written in one of the system that is like it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mood {
    /// Like a book.
    Serif,
    /// Hard, like a poster.
    Poster,
    /// Plain, without serifs: the usual font of a language is like it.
    Plain,
}

impl Mood {
    /// Those of macOS, Windows and Linux for a language that Plex has no letters for: the first that
    /// is there is used, and without any the usual one of the language.
    pub fn fonts(self, lang: Lang) -> &'static [&'static str] {
        match (self, lang) {
            (Mood::Serif, Lang::Zh) => &[
                "Songti SC",
                "SimSun",
                "Noto Serif CJK SC",
                "Noto Serif SC",
                "Source Han Serif SC",
            ],
            (Mood::Serif, Lang::Ja) => &[
                "Hiragino Mincho ProN",
                "Yu Mincho",
                "Noto Serif CJK JP",
                "Noto Serif JP",
                "Source Han Serif JP",
            ],
            (Mood::Serif, Lang::Ko) => &[
                "AppleMyungjo",
                "Batang",
                "Noto Serif CJK KR",
                "Noto Serif KR",
                "NanumMyeongjo",
            ],
            (Mood::Serif, Lang::Hi) => &["Devanagari MT", "Kokila", "Noto Serif Devanagari"],
            (Mood::Serif, Lang::Ar) => &[
                "Al Nile",
                "Traditional Arabic",
                "Amiri",
                "Noto Naskh Arabic",
            ],
            (Mood::Poster, Lang::Zh) => &["Heiti SC", "SimHei"],
            (Mood::Poster, Lang::Ja) => &["Hiragino Kaku Gothic StdN", "BIZ UDPGothic"],
            (Mood::Poster, Lang::Ko) => &["Black Han Sans", "Gulim"],
            (Mood::Poster, Lang::Hi) => &["Shree Devanagari 714", "Aparajita"],
            (Mood::Poster, Lang::Ar) => &["Diwan Kufi", "Andalus", "Noto Kufi Arabic"],
            _ => &[],
        }
    }

    /// How much larger those are written: Arabic letters of books are small for their size.
    pub fn scale(self, lang: Lang) -> f32 {
        match (self, lang) {
            (Mood::Serif, Lang::Ar) => 1.2,
            _ => 1.0,
        }
    }
}

/// What a theme is written in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Faces {
    /// The titles of dialogs and of pages in the settings.
    pub title: &'static Face,
    pub text: &'static Face,
}

macro_rules! face {
    ($file:literal) => {
        include_bytes!(concat!("../../../../assets/fonts/themes/", $file, ".ttf"))
    };
}

static KURALE: Face = Face {
    name: "Kurale",
    regular: face!("Kurale-Regular"),
    bold: None,
    axis: false,
    scale: 1.08,
    mood: Mood::Serif,
    but: &[],
};
static PHILOSOPHER: Face = Face {
    name: "Philosopher",
    regular: face!("Philosopher-Regular"),
    bold: Some(face!("Philosopher-Bold")),
    axis: false,
    scale: 1.1,
    mood: Mood::Serif,
    but: &[],
};
static UNDERDOG: Face = Face {
    name: "Underdog",
    regular: face!("Underdog-Regular"),
    bold: None,
    axis: false,
    scale: 1.0,
    mood: Mood::Poster,
    but: &[(Lang::Kk, &OSWALD)],
};
static OSWALD: Face = Face {
    name: "Oswald",
    regular: face!("Oswald"),
    bold: None,
    axis: true,
    scale: 0.9,
    mood: Mood::Poster,
    but: &[],
};
static RUSSO: Face = Face {
    name: "Russo One",
    regular: face!("RussoOne-Regular"),
    bold: None,
    axis: false,
    scale: 0.96,
    mood: Mood::Poster,
    but: &[(Lang::Kk, &OSWALD)],
};
static ALICE: Face = Face {
    name: "Alice",
    regular: face!("Alice-Regular"),
    bold: None,
    axis: false,
    scale: 1.1,
    mood: Mood::Serif,
    but: &[],
};
static CAVEAT: Face = Face {
    name: "Caveat",
    regular: face!("Caveat"),
    bold: None,
    axis: true,
    scale: 1.25,
    mood: Mood::Serif,
    but: &[],
};
static EL_MESSIRI: Face = Face {
    name: "El Messiri",
    regular: face!("ElMessiri"),
    bold: None,
    axis: true,
    scale: 1.05,
    mood: Mood::Serif,
    but: &[(Lang::Kk, &PHILOSOPHER), (Lang::Ar, &PHILOSOPHER)],
};
static FORUM: Face = Face {
    name: "Forum",
    regular: face!("Forum-Regular"),
    bold: None,
    axis: false,
    scale: 1.18,
    mood: Mood::Serif,
    but: &[],
};
static GABRIELA: Face = Face {
    name: "Gabriela",
    regular: face!("Gabriela-Regular"),
    bold: None,
    axis: false,
    scale: 1.0,
    mood: Mood::Serif,
    but: &[],
};
static KELLY_SLAB: Face = Face {
    name: "Kelly Slab",
    regular: face!("KellySlab-Regular"),
    bold: None,
    axis: false,
    scale: 1.05,
    mood: Mood::Poster,
    but: &[(Lang::Kk, &OSWALD)],
};
static LOBSTER: Face = Face {
    name: "Lobster",
    regular: face!("Lobster-Regular"),
    bold: None,
    axis: false,
    scale: 1.05,
    mood: Mood::Serif,
    but: &[],
};
static PODKOVA: Face = Face {
    name: "Podkova",
    regular: face!("Podkova"),
    bold: None,
    axis: true,
    scale: 1.12,
    mood: Mood::Serif,
    but: &[],
};
static YESEVA: Face = Face {
    name: "Yeseva One",
    regular: face!("YesevaOne-Regular"),
    bold: None,
    axis: false,
    scale: 0.96,
    mood: Mood::Serif,
    but: &[],
};
static OLD_STANDARD: Face = Face {
    name: "Old Standard TT",
    regular: face!("OldStandard-Regular"),
    bold: Some(face!("OldStandard-Bold")),
    axis: false,
    scale: 1.14,
    mood: Mood::Serif,
    but: &[],
};
static PLAYFAIR: Face = Face {
    name: "Playfair Display",
    regular: face!("PlayfairDisplay"),
    bold: None,
    axis: true,
    scale: 1.0,
    mood: Mood::Serif,
    but: &[],
};
static TENOR: Face = Face {
    name: "Tenor Sans",
    regular: face!("TenorSans-Regular"),
    bold: None,
    axis: false,
    scale: 0.98,
    mood: Mood::Serif,
    but: &[(Lang::Kk, &PHILOSOPHER)],
};
static COMFORTAA: Face = Face {
    name: "Comfortaa",
    regular: face!("Comfortaa"),
    bold: None,
    axis: true,
    scale: 0.88,
    mood: Mood::Serif,
    but: &[],
};
static RUSLAN: Face = Face {
    name: "Ruslan Display",
    regular: face!("RuslanDisplay-Regular"),
    bold: None,
    axis: false,
    scale: 0.92,
    mood: Mood::Serif,
    but: &[(Lang::Kk, &LOBSTER)],
};
static PRATA: Face = Face {
    name: "Prata",
    regular: face!("Prata-Regular"),
    bold: None,
    axis: false,
    scale: 0.98,
    mood: Mood::Serif,
    but: &[],
};
static DIDACT: Face = Face {
    name: "Didact Gothic",
    regular: face!("DidactGothic-Regular"),
    bold: None,
    axis: false,
    scale: 1.1,
    mood: Mood::Plain,
    but: &[],
};
static MARMELAD: Face = Face {
    name: "Marmelad",
    regular: face!("Marmelad-Regular"),
    bold: None,
    axis: false,
    scale: 1.02,
    mood: Mood::Plain,
    but: &[],
};
static JURA: Face = Face {
    name: "Jura",
    regular: face!("Jura"),
    bold: None,
    axis: true,
    scale: 1.08,
    mood: Mood::Plain,
    but: &[(Lang::Kk, &DIDACT)],
};
// Every letter as wide as the next, as a typewriter has them.
static PT_MONO: Face = Face {
    name: "PT Mono",
    regular: face!("PTMono-Regular"),
    bold: None,
    axis: false,
    scale: 0.94,
    mood: Mood::Plain,
    but: &[],
};
static TEKTUR: Face = Face {
    name: "Tektur",
    regular: face!("Tektur"),
    bold: None,
    axis: true,
    scale: 0.94,
    mood: Mood::Poster,
    but: &[],
};

impl Theme {
    /// The letters that go with it. None are those of the program.
    pub fn faces(self) -> Option<Faces> {
        let both = |face| Faces {
            title: face,
            text: face,
        };
        Some(match self {
            Theme::NewYear => Faces {
                title: &LOBSTER,
                text: &ALICE,
            },
            Theme::LunarNewYear => Faces {
                title: &YESEVA,
                text: &KURALE,
            },
            Theme::Valentine => Faces {
                title: &CAVEAT,
                text: &GABRIELA,
            },
            Theme::Serbia => both(&PODKOVA),
            Theme::Mimosa => Faces {
                title: &CAVEAT,
                text: &ALICE,
            },
            Theme::Pakistan => both(&EL_MESSIRI),
            Theme::India => Faces {
                title: &FORUM,
                text: &PHILOSOPHER,
            },
            Theme::Ukraine => both(&PHILOSOPHER),
            Theme::Halloween => Faces {
                title: &KELLY_SLAB,
                text: &UNDERDOG,
            },
            Theme::Japan => both(&KURALE),
            Theme::Kazakhstan => Faces {
                title: &YESEVA,
                text: &PHILOSOPHER,
            },
            Theme::Germany => both(&OLD_STANDARD),
            Theme::Spain => Faces {
                title: &LOBSTER,
                text: &GABRIELA,
            },
            // The figures of Playfair go below the line, and a nought looks like the letter.
            Theme::France => Faces {
                title: &PLAYFAIR,
                text: &TENOR,
            },
            Theme::Italy => both(&FORUM),
            Theme::Brazil => both(&COMFORTAA),
            Theme::China => Faces {
                title: &KURALE,
                text: &ALICE,
            },
            Theme::Korea => both(&TENOR),
            Theme::Russia => Faces {
                title: &RUSLAN,
                text: &PODKOVA,
            },
            Theme::UkraineSteppe => Faces {
                title: &KURALE,
                text: &PHILOSOPHER,
            },
            Theme::Usa => Faces {
                title: &OSWALD,
                text: &PODKOVA,
            },
            Theme::AfricanDiaspora => Faces {
                title: &PRATA,
                text: &PHILOSOPHER,
            },
            Theme::LatinAmerica => Faces {
                title: &LOBSTER,
                text: &KURALE,
            },
            Theme::Roma => both(&GABRIELA),
            Theme::Sami => both(&DIDACT),
            Theme::AboriginalAustralia => Faces {
                title: &PODKOVA,
                text: &TENOR,
            },
            Theme::Polynesia => both(&MARMELAD),
            Theme::Christianity => Faces {
                title: &PRATA,
                text: &OLD_STANDARD,
            },
            Theme::Islam => Faces {
                title: &EL_MESSIRI,
                text: &PHILOSOPHER,
            },
            Theme::Judaism => Faces {
                title: &PLAYFAIR,
                text: &ALICE,
            },
            Theme::Hinduism => Faces {
                title: &KURALE,
                text: &GABRIELA,
            },
            Theme::Buddhism => Faces {
                title: &FORUM,
                text: &TENOR,
            },
            Theme::Sikhism => Faces {
                title: &YESEVA,
                text: &PODKOVA,
            },
            Theme::NoReligion => both(&JURA),
            Theme::Liberalism => Faces {
                title: &PLAYFAIR,
                text: &PHILOSOPHER,
            },
            Theme::Conservatism => Faces {
                title: &OLD_STANDARD,
                text: &ALICE,
            },
            Theme::SocialDemocracy => Faces {
                title: &OSWALD,
                text: &TENOR,
            },
            Theme::GreenPolitics => Faces {
                title: &KURALE,
                text: &MARMELAD,
            },
            Theme::Libertarianism => Faces {
                title: &FORUM,
                text: &DIDACT,
            },
            Theme::Anarchism => Faces {
                title: &UNDERDOG,
                text: &PODKOVA,
            },
            Theme::Centrism => Faces {
                title: &TENOR,
                text: &DIDACT,
            },
            Theme::Pride => Faces {
                title: &COMFORTAA,
                text: &TENOR,
            },
            Theme::Lesbian => Faces {
                title: &YESEVA,
                text: &ALICE,
            },
            Theme::Gay => Faces {
                title: &PRATA,
                text: &TENOR,
            },
            Theme::Bisexual => Faces {
                title: &CAVEAT,
                text: &KURALE,
            },
            Theme::Transgender => Faces {
                title: &GABRIELA,
                text: &MARMELAD,
            },
            Theme::Pansexual => Faces {
                title: &COMFORTAA,
                text: &MARMELAD,
            },
            Theme::Nonbinary => Faces {
                title: &JURA,
                text: &DIDACT,
            },
            Theme::Asexual => Faces {
                title: &YESEVA,
                text: &TENOR,
            },
            Theme::Feminism => Faces {
                title: &PLAYFAIR,
                text: &GABRIELA,
            },
            Theme::Fox => Faces {
                title: &CAVEAT,
                text: &MARMELAD,
            },
            Theme::Wolf => Faces {
                title: &KELLY_SLAB,
                text: &DIDACT,
            },
            Theme::Cat => Faces {
                title: &LOBSTER,
                text: &COMFORTAA,
            },
            Theme::Dragon => Faces {
                title: &FORUM,
                text: &KURALE,
            },
            // Typed, and the headlines of a flyer.
            Theme::Zine => Faces {
                title: &OSWALD,
                text: &PT_MONO,
            },
            Theme::SafetyPin => Faces {
                title: &RUSSO,
                text: &UNDERDOG,
            },
            Theme::Acid => both(&TEKTUR),
            _ => return None,
        })
    }
}

/// How far the usual font goes above and below the line, in parts of its size.
const LINE: [f32; 2] = [1.025, 0.275];

impl Face {
    /// The font with lines as high as those of the usual one, so that nothing moves up or down with
    /// another theme. Only this copy in memory is changed.
    pub fn with_usual_lines(&self, bold: bool) -> Vec<u8> {
        let mut font = self.bold.filter(|_| bold).unwrap_or(self.regular).to_vec();
        let word = |b: &[u8], at: usize| -> Option<usize> {
            let b = b.get(at..at + 2)?;
            Some(usize::from(u16::from_be_bytes([b[0], b[1]])))
        };
        let table = |b: &[u8], tag: &[u8; 4]| -> Option<usize> {
            (0..word(b, 4)?).find_map(|n| {
                let entry = b.get(12 + 16 * n..28 + 16 * n)?;
                let at = u32::from_be_bytes(entry[8..12].try_into().ok()?);
                (&entry[..4] == tag).then_some(at as usize)
            })
        };
        let tables = [b"head", b"hhea", b"OS/2"].map(|t| table(&font, t));
        let [Some(head), Some(lines), Some(os2)] = tables else {
            return font;
        };
        let Some(em) = word(&font, head + 18) else {
            return font;
        };
        let [up, down] = LINE.map(|v| (v / self.scale * em as f32).round() as i16);
        // For the line, for the system, and what Windows asks for, which counts down as well.
        for (at, value) in [
            (lines + 4, up),
            (lines + 6, -down),
            (lines + 8, 0),
            (os2 + 68, up),
            (os2 + 70, -down),
            (os2 + 72, 0),
            (os2 + 74, up),
            (os2 + 76, down),
        ] {
            if let Some(place) = font.get_mut(at..at + 2) {
                place.copy_from_slice(&value.to_be_bytes());
            }
        }
        font
    }

    /// The one a language is written in.
    pub fn in_language(&'static self, lang: Lang) -> &'static Face {
        let other = self.but.iter().find(|(l, _)| *l == lang);
        other.map_or(self, |(_, face)| face)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Letters;
    use crate::theme::{STRONG, fonts_of, install_fonts};
    use egui::{Context, FontDefinitions, FontFamily, FontId};
    use std::collections::BTreeSet;

    fn dressed() -> impl Iterator<Item = (Theme, Faces)> {
        Theme::all().filter_map(|t| Some((t, t.faces()?)))
    }

    /// Words are in one font: that of a theme has every letter of the languages in Latin and
    /// Cyrillic, or there is another one for the language.
    #[test]
    fn a_font_of_a_theme_has_all_letters_of_a_language() {
        for (t, faces) in dressed() {
            for lang in Lang::ALL.into_iter().filter(|l| fonts_of(*l).is_empty()) {
                let letters: BTreeSet<char> = lang
                    .sources()
                    .iter()
                    .flat_map(|(_, source)| source.chars())
                    .chain(lang.native_name().chars())
                    .filter(|c| c.is_alphabetic())
                    .collect();
                for face in [faces.title, faces.text] {
                    let face = face.in_language(lang);
                    for bold in [false, true] {
                        let mut only = FontDefinitions::empty();
                        let font = egui::FontData::from_owned(face.with_usual_lines(bold));
                        only.font_data.insert("it".into(), font.into());
                        for family in [FontFamily::Proportional, FontFamily::Monospace] {
                            only.families.insert(family, vec!["it".into()]);
                        }
                        let ctx = Context::default();
                        ctx.set_fonts(only);
                        let mut out = ctx.run_ui(Default::default(), |ui| {
                            let id = FontId::proportional(13.0);
                            for c in &letters {
                                let has = ui.fonts_mut(|f| f.has_glyph(&id, *c));
                                assert!(has, "{t:?}: {} has no {c:?} of {lang:?}", face.name);
                            }
                        });
                        out.textures_delta.clear();
                    }
                }
            }
        }
    }

    /// A word in another script is in one font as well: that of the theme has all letters of the
    /// language, or none and they come from the system. Of Arabic it has none, or its words would
    /// be in the wrong order.
    #[test]
    fn a_font_of_a_theme_has_all_letters_of_another_script_or_none() {
        for (t, faces) in dressed() {
            for lang in Lang::ALL.into_iter().filter(|l| !fonts_of(*l).is_empty()) {
                let letters: BTreeSet<char> = lang
                    .sources()
                    .iter()
                    .flat_map(|(_, source)| source.chars())
                    .chain(lang.native_name().chars())
                    .filter(|c| c.is_alphabetic() && *c > '\u{52f}')
                    .collect();
                for face in [faces.title, faces.text] {
                    let face = face.in_language(lang);
                    let mut only = FontDefinitions::empty();
                    let font = egui::FontData::from_owned(face.with_usual_lines(false));
                    only.font_data.insert("it".into(), font.into());
                    for family in [FontFamily::Proportional, FontFamily::Monospace] {
                        only.families.insert(family, vec!["it".into()]);
                    }
                    let ctx = Context::default();
                    ctx.set_fonts(only);
                    let mut out = ctx.run_ui(Default::default(), |ui| {
                        let id = FontId::proportional(13.0);
                        let has = |c: &&char| ui.fonts_mut(|f| f.has_glyph(&id, **c));
                        let there = letters.iter().filter(has).count();
                        let all = there == letters.len() && lang != Lang::Ar;
                        let of = letters.len();
                        let name = face.name;
                        assert!(
                            there == 0 || all,
                            "{t:?}: {name} has {there} of {of}, {lang:?}"
                        );
                    });
                    out.textures_delta.clear();
                }
            }
        }
    }

    /// The letters of the names and of the rest, and how high a line of each is.
    fn lines(lang: Lang, letters: &Letters, theme: Theme) -> Vec<(String, f32)> {
        let ctx = Context::default();
        install_fonts(&ctx, lang, letters, theme.faces());
        let mut got = Vec::new();
        let mut out = ctx.run_ui(Default::default(), |ui| {
            ui.fonts_mut(|f| {
                let all = f.definitions().families.clone();
                for (family, fonts) in all {
                    let high = f.row_height(&FontId::new(13.0, family));
                    got.push((fonts[0].clone(), high));
                }
            });
        });
        out.textures_delta.clear();
        got
    }

    /// The chosen name in a list is in the font of the names beside it, in every theme: that of
    /// titles may be handwriting, and nobody could read a long name in it.
    #[test]
    fn names_in_lists_are_not_in_the_font_of_titles() {
        for (t, faces) in dressed() {
            for lang in [Lang::En, Lang::Kk, Lang::Ar, Lang::Ja] {
                let ctx = Context::default();
                install_fonts(&ctx, lang, &Letters::default(), t.faces());
                let mut out = ctx.run_ui(Default::default(), |ui| {
                    let all = ui.fonts_mut(|f| f.definitions().clone());
                    let first = &all.families[&FontFamily::Name(STRONG.into())][0];
                    let own = faces.text.in_language(lang).with_usual_lines(true);
                    let there: &[u8] = (*all.font_data[first].font).as_ref();
                    let same = there == own;
                    assert!(same, "{t:?}, {lang:?}: {first}");
                });
                out.textures_delta.clear();
            }
        }
    }

    /// Nothing in the window moves up or down with the letters of a theme, and numbers keep theirs.
    #[test]
    fn lines_are_as_high_in_every_theme() {
        let usual = lines(Lang::En, &Letters::default(), Theme::Graphite);
        for (t, _) in dressed() {
            for lang in [Lang::En, Lang::Kk] {
                let got = lines(lang, &Letters::default(), t);
                assert_eq!(got.len(), usual.len());
                assert!(got.iter().any(|(name, _)| name.starts_with("theme-")));
                for ((name, high), (was, usual)) in got.iter().zip(&usual) {
                    assert!((high - usual).abs() < 0.6, "{t:?} {name}: {high}, {usual}");
                    assert!(!was.contains("mono") || name == was, "{t:?}: {name}");
                }
            }
        }
    }

    /// A font from the settings goes before that of any theme.
    #[test]
    fn a_font_that_was_chosen_stays_in_every_theme() {
        let families = mish_text::families();
        let Some(own) = families.first() else { return };
        let letters = Letters {
            font: Some(own.to_string()),
            ..Letters::default()
        };
        let usual = lines(Lang::En, &letters, Theme::Graphite);
        for (t, _) in dressed() {
            assert_eq!(lines(Lang::En, &letters, t), usual, "{t:?}");
        }
    }
}
