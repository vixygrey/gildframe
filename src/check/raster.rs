//! Raster art: PNG and JPEG colours against the palette's art roles, blends allowed
//! ([check](../../docs/decisions/check.md)).
//!
//! Pixels are counted into bins of 6 bits per channel, each bin is judged once, and
//! off-palette bins are grouped around their most common colours.

use std::io::Cursor;

use super::colour::{Lab, delta_e, lab, lab_of};
use super::{Finding, FindingKind, Position};
use crate::palette::{Hex, Palette};

/// The art roles raster art is judged against (the check decision).
const ART_ROLES: [&str; 7] = [
    "sky-top",
    "sky-bottom",
    "silhouette",
    "ground",
    "moon",
    "accent",
    "petal",
];

/// How far a colour may be from an art colour, or a blend of two, and still be on-palette.
pub const TOLERANCE: f64 = 8.0;
/// The share of the judged pixels an off-palette group must cover to be a finding.
pub const MIN_SHARE: f64 = 0.01;
/// The most pixels an image may have before it is refused, so it can't exhaust memory.
pub const MAX_PIXELS: u64 = 50_000_000;
/// Pixels this transparent or more aren't judged.
const MIN_ALPHA: u8 = 128;

/// The note every raster file carries (the check decision).
pub const NOTE: &str = "raster art is judged for colour only: its petal count, and where the saturated colour is used, are for a person to review";

type Uncheckable = (String, String);

/// The format of a raster file, from its extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Png,
    Jpeg,
}

impl Format {
    /// The format a path's extension names: `.png`, `.jpg` or `.jpeg`, in any case.
    pub fn from_path(path: &std::path::Path) -> Option<Self> {
        let extension = path.extension()?.to_str()?.to_ascii_lowercase();
        match extension.as_str() {
            "png" => Some(Self::Png),
            "jpg" | "jpeg" => Some(Self::Jpeg),
            _ => None,
        }
    }
}

/// Decoded pixels: the size, and straight (not premultiplied) RGBA, row by row.
pub(crate) struct Image {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) rgba: Vec<[u8; 4]>,
}

/// Decodes PNG or JPEG art, refusing an image over the pixel limit from its header.
pub(crate) fn decode(bytes: &[u8], format: Format) -> Result<Image, Uncheckable> {
    match format {
        Format::Png => decode_png(bytes),
        Format::Jpeg => decode_jpeg(bytes),
    }
}

pub(crate) fn check(
    palette: &Palette,
    bytes: &[u8],
    format: Format,
) -> Result<(Vec<Finding>, Vec<String>), Uncheckable> {
    let mut art: Vec<Hex> = Vec::new();
    for role in ART_ROLES {
        for colour in palette.with_role(role) {
            if !art.contains(&colour.value()) {
                art.push(colour.value());
            }
        }
    }
    if art.is_empty() {
        return Err((
            format!(
                "the `{}` palette has none of the art roles raster art is judged against",
                palette.name()
            ),
            format!(
                "give the palette's art colours these roles: {}",
                ART_ROLES.join(", ")
            ),
        ));
    }

    let image = decode(bytes, format)?;
    let judge = Judge::new(&art);

    // Count pixels into bins, remembering each bin's first pixel.
    let mut counts = vec![0u32; 1 << 18];
    let mut first = vec![u32::MAX; 1 << 18];
    let mut judged: u64 = 0;
    for (index, &[r, g, b, a]) in image.rgba.iter().enumerate() {
        if a < MIN_ALPHA {
            continue;
        }
        let bin = (usize::from(r >> 2) << 12) | (usize::from(g >> 2) << 6) | usize::from(b >> 2);
        counts[bin] += 1;
        if first[bin] == u32::MAX {
            first[bin] = index as u32;
        }
        judged += 1;
    }
    let mut notes = vec![NOTE.to_owned()];
    if judged == 0 {
        notes.push("every pixel is mostly transparent, so no colour was judged".to_owned());
        return Ok((Vec::new(), notes));
    }

    // Judge each used bin once, and keep the off-palette ones, most common first.
    let mut off: Vec<(usize, u32, Lab)> = counts
        .iter()
        .enumerate()
        .filter(|(_, count)| **count > 0)
        .filter(|(bin, _)| !judge.on_palette(centre(*bin)))
        .map(|(bin, &count)| (bin, count, lab(centre(bin))))
        .collect();
    off.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));

    // Group off-palette bins around the most common ungrouped one.
    let mut grouped = vec![false; off.len()];
    let mut findings = Vec::new();
    for seed in 0..off.len() {
        if grouped[seed] {
            continue;
        }
        let (bin, _, seed_lab) = off[seed];
        let mut total: u64 = 0;
        for (index, &(_, count, colour)) in off.iter().enumerate() {
            if !grouped[index] && delta_e(seed_lab, colour) <= TOLERANCE {
                grouped[index] = true;
                total += u64::from(count);
            }
        }
        let share = total as f64 / judged as f64;
        if share < MIN_SHARE {
            continue;
        }
        let pixel = first[bin];
        let colour = hex(centre(bin));
        let (nearest, distance) = judge.nearest(seed_lab);
        let name = palette
            .colours()
            .iter()
            .find(|c| c.value() == nearest)
            .map_or_else(
                || nearest.to_string(),
                |c| format!("`{}` ({nearest})", c.name()),
            );
        let percent = (share * 1000.0).round() / 10.0;
        let distance = (distance * 10.0).round() / 10.0;
        findings.push(Finding {
            at: Position::Pixel {
                x: pixel % image.width,
                y: pixel / image.width,
            },
            message: format!(
                "{colour} and colours near it cover {percent}% of the art, and aren't an art colour or a blend of two; the nearest art colour is {name}, ΔE {distance}"
            ),
            fix: "repaint that area in the palette's art colours, or make the art again from `gildframe brief`'s prompt".to_owned(),
            kind: FindingKind::OffPaletteArea {
                colour: colour.to_string(),
                percent_of_image: percent,
                nearest: nearest.to_string(),
                delta_e: distance,
            },
        });
    }
    findings.sort_by_key(|f| f.at);
    Ok((findings, notes))
}

