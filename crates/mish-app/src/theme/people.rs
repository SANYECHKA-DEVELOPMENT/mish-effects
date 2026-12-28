// SPDX-License-Identifier: GPL-3.0-only
//! Themes that people asked for by who they are: countries, peoples, faiths, views, and animals
//! who are people. Nobody is made fun of here; there are no signs of parties, of
//! totalitarian regimes or of hatred. Their drawings are in `decor.rs`.

use super::schemes::{faint, rgb};
use super::{DARK, Palette};

/// The steppe under a sky-blue flag.
pub(super) const KAZAKHSTAN: Palette = Palette {
    light: true,
    base: rgb(0xCDEAF0),
    panel: rgb(0xECF7F9),
    raised: rgb(0xDEF1F5),
    hover: rgb(0xD3EDF2),
    pressed: rgb(0xB8D3D8),
    line: rgb(0xC5E1E6),
    text: rgb(0x000D10),
    text_dim: rgb(0x556164),
    text_faint: rgb(0x7F8B8D),
    row_alt: rgb(0xE5F4F7),
    accent: rgb(0x00606F),
    selected: faint(0x00606F),
    warn: rgb(0x8A5200),
    error: rgb(0xB3261E),
    main: rgb(0xFFD23A),
};

/// Black, and gold on it.
pub(super) const GERMANY: Palette = Palette {
    base: rgb(0x141212),
    panel: rgb(0x1F1D1D),
    raised: rgb(0x2E2C2C),
    hover: rgb(0x383737),
    pressed: rgb(0x4F4D4D),
    line: rgb(0x353333),
    text: rgb(0xFFF8E3),
    text_dim: rgb(0xAEA99C),
    text_faint: rgb(0x747068),
    row_alt: rgb(0x262424),
    accent: rgb(0xFFCE3A),
    selected: faint(0xFFCE3A),
    warn: rgb(0xFFC857),
    error: rgb(0xFF8A80),
    main: rgb(0xFFCE3A),
    ..DARK
};

/// Hot sand and a red fan.
pub(super) const SPAIN: Palette = Palette {
    light: true,
    base: rgb(0xF6E3C0),
    panel: rgb(0xFCF4E7),
    raised: rgb(0xF9EDD5),
    hover: rgb(0xF7E6C8),
    pressed: rgb(0xDDCCAD),
    line: rgb(0xECDAB8),
    text: rgb(0x180304),
    text_dim: rgb(0x6A5A56),
    text_faint: rgb(0x948680),
    row_alt: rgb(0xFAF0DE),
    accent: rgb(0xA8121C),
    selected: faint(0xA8121C),
    warn: rgb(0x8A5200),
    error: rgb(0xB3261E),
    main: rgb(0xFFC53A),
};

/// Zinc roofs in the morning.
pub(super) const FRANCE: Palette = Palette {
    light: true,
    base: rgb(0xD8E0F0),
    panel: rgb(0xF0F3F9),
    raised: rgb(0xE5EBF5),
    hover: rgb(0xDDE4F2),
    pressed: rgb(0xC2CAD8),
    line: rgb(0xCFD7E6),
    text: rgb(0x040915),
    text_dim: rgb(0x595D67),
    text_faint: rgb(0x848991),
    row_alt: rgb(0xEBEFF7),
    accent: rgb(0x1F3F94),
    selected: faint(0x1F3F94),
    warn: rgb(0x8A5200),
    error: rgb(0xB3261E),
    main: rgb(0x9DB8FF),
};

/// Cypresses in Tuscany.
pub(super) const ITALY: Palette = Palette {
    light: true,
    base: rgb(0xDCE8D8),
    panel: rgb(0xF2F6F0),
    raised: rgb(0xE8F0E5),
    hover: rgb(0xE0EBDD),
    pressed: rgb(0xC6D1C2),
    line: rgb(0xD3DFCF),
    text: rgb(0x040F08),
    text_dim: rgb(0x5A625C),
    text_faint: rgb(0x858B85),
    row_alt: rgb(0xEDF3EB),
    accent: rgb(0x1B6B3A),
    selected: faint(0x1B6B3A),
    warn: rgb(0x8A5200),
    error: rgb(0xB3261E),
    main: rgb(0x7FD19A),
};

