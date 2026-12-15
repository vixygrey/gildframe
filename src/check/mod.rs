//! `gildframe check`: judges SVG art and theme files against a palette
//! ([ADR-0004](../../docs/decisions/0004-check.md)).
//!
//! Each file gets its findings (rule breaks, with a position and a fix) and its notes (what
//! couldn't be judged, and why). A file that can't be checked at all is an error.

mod colour;
mod contrast;
mod geometry;
mod raster;
mod svg;
mod theme;

use std::fmt;
use std::path::Path;

use serde::Serialize;

use crate::palette::{Hex, Palette};

/// How `check` judged a file, from its extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FileKind {
    /// A `.svg` file, judged as art.
    Svg,
    /// Any other UTF-8 text file, judged as a theme.
    Theme,
    /// A `.png`, `.jpg` or `.jpeg` file, judged as raster art (ADR-0009).
    Raster,
}

/// Where a finding is: a 1-based line and column in a text file, or a pixel, counting from
/// 0 at the top left, in raster art (ADR-0009).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(untagged)]
pub enum Position {
    Text { line: usize, column: usize },
    Pixel { x: u32, y: u32 },
}

impl fmt::Display for Position {
    /// `LINE:COLUMN`, or `(x, y)`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Text { line, column } => write!(f, "{line}:{column}"),
            Self::Pixel { x, y } => write!(f, "({x}, {y})"),
        }
    }
}

/// One rule break, and where it is.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Finding {
    #[serde(flatten)]
    pub at: Position,
    /// What is wrong, typed.
    #[serde(flatten)]
    pub kind: FindingKind,
    /// What is wrong, as a sentence.
    pub message: String,
    /// What to do about it.
    pub fix: String,
}

/// What is wrong.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum FindingKind {
    /// A colour that isn't in the palette.
    OffPalette {
        /// The colour, as `#RRGGBB`.
        colour: String,
        /// The colour as the file writes it.
        written: String,
    },
    /// More or fewer petals than the palette's `petals` rule allows.
    PetalCount { found: usize, min: u32, max: u32 },
    /// The saturated colour as the fill of text.
    SaturatedTextFill { colour: String },
    /// The saturated colour as the fill of a shape larger than small accents allow.
    SaturatedLargeFill {
        colour: String,
        /// The shape's share of the canvas, in percent.
        percent_of_canvas: f64,
    },
    /// A colour, and colours near it, covering part of raster art, that isn't an art colour
    /// or a blend of two (ADR-0009).
    OffPaletteArea {
        /// The group's most common colour, as `#RRGGBB`.
        colour: String,
        /// How much of the judged image the group covers, in percent.
        percent_of_image: f64,
        /// The nearest art colour, as `#RRGGBB`.
        nearest: String,
        /// How far the colour is from it, in CIEDE2000 ΔE.
        delta_e: f64,
    },
    /// Text whose colour doesn't contrast enough with the background.
    Contrast {
        text: String,
        background: String,
        /// The measured ratio, against whichever background colour is worse.
        ratio: f64,
        /// The ratio WCAG AA requires for this text's size.
        required: f64,
    },
}

/// One file's result.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FileReport {
    pub path: String,
    pub kind: FileKind,
    pub findings: Vec<Finding>,
    /// What couldn't be judged in this file, and why.
    pub notes: Vec<String>,
}

/// A file `check` couldn't judge at all.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FileError {
    pub path: String,
    /// What went wrong.
    pub message: String,
    /// What to do about it.
    pub fix: String,
}

/// Everything `check` found.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Report {
    /// The palette's name.
    pub palette: String,
    pub files: Vec<FileReport>,
    pub errors: Vec<FileError>,
}

impl Report {
    /// How many findings, across every file.
    pub fn finding_count(&self) -> usize {
        self.files.iter().map(|file| file.findings.len()).sum()
    }

    /// 0 when every file passes, 1 when there are findings, 2 when a file couldn't be
    /// checked (ADR-0004).
    pub fn exit_status(&self) -> u8 {
        if !self.errors.is_empty() {
            2
        } else if self.finding_count() > 0 {
            1
        } else {
            0
        }
    }

    /// The report as JSON, for `--json`; `docs/check.schema.json` describes it.
    pub fn to_json(&self) -> String {
        // Invariant: every field is a string, number, bool or list of them, and floats are
        // finite (ratios and percentages of finite inputs), so serializing can't fail.
        serde_json::to_string_pretty(self)
            .unwrap_or_else(|error| panic!("the check report didn't serialize: {error}"))
    }

    /// The findings and notes, as plain text, for standard output.
    pub fn findings_text(&self) -> String {
        let mut out = String::new();
        for file in &self.files {
            for finding in &file.findings {
                let at = match finding.at {
                    Position::Text { .. } => format!("{}:{}", file.path, finding.at),
                    Position::Pixel { .. } => format!("{} {}", file.path, finding.at),
                };
                out.push_str(&format!("{at}: {}\n  {}\n", finding.message, finding.fix));
            }
            for note in &file.notes {
                out.push_str(&format!("{}: note: {note}\n", file.path));
            }
        }
        out
    }