/// Judges colours against the art colours and every blend of two.
struct Judge {
    colours: Vec<(Hex, [f64; 3], Lab)>,
}

impl Judge {
    fn new(art: &[Hex]) -> Self {
        Self {
            colours: art
                .iter()
                .map(|&h| (h, h.rgb().map(f64::from), lab_of(h)))
                .collect(),
        }
    }

    /// Whether an sRGB colour is within the tolerance of an art colour or a blend of two.
    fn on_palette(&self, target: [f64; 3]) -> bool {
        let colour = lab(target);
        if self
            .colours
            .iter()
            .any(|(_, _, c)| delta_e(colour, *c) <= TOLERANCE)
        {
            return true;
        }
        // A blend of two colours mixes them in sRGB, as painting and compositing do; try
        // the mix nearest in sRGB, then a sweep, since ΔE isn't linear in sRGB.
        for (i, (_, one, _)) in self.colours.iter().enumerate() {
            for (_, two, _) in &self.colours[i + 1..] {
                let along = project(target, *one, *two);
                let candidates =
                    std::iter::once(along).chain((0..=20).map(|k| f64::from(k) / 20.0));
                if candidates.into_iter().any(|t| {
                    let mix = [0, 1, 2].map(|c| one[c] + t * (two[c] - one[c]));
                    delta_e(colour, lab(mix)) <= TOLERANCE
                }) {
                    return true;
                }
            }
        }
        false
    }