/// The forest and the gold.
pub(super) const BRAZIL: Palette = Palette {
    base: rgb(0x08201A),
    panel: rgb(0x132A24),
    raised: rgb(0x233933),
    hover: rgb(0x2E433D),
    pressed: rgb(0x465853),
    line: rgb(0x2B3F3A),
    text: rgb(0xFFFBE3),
    text_dim: rgb(0xAAB09E),
    text_faint: rgb(0x6D796D),
    row_alt: rgb(0x1B312B),
    accent: rgb(0xFFDF3A),
    selected: faint(0xFFDF3A),
    warn: rgb(0xFFC857),
    error: rgb(0xFF8A80),
    main: rgb(0xFFDF3A),
    ..DARK
};

/// Lacquer and lanterns.
pub(super) const CHINA: Palette = Palette {
    base: rgb(0x2A0A0C),
    panel: rgb(0x341517),
    raised: rgb(0x412527),
    hover: rgb(0x4B3032),
    pressed: rgb(0x5F4749),
    line: rgb(0x482C2E),
    text: rgb(0xFFF9E6),
    text_dim: rgb(0xB6A79B),
    text_faint: rgb(0x816C66),
    row_alt: rgb(0x3A1C1E),
    accent: rgb(0xFFD24A),
    selected: faint(0xFFD24A),
    warn: rgb(0xFFC857),
    error: rgb(0xFF8A80),
    main: rgb(0xFFD24A),
    ..DARK
};

/// Cherry trees and the sun.
pub(super) const JAPAN: Palette = Palette {
    light: true,
    base: rgb(0xF3E4E4),
    panel: rgb(0xFAF5F5),
    raised: rgb(0xF7EDED),
    hover: rgb(0xF4E7E7),
    pressed: rgb(0xDBCDCD),
    line: rgb(0xE9DBDB),
    text: rgb(0x190306),
    text_dim: rgb(0x5D4C4E),
    text_faint: rgb(0x766769),
    row_alt: rgb(0xF9F1F1),
    accent: rgb(0xA11029),
    selected: faint(0xA11029),
    warn: rgb(0x764401),
    error: rgb(0x9A201A),
    main: rgb(0xFF9FB0),
};

/// White paper, blue and red.
pub(super) const KOREA: Palette = Palette {
    light: true,
    base: rgb(0xE2E6EE),
    panel: rgb(0xF4F6F9),
    raised: rgb(0xECEEF4),
    hover: rgb(0xE5E9F0),
    pressed: rgb(0xCBCFD6),
    line: rgb(0xD9DDE4),
    text: rgb(0x040914),
    text_dim: rgb(0x5A5E66),
    text_faint: rgb(0x878A91),
    row_alt: rgb(0xF0F2F6),
    accent: rgb(0x1F3E8F),
    selected: faint(0x1F3E8F),
    warn: rgb(0x8A5200),
    error: rgb(0xB3261E),
    main: rgb(0xFFA0A6),
};

/// Birches in the snow.
pub(super) const RUSSIA: Palette = Palette {
    light: true,
    base: rgb(0xDDE6EF),
    panel: rgb(0xF2F6F9),
    raised: rgb(0xE9EEF4),
    hover: rgb(0xE1E9F1),
    pressed: rgb(0xC7CFD7),
    line: rgb(0xD4DDE5),
    text: rgb(0x170306),
    text_dim: rgb(0x665A5D),
    text_faint: rgb(0x8F888B),
    row_alt: rgb(0xEDF2F7),
    accent: rgb(0xA3182A),
    selected: faint(0xA3182A),
    warn: rgb(0x8A5200),
    error: rgb(0xB3261E),
    main: rgb(0x9CC0F2),
};

