//! WCAG 2.1 contrast: relative luminance, and the ratio between two colours.

use crate::palette::Hex;

/// The contrast WCAG AA requires for normal text.
pub const NORMAL_TEXT: f64 = 4.5;
/// The contrast WCAG AA requires for large text.
pub const LARGE_TEXT: f64 = 3.0;

/// A colour's relative luminance, from 0 (black) to 1 (white).
pub fn luminance(colour: Hex) -> f64 {
    let [r, g, b] = colour.rgb().map(|channel| {
        let c = f64::from(channel) / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    });
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// The contrast ratio between two colours, from 1 to 21, whichever is lighter.
pub fn ratio(a: Hex, b: Hex) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    let (lighter, darker) = if la >= lb { (la, lb) } else { (lb, la) };
    (lighter + 0.05) / (darker + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(text: &str) -> Hex {
        Hex::parse(text).expect("a valid colour")
    }

    #[test]
    fn black_on_white_is_21_to_1() {
        assert!((ratio(hex("#000000"), hex("#FFFFFF")) - 21.0).abs() < 1e-9);
        assert!((ratio(hex("#FFFFFF"), hex("#000000")) - 21.0).abs() < 1e-9);
    }

    #[test]
    fn a_colour_on_itself_is_1_to_1() {
        assert!((ratio(hex("#C2185B"), hex("#C2185B")) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn matches_a_published_value() {
        // #777777 on white is 4.48:1, just under AA for normal text.
        let measured = ratio(hex("#777777"), hex("#FFFFFF"));
        assert!((measured - 4.48).abs() < 0.01, "measured {measured}");
    }
}
