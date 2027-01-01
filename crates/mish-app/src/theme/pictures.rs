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
            Theme::NewYear => picture!("new-year"),
            Theme::LunarNewYear => picture!("lunar-new-year"),
            Theme::Valentine => picture!("valentine"),
            Theme::Serbia => picture!("serbia"),
            Theme::Mimosa => picture!("mimosa"),
            Theme::Pakistan => picture!("pakistan"),
            Theme::India => picture!("india"),
            Theme::Ukraine => picture!("ukraine"),
            Theme::Halloween => picture!("halloween"),
            Theme::Japan => picture!("japan"),
            Theme::Kazakhstan => picture!("kazakhstan"),
            Theme::Germany => picture!("germany"),
            Theme::Spain => picture!("spain"),
            Theme::France => picture!("france"),
            Theme::Italy => picture!("italy"),
            Theme::Brazil => picture!("brazil"),
            Theme::China => picture!("china"),
            Theme::Korea => picture!("korea"),
            Theme::Russia => picture!("russia"),
            Theme::UkraineSteppe => picture!("ukraine-steppe"),
            Theme::Usa => picture!("usa"),
            Theme::AfricanDiaspora => picture!("african-diaspora"),
            Theme::LatinAmerica => picture!("latin-america"),
            Theme::Sami => picture!("sami"),
            Theme::AboriginalAustralia => picture!("aboriginal-australia"),
            Theme::Polynesia => picture!("polynesia"),
            Theme::Christianity => picture!("christianity"),
            Theme::Islam => picture!("islam"),
            Theme::Judaism => picture!("judaism"),
            Theme::Hinduism => picture!("hinduism"),
            Theme::Buddhism => picture!("buddhism"),
            Theme::Sikhism => picture!("sikhism"),
            Theme::NoReligion => picture!("no-religion"),
            Theme::Liberalism => picture!("liberalism"),
            Theme::Conservatism => picture!("conservatism"),
            Theme::SocialDemocracy => picture!("social-democracy"),
            Theme::GreenPolitics => picture!("green-politics"),
            Theme::Libertarianism => picture!("libertarianism"),
            Theme::Anarchism => picture!("anarchism"),
            Theme::Centrism => picture!("centrism"),
            Theme::Pride => picture!("pride"),
            Theme::Lesbian => picture!("lesbian"),
            Theme::Gay => picture!("gay"),
            Theme::Bisexual => picture!("bisexual"),
            Theme::Transgender => picture!("transgender"),
            Theme::Asexual => picture!("asexual"),
            Theme::Feminism => picture!("feminism"),
            Theme::Fox => picture!("fox"),
            Theme::Wolf => picture!("wolf"),
            Theme::Cat => picture!("cat"),
            Theme::Dragon => picture!("dragon"),
            Theme::SafetyPin => picture!("safety-pin"),
            _ => return None,
        })
    }
}