/// Ripe wheat under the sky.
pub(super) const UKRAINE_STEPPE: Palette = Palette {
    light: true,
    base: rgb(0xF2D98C),
    panel: rgb(0xFAF1D3),
    raised: rgb(0xF6E6B3),
    hover: rgb(0xF4DE9A),
    pressed: rgb(0xDAC37E),
    line: rgb(0xE8D086),
    text: rgb(0x020B15),
    text_dim: rgb(0x5B5E59),
    text_faint: rgb(0x88877C),
    row_alt: rgb(0xF8EBC3),
    accent: rgb(0x0F4C94),
    selected: faint(0x0F4C94),
    warn: rgb(0x895100),
    error: rgb(0xB3261E),
    main: rgb(0x7DB8FF),
};

/// A flag at night.
pub(super) const USA: Palette = Palette {
    base: rgb(0x0E1730),
    panel: rgb(0x192139),
    raised: rgb(0x293147),
    hover: rgb(0x333B50),
    pressed: rgb(0x4A5164),
    line: rgb(0x30374D),
    text: rgb(0xFFF1F2),
    text_dim: rgb(0xADA7B0),
    text_faint: rgb(0x70707F),
    row_alt: rgb(0x202840),
    accent: rgb(0xFF9AA0),
    selected: faint(0xFF9AA0),
    warn: rgb(0xFFC857),
    error: rgb(0xFF8A80),
    main: rgb(0xFF9AA0),
    ..DARK
};

/// Gold, red and green on black.
pub(super) const AFRICAN_DIASPORA: Palette = Palette {
    base: rgb(0x121008),
    panel: rgb(0x1D1B13),
    raised: rgb(0x2C2A23),
    hover: rgb(0x37352E),
    pressed: rgb(0x4D4C46),
    line: rgb(0x33312B),
    text: rgb(0xFFF7E3),
    text_dim: rgb(0xAEA898),
    text_faint: rgb(0x736F62),
    row_alt: rgb(0x24221B),
    accent: rgb(0xFFC93A),
    selected: faint(0xFFC93A),
    warn: rgb(0xFFC857),
    error: rgb(0xFF8A80),
    main: rgb(0xFFC93A),
    ..DARK
};

/// Cut paper and marigolds.
pub(super) const LATIN_AMERICA: Palette = Palette {
    base: rgb(0x2A0E22),
    panel: rgb(0x34192C),
    raised: rgb(0x41293A),
    hover: rgb(0x4B3344),
    pressed: rgb(0x5F4A59),
    line: rgb(0x483041),
    text: rgb(0xFFEFF6),
    text_dim: rgb(0xB6A2AD),
    text_faint: rgb(0x816A79),
    row_alt: rgb(0x3A2033),
    accent: rgb(0xFF8FC0),
    selected: faint(0xFF8FC0),
    warn: rgb(0xFFC857),
    error: rgb(0xFF8A80),
    main: rgb(0xFF8FC0),
    ..DARK
};

/// A red wheel between sky and grass.
pub(super) const ROMA: Palette = Palette {
    light: true,
    base: rgb(0xD3E4F2),
    panel: rgb(0xEEF5FA),
    raised: rgb(0xE2EDF6),
    hover: rgb(0xD8E7F4),
    pressed: rgb(0xBECDDA),
    line: rgb(0xCBDBE8),
    text: rgb(0x190406),
    text_dim: rgb(0x665B5E),
    text_faint: rgb(0x8D878B),
    row_alt: rgb(0xE8F1F8),
    accent: rgb(0xB01E2C),
    selected: faint(0xB01E2C),
    warn: rgb(0x8A5200),
    error: rgb(0xB3261E),
    main: rgb(0xFFA39A),
};