    /// The errors and the summary line, as plain text, for standard error.
    pub fn summary_text(&self) -> String {
        let mut out = String::new();
        for error in &self.errors {
            out.push_str(&format!(
                "{}: can't check: {}\n  {}\n",
                error.path, error.message, error.fix
            ));
        }
        let files = self.files.len() + self.errors.len();
        let findings = self.finding_count();
        let failing = self.files.iter().filter(|f| !f.findings.is_empty()).count();
        out.push_str(&match (findings, self.errors.len()) {
            (0, 0) => format!(
                "check: {files} file(s) pass, against the `{}` palette\n",
                self.palette
            ),
            (_, 0) => format!(
                "check: {findings} finding(s) in {failing} of {files} file(s), against the `{}` palette\n",
                self.palette
            ),
            (_, errors) => format!(
                "check: {findings} finding(s), and {errors} of {files} file(s) couldn't be checked, against the `{}` palette\n",
                self.palette
            ),
        });
        out
    }
}

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.findings_text(), self.summary_text())
    }
}

/// Judges SVG source as art, without reading a file: its findings and notes, or why it
/// can't be checked (what is wrong, and what to do).
pub fn check_svg(
    palette: &Palette,
    text: &str,
) -> Result<(Vec<Finding>, Vec<String>), (String, String)> {
    svg::check(palette, text)
}

/// Checks each file against `palette`.
pub fn check(palette: &Palette, paths: &[impl AsRef<Path>]) -> Report {
    let mut report = Report {
        palette: palette.name().to_string(),
        files: Vec::new(),
        errors: Vec::new(),
    };
    for path in paths {
        let path = path.as_ref();
        let shown = path.display().to_string();
        match check_file(palette, path, &shown) {
            Ok(file) => report.files.push(file),
            Err((message, fix)) => report.errors.push(FileError {
                path: shown,
                message,
                fix,
            }),
        }
    }
    report
}

fn check_file(palette: &Palette, path: &Path, shown: &str) -> Result<FileReport, (String, String)> {
    let bytes = std::fs::read(path).map_err(|error| {
        (
            format!("can't read it: {error}"),
            "check the path, and that it is a readable file".to_owned(),
        )
    })?;
    let extension = path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase);
    let raster = match extension.as_deref() {
        Some("png") => Some(raster::Format::Png),
        Some("jpg" | "jpeg") => Some(raster::Format::Jpeg),
        _ => None,
    };
    if let Some(format) = raster {
        let (findings, notes) = raster::check(palette, &bytes, format)?;
        return Ok(FileReport {
            path: shown.to_owned(),
            kind: FileKind::Raster,
            findings,
            notes,
        });
    }
    let text = String::from_utf8(bytes).map_err(|_| {
        (
            "it isn't UTF-8 text".to_owned(),
            "check reads SVG and raster art (PNG, JPEG) and text theme files; give the file one of those extensions if it is one"
                .to_owned(),
        )
    })?;
    let is_svg = path
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("svg"));
    let (kind, findings, notes) = if is_svg {
        let (findings, notes) = svg::check(palette, &text)?;
        (FileKind::Svg, findings, notes)
    } else {
        (FileKind::Theme, theme::check(palette, &text), Vec::new())
    };
    Ok(FileReport {
        path: shown.to_owned(),
        kind,
        findings,
        notes,
    })
}

/// Whether `colour` is one of the palette's colours.
fn in_palette(palette: &Palette, colour: Hex) -> bool {
    palette.colours().iter().any(|c| c.value() == colour)
}

/// The finding for an off-palette colour, written as `written`.
fn off_palette(at: Position, colour: Hex, written: &str, palette: &Palette) -> Finding {
    Finding {
        at,
        kind: FindingKind::OffPalette {
            colour: colour.to_string(),
            written: written.to_owned(),
        },
        message: format!(
            "`{written}` isn't a colour in the `{}` palette",
            palette.name()
        ),
        fix: format!(
            "use one of the palette's colours; the closest is {}",
            closest(palette, colour)
        ),
    }
}

/// The palette colour nearest `colour`, by distance in RGB, as `name (#RRGGBB)`.
fn closest(palette: &Palette, colour: Hex) -> String {
    let distance = |other: Hex| {
        colour
            .rgb()
            .iter()
            .zip(other.rgb())
            .map(|(a, b)| (i32::from(*a) - i32::from(b)).pow(2))
            .sum::<i32>()
    };
    palette
        .colours()
        .iter()
        .min_by_key(|c| distance(c.value()))
        .map_or_else(String::new, |c| format!("`{}` ({})", c.name(), c.value()))
}

/// The 1-based line and character column of a byte offset in `text`.
fn position(text: &str, offset: usize) -> (usize, usize) {
    let before = &text[..offset.min(text.len())];
    let line_start = before.rfind('\n').map_or(0, |at| at + 1);
    (
        before.matches('\n').count() + 1,
        before[line_start..].chars().count() + 1,
    )
}

#[cfg(test)]
mod tests;
