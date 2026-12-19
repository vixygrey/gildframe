//! Colour difference: sRGB to CIELAB (D65), and CIEDE2000 ΔE, as the check decision judges raster
//! art with.

use crate::palette::Hex;

/// A colour in CIELAB, D65 white.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lab {
    pub l: f64,
    pub a: f64,
    pub b: f64,
}

/// An sRGB colour, each channel 0 to 255, possibly between whole values.
pub fn lab([r, g, b]: [f64; 3]) -> Lab {
    let linear = |c: f64| {
        let c = c / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let (r, g, b) = (linear(r), linear(g), linear(b));
    // sRGB to XYZ, D65, normalised by the white point.
    let x = (0.412_456_4 * r + 0.357_576_1 * g + 0.180_437_5 * b) / 0.950_47;
    let y = 0.212_672_9 * r + 0.715_152_2 * g + 0.072_175_0 * b;
    let z = (0.019_333_9 * r + 0.119_192_0 * g + 0.950_304_1 * b) / 1.088_83;
    let f = |t: f64| {
        if t > 216.0 / 24_389.0 {
            t.cbrt()
        } else {
            (24_389.0 / 27.0 * t + 16.0) / 116.0
        }
    };
    let (fx, fy, fz) = (f(x), f(y), f(z));
    Lab {
        l: 116.0 * fy - 16.0,
        a: 500.0 * (fx - fy),
        b: 200.0 * (fy - fz),
    }
}

/// A palette colour in CIELAB.
pub fn lab_of(colour: Hex) -> Lab {
    lab(colour.rgb().map(f64::from))
}

/// CIEDE2000 colour difference, with the usual weights (kL = kC = kH = 1).
pub fn delta_e(one: Lab, two: Lab) -> f64 {
    use std::f64::consts::PI;
    let deg = |r: f64| r * 180.0 / PI;
    let rad = |d: f64| d * PI / 180.0;

    let c1 = one.a.hypot(one.b);
    let c2 = two.a.hypot(two.b);
    let c_mean = (c1 + c2) / 2.0;
    let g = 0.5 * (1.0 - (c_mean.powi(7) / (c_mean.powi(7) + 25f64.powi(7))).sqrt());
    let a1 = (1.0 + g) * one.a;
    let a2 = (1.0 + g) * two.a;
    let c1p = a1.hypot(one.b);
    let c2p = a2.hypot(two.b);
    let hue = |b: f64, a: f64| {
        if a == 0.0 && b == 0.0 {
            0.0
        } else {
            deg(b.atan2(a)).rem_euclid(360.0)
        }
    };
    let h1p = hue(one.b, a1);
    let h2p = hue(two.b, a2);

    let dl = two.l - one.l;
    let dc = c2p - c1p;
    let dh_angle = if c1p * c2p == 0.0 {
        0.0
    } else if (h2p - h1p).abs() <= 180.0 {
        h2p - h1p
    } else if h2p - h1p > 180.0 {
        h2p - h1p - 360.0
    } else {
        h2p - h1p + 360.0
    };
    let dh = 2.0 * (c1p * c2p).sqrt() * (rad(dh_angle) / 2.0).sin();

    let l_mean = (one.l + two.l) / 2.0;
    let cp_mean = (c1p + c2p) / 2.0;
    let hp_mean = if c1p * c2p == 0.0 {
        h1p + h2p
    } else if (h1p - h2p).abs() <= 180.0 {
        (h1p + h2p) / 2.0
    } else if h1p + h2p < 360.0 {
        (h1p + h2p + 360.0) / 2.0
    } else {
        (h1p + h2p - 360.0) / 2.0
    };
    let t = 1.0 - 0.17 * rad(hp_mean - 30.0).cos()
        + 0.24 * rad(2.0 * hp_mean).cos()
        + 0.32 * rad(3.0 * hp_mean + 6.0).cos()
        - 0.20 * rad(4.0 * hp_mean - 63.0).cos();
    let d_theta = 30.0 * (-((hp_mean - 275.0) / 25.0).powi(2)).exp();
    let rc = 2.0 * (cp_mean.powi(7) / (cp_mean.powi(7) + 25f64.powi(7))).sqrt();
    let sl = 1.0 + 0.015 * (l_mean - 50.0).powi(2) / (20.0 + (l_mean - 50.0).powi(2)).sqrt();
    let sc = 1.0 + 0.045 * cp_mean;
    let sh = 1.0 + 0.015 * cp_mean * t;
    let rt = -(2.0 * rad(d_theta)).sin() * rc;

    ((dl / sl).powi(2) + (dc / sc).powi(2) + (dh / sh).powi(2) + rt * (dc / sc) * (dh / sh)).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lab3(l: f64, a: f64, b: f64) -> Lab {
        Lab { l, a, b }
    }

    #[test]
    fn matches_sharmas_published_test_pairs() {
        // G. Sharma, W. Wu, E. N. Dalal, "The CIEDE2000 Color-Difference Formula:
        // Implementation Notes, Supplementary Test Data, and Mathematical Observations"
        // (2005): pairs 1, 7, 17 and 25 of the supplementary data.
        for (one, two, expected) in [
            (
                lab3(50.0, 2.6772, -79.7751),
                lab3(50.0, 0.0, -82.7485),
                2.0425,
            ),
            (lab3(50.0, 0.0, 0.0), lab3(50.0, -1.0, 2.0), 2.3669),
            (lab3(50.0, 2.5, 0.0), lab3(73.0, 25.0, -18.0), 27.1492),
            (
                lab3(60.2574, -34.0099, 36.2677),
                lab3(60.4626, -34.1751, 39.4387),
                1.2644,
            ),
        ] {
            let measured = delta_e(one, two);
            assert!(
                (measured - expected).abs() < 1e-4,
                "{one:?} {two:?}: {measured}"
            );
            assert!((delta_e(two, one) - expected).abs() < 1e-4, "symmetric");
        }
    }

    #[test]
    fn white_and_black_are_at_the_ends_of_lightness() {
        let white = lab([255.0, 255.0, 255.0]);
        let black = lab([0.0, 0.0, 0.0]);
        assert!((white.l - 100.0).abs() < 1e-3 && white.a.abs() < 1e-2 && white.b.abs() < 1e-2);
        assert!(black.l.abs() < 1e-9);
    }
}