/// Snow under the northern lights.
pub(super) const SAMI: Palette = Palette {
    base: rgb(0x101A34),
    panel: rgb(0x1B243D),
    raised: rgb(0x2A334A),
    hover: rgb(0x353D53),
    pressed: rgb(0x4C5367),
    line: rgb(0x313A50),
    text: rgb(0xFFF9E3),
    text_dim: rgb(0xADACA7),
    text_faint: rgb(0x72757C),
    row_alt: rgb(0x222B43),
    accent: rgb(0xFFD23A),
    selected: faint(0xFFD23A),
    warn: rgb(0xFFC857),
    error: rgb(0xFF8A80),
    main: rgb(0xFFD23A),
    ..DARK
};

/// Red earth and the sun.
pub(super) const ABORIGINAL_AUSTRALIA: Palette = Palette {
    base: rgb(0x1C0C06),
    panel: rgb(0x261711),
    raised: rgb(0x352721),
    hover: rgb(0x3F322D),
    pressed: rgb(0x554944),
    line: rgb(0x3C2E29),
    text: rgb(0xFFF6DF),
    text_dim: rgb(0xB1A695),
    text_faint: rgb(0x786C5F),
    row_alt: rgb(0x2D1E19),
    accent: rgb(0xFFC21A),
    selected: faint(0xFFC21A),
    warn: rgb(0xFFC857),
    error: rgb(0xFF8A80),
    main: rgb(0xFFC21A),
    ..DARK
};

/// Lagoons.
pub(super) const POLYNESIA: Palette = Palette {
    light: true,
    base: rgb(0xCDEBE6),
    panel: rgb(0xECF7F6),
    raised: rgb(0xDEF2EE),
    hover: rgb(0xD3EDE9),
    pressed: rgb(0xB8D4CF),
    line: rgb(0xC5E2DD),
    text: rgb(0x020E0D),
    text_dim: rgb(0x566261),
    text_faint: rgb(0x808B8A),
    row_alt: rgb(0xE5F5F2),
    accent: rgb(0x0B6460),
    selected: faint(0x0B6460),
    warn: rgb(0x8A5200),
    error: rgb(0xB3261E),
    main: rgb(0xFFA585),
};

/// Candlelight on old paper.
pub(super) const CHRISTIANITY: Palette = Palette {
    light: true,
    base: rgb(0xEFE6D4),
    panel: rgb(0xF9F6EF),
    raised: rgb(0xF4EEE3),
    hover: rgb(0xF1E9D9),
    pressed: rgb(0xD7CFBF),
    line: rgb(0xE5DDCC),
    text: rgb(0x110A03),
    text_dim: rgb(0x655F58),
    text_faint: rgb(0x908A83),
    row_alt: rgb(0xF7F2E9),
    accent: rgb(0x7A4A12),
    selected: faint(0x7A4A12),
    warn: rgb(0x8A5200),
    error: rgb(0xB3261E),
    main: rgb(0xF2CF7A),
};

/// A lantern in the evening.
pub(super) const ISLAM: Palette = Palette {
    base: rgb(0x082018),
    panel: rgb(0x132A22),
    raised: rgb(0x233931),
    hover: rgb(0x2E433C),
    pressed: rgb(0x465852),
    line: rgb(0x2B3F38),
    text: rgb(0xFCF7E9),
    text_dim: rgb(0xABAFA3),
    text_faint: rgb(0x6C786E),
    row_alt: rgb(0x1B3129),
    accent: rgb(0xE8C860),
    selected: faint(0xE8C860),
    warn: rgb(0xFFC857),
    error: rgb(0xFF8A80),
    main: rgb(0xE8C860),
    ..DARK
};