    /// The nearest art colour, and how far.
    fn nearest(&self, colour: Lab) -> (Hex, f64) {
        self.colours
            .iter()
            .map(|(h, _, c)| (*h, delta_e(colour, *c)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            // Invariant: `check` refuses a palette without art colours before judging.
            .unwrap_or_else(|| unreachable!("judging needs at least one art colour"))
    }
}

/// Where along the line from `one` to `two` the point nearest `target` is, from 0 to 1.
fn project(target: [f64; 3], one: [f64; 3], two: [f64; 3]) -> f64 {
    let d = [0, 1, 2].map(|c| two[c] - one[c]);
    let length = d.iter().map(|v| v * v).sum::<f64>();
    if length == 0.0 {
        return 0.0;
    }
    let dot: f64 = (0..3).map(|c| (target[c] - one[c]) * d[c]).sum();
    (dot / length).clamp(0.0, 1.0)
}

/// The centre of a 6-bit-per-channel bin, in sRGB 0 to 255.
fn centre(bin: usize) -> [f64; 3] {
    [(bin >> 12) & 63, (bin >> 6) & 63, bin & 63].map(|v| (v as f64) * 4.0 + 1.5)
}

fn hex(rgb: [f64; 3]) -> Hex {
    Hex::from_rgb(rgb.map(|c| c.round().clamp(0.0, 255.0) as u8))
}

fn too_large(width: u64, height: u64) -> Uncheckable {
    (
        format!("it is {width} x {height} pixels, more than check judges ({MAX_PIXELS})"),
        "check a smaller copy of the art; mastheads are 2400 x 600".to_owned(),
    )
}

fn decode_png(bytes: &[u8]) -> Result<Image, Uncheckable> {
    let unreadable = |error: png::DecodingError| {
        (
            format!("it isn't a PNG check can read: {error}"),
            "export the art again as PNG".to_owned(),
        )
    };
    let mut decoder = png::Decoder::new_with_limits(
        Cursor::new(bytes),
        png::Limits {
            bytes: (MAX_PIXELS as usize) * 8,
        },
    );
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    // The size is in the header, so an oversized image is refused before anything more is
    // read.
    let header = decoder.read_header_info().map_err(unreadable)?;
    let (width, height) = (header.width, header.height);
    if u64::from(width) * u64::from(height) > MAX_PIXELS {
        return Err(too_large(width.into(), height.into()));
    }
    let mut reader = decoder.read_info().map_err(unreadable)?;
    let size = reader
        .output_buffer_size()
        .ok_or_else(|| too_large(width.into(), height.into()))?;
    let mut buffer = vec![0; size];
    let info = reader.next_frame(&mut buffer).map_err(unreadable)?;
    let samples = &buffer[..info.buffer_size()];
    let rgba: Vec<[u8; 4]> = match info.color_type {
        png::ColorType::Rgba => samples
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| [p[0], p[1], p[2], p[3]])
            .collect(),
        png::ColorType::Rgb => samples
            .as_chunks::<3>()
            .0
            .iter()
            .map(|p| [p[0], p[1], p[2], 255])
            .collect(),
        png::ColorType::GrayscaleAlpha => samples
            .as_chunks::<2>()
            .0
            .iter()
            .map(|p| [p[0], p[0], p[0], p[1]])
            .collect(),
        png::ColorType::Grayscale => samples.iter().map(|&v| [v, v, v, 255]).collect(),
        png::ColorType::Indexed => {
            // `normalize_to_color8` expands palettes to RGB, so the decoder never gives
            // indexed samples back.
            return Err((
                "its colours came back as palette indexes, which check can't read".to_owned(),
                "export the art again as RGB PNG".to_owned(),
            ));
        }
    };
    Ok(Image {
        width,
        height,
        rgba,
    })
}

fn decode_jpeg(bytes: &[u8]) -> Result<Image, Uncheckable> {
    let unreadable = |error: zune_jpeg::errors::DecodeErrors| {
        (
            format!("it isn't a JPEG check can read: {error:?}"),
            "export the art again as JPEG or PNG".to_owned(),
        )
    };
    let mut decoder = zune_jpeg::JpegDecoder::new(Cursor::new(bytes));
    decoder.decode_headers().map_err(unreadable)?;
    let info = decoder.info().ok_or_else(|| {
        (
            "its header doesn't say its size".to_owned(),
            "export the art again as JPEG or PNG".to_owned(),
        )
    })?;
    let (width, height) = (u32::from(info.width), u32::from(info.height));
    if u64::from(width) * u64::from(height) > MAX_PIXELS {
        return Err(too_large(width.into(), height.into()));
    }
    let samples = decoder.decode().map_err(unreadable)?;
    let channels = samples.len() / (width as usize * height as usize).max(1);
    let rgba: Vec<[u8; 4]> = match channels {
        3 => samples
            .as_chunks::<3>()
            .0
            .iter()
            .map(|p| [p[0], p[1], p[2], 255])
            .collect(),
        1 => samples.iter().map(|&v| [v, v, v, 255]).collect(),
        other => {
            return Err((
                format!("it decoded to {other} channels per pixel, which check can't read"),
                "export the art again as RGB JPEG or PNG".to_owned(),
            ));
        }
    };
    Ok(Image {
        width,
        height,
        rgba,
    })
}

#[cfg(test)]
mod tests;
