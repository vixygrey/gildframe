//! Advance widths for printable ASCII in the faces `frame` sets text in (the frame decision).
//!
//! Measured from the Liberation Fonts 2.1.5 TTF release (`liberation-fonts-ttf-2.1.5.tar.gz`,
//! SHA-256 `7191c669bf38899f73a2094ed00f7b800553364f90e2637010a69c0e268f25d0`) with fontTools
//! 4.60.1, reading each face's `hmtx` width for the glyph its `cmap` maps U+0020 to U+007E
//! to. They are identical to Arial, Times New Roman and Times New Roman Italic, which
//! Liberation is metric-compatible with. Every face has 2048 units per em. The faces are
//! bundled in `fonts/`, and a test holds these tables equal to them (the render decision).

/// Font units per em, for every face here.
const UNITS_PER_EM: f64 = 2048.0;

/// A face: its widths for U+0020 to U+007E, and its widest glyph, which stands in for any
/// other character so text is never measured short.
pub struct Face {
    ascii: [u16; 95],
    widest: u16,
    /// How far the face rises above and falls below the baseline, from its `hhea` table.
    ascent: u16,
    descent: u16,
}

pub const SANS: Face = Face {
    ascii: [
        569, 569, 727, 1139, 1139, 1821, 1366, 391, 682, 682, 797, 1196, 569, 682, 569, 569, 1139,
        1139, 1139, 1139, 1139, 1139, 1139, 1139, 1139, 1139, 569, 569, 1196, 1196, 1196, 1139,
        2079, 1366, 1366, 1479, 1479, 1366, 1251, 1593, 1479, 569, 1024, 1366, 1139, 1706, 1479,
        1593, 1366, 1593, 1479, 1366, 1251, 1479, 1366, 1933, 1366, 1366, 1251, 569, 569, 569, 961,
        1139, 682, 1139, 1139, 1024, 1139, 1139, 569, 1139, 1139, 455, 455, 1024, 455, 1706, 1139,
        1139, 1139, 1139, 682, 1024, 569, 1139, 1024, 1479, 1024, 1024, 1024, 684, 532, 684, 1196,
    ],
    widest: 2740,
    ascent: 1854,
    descent: 434,
};

pub const SERIF: Face = Face {
    ascii: [
        512, 682, 836, 1024, 1024, 1706, 1593, 369, 682, 682, 1024, 1155, 512, 682, 512, 569, 1024,
        1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 569, 569, 1155, 1155, 1155, 909,
        1886, 1479, 1366, 1366, 1479, 1251, 1139, 1479, 1479, 682, 797, 1479, 1251, 1821, 1479,
        1479, 1139, 1479, 1366, 1139, 1251, 1479, 1479, 1933, 1479, 1479, 1251, 682, 569, 682, 961,
        1024, 682, 909, 1024, 909, 1024, 909, 682, 1024, 1024, 569, 569, 1024, 569, 1593, 1024,
        1024, 1024, 1024, 682, 797, 569, 1024, 1024, 1479, 1024, 1024, 909, 983, 410, 983, 1108,
    ],
    widest: 2730,
    ascent: 1825,
    descent: 443,
};

pub const SERIF_ITALIC: Face = Face {
    ascii: [
        512, 682, 860, 1024, 1024, 1706, 1593, 438, 682, 682, 1024, 1382, 512, 682, 512, 569, 1024,
        1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 682, 682, 1382, 1382, 1382, 1024,
        1884, 1251, 1251, 1366, 1479, 1251, 1251, 1479, 1479, 682, 909, 1366, 1139, 1706, 1366,
        1479, 1251, 1479, 1251, 1024, 1139, 1479, 1251, 1706, 1251, 1139, 1139, 797, 569, 797, 864,
        1024, 682, 1024, 1024, 909, 1024, 909, 569, 1024, 1024, 569, 569, 909, 569, 1479, 1024,
        1024, 1024, 1024, 797, 797, 569, 1024, 909, 1366, 909, 909, 797, 819, 563, 819, 1108,
    ],
    widest: 2618,
    ascent: 1825,
    descent: 443,
};

impl Face {
    /// How far text at `size` px rises above its baseline and falls below it, in px.
    pub fn extent(&self, size: f64) -> (f64, f64) {
        (
            f64::from(self.ascent) / UNITS_PER_EM * size,
            f64::from(self.descent) / UNITS_PER_EM * size,
        )
    }

    /// The width of `text` at `size` px, with `letter_spacing` px after every character, as
    /// SVG's `letter-spacing` adds it.
    pub fn width(&self, text: &str, size: f64, letter_spacing: f64) -> f64 {
        text.chars()
            .map(|c| {
                let units = u32::from(c)
                    .checked_sub(32)
                    .and_then(|i| self.ascii.get(i as usize))
                    .copied()
                    .unwrap_or(self.widest);
                f64::from(units) / UNITS_PER_EM * size + letter_spacing
            })
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ascii_widths_scale_with_size() {
        // "a" is 1139 units in Liberation Sans: 11.12 px at 20 px.
        assert!((SANS.width("a", 20.0, 0.0) - 1139.0 / 2048.0 * 20.0).abs() < 1e-9);
        assert!((SANS.width("aa", 20.0, 3.0) - (2.0 * 1139.0 / 2048.0 * 20.0 + 6.0)).abs() < 1e-9);
    }

    #[test]
    fn the_tables_are_the_bundled_faces_own_widths() {
        for ((name, data), face) in crate::render::FACES
            .iter()
            .zip([&SERIF, &SERIF_ITALIC, &SANS])
        {
            let font = ttf_parser::Face::parse(data, 0).expect("a bundled face parses");
            assert_eq!(font.units_per_em(), 2048, "{name}");
            for (i, &width) in face.ascii.iter().enumerate() {
                let c = char::from(32 + i as u8);
                let glyph = font.glyph_index(c).expect("ASCII is in every face");
                assert_eq!(font.glyph_hor_advance(glyph), Some(width), "{name} {c:?}");
            }
            let widest = (0..font.number_of_glyphs())
                .filter_map(|id| font.glyph_hor_advance(ttf_parser::GlyphId(id)))
                .max();
            assert_eq!(widest, Some(face.widest), "{name}");
            assert_eq!(font.ascender(), face.ascent as i16, "{name} ascent");
            assert_eq!(font.descender(), -(face.descent as i16), "{name} descent");
        }
    }

    #[test]
    fn other_characters_count_as_the_widest_glyph() {
        assert!((SERIF.width("é", 2048.0, 0.0) - 2730.0).abs() < 1e-9);
        assert!((SERIF_ITALIC.width("\u{7f}", 2048.0, 0.0) - 2618.0).abs() < 1e-9);
    }
}