/// White and blue.
pub(super) const JUDAISM: Palette = Palette {
    light: true,
    base: rgb(0xDDE7F4),
    panel: rgb(0xF2F6FB),
    raised: rgb(0xE9EFF8),
    hover: rgb(0xE1EAF5),
    pressed: rgb(0xC7D0DC),
    line: rgb(0xD4DEEA),
    text: rgb(0x040B16),
    text_dim: rgb(0x5A6068),
    text_faint: rgb(0x868B93),
    row_alt: rgb(0xEDF3F9),
    accent: rgb(0x1D4FA0),
    selected: faint(0x1D4FA0),
    warn: rgb(0x8A5200),
    error: rgb(0xB3261E),
    main: rgb(0x9CC6FF),
};

/// Saffron and a lotus.
pub(super) const HINDUISM: Palette = Palette {
    light: true,
    base: rgb(0xF8DFC0),
    panel: rgb(0xFCF3E7),
    raised: rgb(0xFAEAD5),
    hover: rgb(0xF9E3C8),
    pressed: rgb(0xDFC9AD),
    line: rgb(0xEED6B8),
    text: rgb(0x170801),
    text_dim: rgb(0x695D54),
    text_faint: rgb(0x93877D),
    row_alt: rgb(0xFBEEDE),
    accent: rgb(0xA33A08),
    selected: faint(0xA33A08),
    warn: rgb(0x8A5200),
    error: rgb(0xB3261E),
    main: rgb(0xFFB347),
};

/// Robes and gold.
pub(super) const BUDDHISM: Palette = Palette {
    base: rgb(0x2A1408),
    panel: rgb(0x341F13),
    raised: rgb(0x412E23),
    hover: rgb(0x4B382E),
    pressed: rgb(0x5F4F46),
    line: rgb(0x48352B),
    text: rgb(0xFFF5E3),
    text_dim: rgb(0xB6A898),
    text_faint: rgb(0x817062),
    row_alt: rgb(0x3A261B),
    accent: rgb(0xFFB938),
    selected: faint(0xFFB938),
    warn: rgb(0xFFC857),
    error: rgb(0xFF8A80),
    main: rgb(0xFFB938),
    ..DARK
};

/// Deep blue and saffron.
pub(super) const SIKHISM: Palette = Palette {
    base: rgb(0x0F1733),
    panel: rgb(0x1A213C),
    raised: rgb(0x293149),
    hover: rgb(0x343B53),
    pressed: rgb(0x4B5166),
    line: rgb(0x313750),
    text: rgb(0xFFF2E2),
    text_dim: rgb(0xAEA8A7),
    text_faint: rgb(0x71707B),
    row_alt: rgb(0x212842),
    accent: rgb(0xFF9F33),
    selected: faint(0xFF9F33),
    warn: rgb(0xFFC857),
    error: rgb(0xFF8A80),
    main: rgb(0xFF9F33),
    ..DARK
};

/// Stars, and nothing behind them.
pub(super) const NO_RELIGION: Palette = Palette {
    base: rgb(0x0E1420),
    panel: rgb(0x191F2A),
    raised: rgb(0x292E39),
    hover: rgb(0x333843),
    pressed: rgb(0x4A4F58),
    line: rgb(0x30353F),
    text: rgb(0xEDF9FF),
    text_dim: rgb(0xA1ABB2),
    text_faint: rgb(0x6A727B),
    row_alt: rgb(0x202631),
    accent: rgb(0x7FD6FF),
    selected: faint(0x7FD6FF),
    warn: rgb(0xFFC857),
    error: rgb(0xFF8A80),
    main: rgb(0x7FD6FF),
    ..DARK
};

