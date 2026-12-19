//! Theme files: every `#RRGGBB` or `#RRGGBBAA` must be a palette colour (the check decision).
//!
//! Colours written any other way aren't seen, and contrast isn't judged here: a theme file
//! doesn't say which colour sits on which.

use super::{Finding, Position, in_palette, off_palette, position};
use crate::palette::{Hex, Palette};

pub(super) fn check(palette: &Palette, text: &str) -> Vec<Finding> {
    let bytes = text.as_bytes();
    let mut findings = Vec::new();
    let mut at = 0;
    while let Some(found) = text[at..].find('#') {
        let start = at + found;
        let digits = bytes[start + 1..]
            .iter()
            .take_while(|b| b.is_ascii_hexdigit())
            .count();
        at = start + 1 + digits;
        if digits != 6 && digits != 8 {
            continue;
        }
        // A colour ends at the digits: `#C2185Bx` is part of a longer word, not a colour.
        if bytes
            .get(at)
            .is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_')
        {
            continue;
        }
        let written = &text[start..at];
        // With eight digits, the last two are alpha, which isn't compared.
        let rgb: [u8; 3] = std::array::from_fn(|i| {
            let pair = &written[1 + 2 * i..3 + 2 * i];
            // Invariant: `pair` is two ASCII hex digits, checked above, so it always parses.
            u8::from_str_radix(pair, 16).expect("two hex digits")
        });
        let colour = Hex::from_rgb(rgb);
        if !in_palette(palette, colour) {
            let (line, column) = position(text, start);
            findings.push(off_palette(
                Position::Text { line, column },
                colour,
                written,
                palette,
            ));
        }
    }
    findings
}