/// Yellow and blue.
pub(super) const LIBERALISM: Palette = Palette {
    light: true,
    base: rgb(0xF7EFC4),
    panel: rgb(0xFCF9E9),
    raised: rgb(0xFAF4D8),
    hover: rgb(0xF8F1CB),
    pressed: rgb(0xDED7B0),
    line: rgb(0xEDE5BC),
    text: rgb(0x040B14),
    text_dim: rgb(0x5D6161),
    text_faint: rgb(0x8C8D88),
    row_alt: rgb(0xFBF7E0),
    accent: rgb(0x1E4E8C),
    selected: faint(0x1E4E8C),
    warn: rgb(0x8A5200),
    error: rgb(0xB3261E),
    main: rgb(0xFFD94A),
};

/// Dark blue, as ever.
pub(super) const CONSERVATISM: Palette = Palette {
    base: rgb(0x0E1A2E),
    panel: rgb(0x192437),
    raised: rgb(0x293345),
    hover: rgb(0x333D4E),
    pressed: rgb(0x4A5362),
    line: rgb(0x303A4B),
    text: rgb(0xEFF6FF),
    text_dim: rgb(0xA3ABB8),
    text_faint: rgb(0x6A7483),
    row_alt: rgb(0x202B3E),
    accent: rgb(0x8FBFFF),
    selected: faint(0x8FBFFF),
    warn: rgb(0xFFC857),
    error: rgb(0xFF8A80),
    main: rgb(0x8FBFFF),
    ..DARK
};

/// A red rose.
pub(super) const SOCIAL_DEMOCRACY: Palette = Palette {
    light: true,
    base: rgb(0xF6DADA),
    panel: rgb(0xFCF1F1),
    raised: rgb(0xF9E7E7),
    hover: rgb(0xF7DEDE),
    pressed: rgb(0xDDC4C4),
    line: rgb(0xECD1D1),
    text: rgb(0x180306),
    text_dim: rgb(0x6A595B),
    text_faint: rgb(0x948586),
    row_alt: rgb(0xFAECEC),
    accent: rgb(0xA8142A),
    selected: faint(0xA8142A),
    warn: rgb(0x8A5200),
    error: rgb(0xB3261E),
    main: rgb(0xFF9AA0),
};

/// A meadow with wind in it.
pub(super) const GREEN_POLITICS: Palette = Palette {
    light: true,
    base: rgb(0xDDEBCF),
    panel: rgb(0xF2F7ED),
    raised: rgb(0xE9F2DF),
    hover: rgb(0xE1EDD5),
    pressed: rgb(0xC7D4BA),
    line: rgb(0xD4E2C7),
    text: rgb(0x070F04),
    text_dim: rgb(0x5C6358),
    text_faint: rgb(0x868C81),
    row_alt: rgb(0xEDF5E6),
    accent: rgb(0x2F6B1A),
    selected: faint(0x2F6B1A),
    warn: rgb(0x8A5200),
    error: rgb(0xB3261E),
    main: rgb(0xA6E06A),
};

/// Gold on black.
pub(super) const LIBERTARIANISM: Palette = Palette {
    base: rgb(0x161204),
    panel: rgb(0x201D0F),
    raised: rgb(0x302C20),
    hover: rgb(0x3A372B),
    pressed: rgb(0x504D43),
    line: rgb(0x373327),
    text: rgb(0xFFF9DF),
    text_dim: rgb(0xAFAA94),
    text_faint: rgb(0x75715E),
    row_alt: rgb(0x272417),
    accent: rgb(0xFFD21A),
    selected: faint(0xFFD21A),
    warn: rgb(0xFFC857),
    error: rgb(0xFF8A80),
    main: rgb(0xFFD21A),
    ..DARK
};

/// Red on black.
pub(super) const ANARCHISM: Palette = Palette {
    base: rgb(0x100C0C),
    panel: rgb(0x1B1717),
    raised: rgb(0x2A2727),
    hover: rgb(0x353232),
    pressed: rgb(0x4C4949),
    line: rgb(0x312E2E),
    text: rgb(0xFFEAE8),
    text_dim: rgb(0xAD9E9D),
    text_faint: rgb(0x726766),
    row_alt: rgb(0x221E1E),
    accent: rgb(0xFF7064),
    selected: faint(0xFF7064),
    warn: rgb(0xFFC857),
    error: rgb(0xFF8A80),
    main: rgb(0xFF6A5E),
    ..DARK
};

/// Grey, and a grill.
pub(super) const CENTRISM: Palette = Palette {
    light: true,
    base: rgb(0xDEDEDE),
    panel: rgb(0xF2F2F2),
    raised: rgb(0xE9E9E9),
    hover: rgb(0xE2E2E2),
    pressed: rgb(0xC8C8C8),
    line: rgb(0xD5D5D5),
    text: rgb(0x0A0A0A),
    text_dim: rgb(0x5E5E5E),
    text_faint: rgb(0x878787),
    row_alt: rgb(0xEEEEEE),
    accent: rgb(0x4A4A4A),
    selected: faint(0x4A4A4A),
    warn: rgb(0x8A5200),
    error: rgb(0xB3261E),
    main: rgb(0xC4C4C4),
};

/// Autumn leaves.
pub(super) const FOX: Palette = Palette {
    light: true,
    base: rgb(0xF0DFC6),
    panel: rgb(0xF9F3E9),
    raised: rgb(0xF5EAD9),
    hover: rgb(0xF2E3CD),
    pressed: rgb(0xD8C9B2),
    line: rgb(0xE6D6BE),
    text: rgb(0x180A02),
    text_dim: rgb(0x695E55),
    text_faint: rgb(0x92877E),
    row_alt: rgb(0xF7EEE1),
    accent: rgb(0xA1410C),
    selected: faint(0xA1410C),
    warn: rgb(0x8A5200),
    error: rgb(0xB3261E),
    main: rgb(0xFFB066),
};

/// A moonlit night.
pub(super) const WOLF: Palette = Palette {
    base: rgb(0x0F1522),
    panel: rgb(0x1A202C),
    raised: rgb(0x292F3A),
    hover: rgb(0x343944),
    pressed: rgb(0x4B5059),
    line: rgb(0x313641),
    text: rgb(0xFDF6E3),
    text_dim: rgb(0xABA9A1),
    text_faint: rgb(0x707172),
    row_alt: rgb(0x212733),
    accent: rgb(0xF2C23A),
    selected: faint(0xF2C23A),
    warn: rgb(0xFFC857),
    error: rgb(0xFF8A80),
    main: rgb(0xF2C23A),
    ..DARK
};

/// Pink wool in the dark.
pub(super) const CAT: Palette = Palette {
    base: rgb(0x1F1226),
    panel: rgb(0x291D30),
    raised: rgb(0x382C3E),
    hover: rgb(0x423748),
    pressed: rgb(0x574D5C),
    line: rgb(0x3E3344),
    text: rgb(0xFFEFF4),
    text_dim: rgb(0xB3A4AE),
    text_faint: rgb(0x7A6D7A),
    row_alt: rgb(0x302436),
    accent: rgb(0xFF8FB4),
    selected: faint(0xFF8FB4),
    warn: rgb(0xFFC857),
    error: rgb(0xFF8A80),
    main: rgb(0xFF8FB4),
    ..DARK
};

/// Scales and treasure.
pub(super) const DRAGON: Palette = Palette {
    base: rgb(0x0B1A17),
    panel: rgb(0x162421),
    raised: rgb(0x263331),
    hover: rgb(0x313D3B),
    pressed: rgb(0x485351),
    line: rgb(0x2D3A37),
    text: rgb(0xFEF8E8),
    text_dim: rgb(0xAAACA0),
    text_faint: rgb(0x6E756D),
    row_alt: rgb(0x1D2B28),
    accent: rgb(0xF5CF5A),
    selected: faint(0xF5CF5A),
    warn: rgb(0xFFC857),
    error: rgb(0xFF8A80),
    main: rgb(0xF5CF5A),
    ..DARK
};
