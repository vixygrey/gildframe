//! `gildframe frame`: a placeholder masthead, code-drawn from a palette
//! ([ADR-0006](../../docs/decisions/0006-placeholder-masthead.md)).
//!
//! It draws the sky, a moon with its halo, the ground band, five or six petals and the
//! text, and borrows no room's motif. The same input always gives the same SVG.

mod metrics;

use std::fmt;
use std::fmt::Write as _;

use crate::check::{Finding, check_svg};
use crate::palette::Palette;
use metrics::{SANS, SERIF, SERIF_ITALIC};

/// What a masthead says.
#[derive(Debug, Clone)]
pub struct Masthead<'a> {
    /// The room's name, such as `Gildframe`.
    pub name: &'a str,
    /// The room, such as `the gallery`.
    pub room: &'a str,
    /// One line about the room.
    pub tagline: &'a str,
    /// The seed for the petals; `None` derives one from the name.
    pub seed: Option<u64>,
}

/// Why a masthead couldn't be drawn.
#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// A piece of text is empty.
    Empty { what: &'static str },
    /// The palette has no colour for these roles.
    MissingRoles { roles: Vec<&'static str> },
    /// These pieces of text reach the moon or the outer 40 px, by this many px.
    TooLong { over: Vec<(&'static str, f64)> },
    /// The drawing fails `gildframe check` against its own palette.
    FailsCheck { findings: Vec<Finding> },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty { what } => write!(f, "the {what} is empty\n  give the {what} some text"),
            Self::MissingRoles { roles } => write!(
                f,
                "the palette has no colour for the role(s) {}\n  add `role=` to the palette's colours for each, as docs/palette.md shows",
                roles.join(", ")
            ),
            Self::TooLong { over } => {
                let parts: Vec<String> = over
                    .iter()
                    .map(|(what, px)| format!("the {what} by {px:.0} px"))
                    .collect();
                write!(
                    f,
                    "the text runs into the moon or the outer 40 px: {}\n  shorten it",
                    parts.join(", ")
                )
            }
            Self::FailsCheck { findings } => {
                write!(
                    f,
                    "the masthead would fail `gildframe check` against this palette:"
                )?;
                for finding in findings {
                    write!(f, "\n  line {}: {}", finding.line, finding.message)?;
                }
                write!(f, "\n  change the palette's colours so the art passes")
            }
        }
    }
}

impl std::error::Error for Error {}

/// The canvas, in px: the master guide's 4:1 masthead.
const WIDTH: f64 = 1200.0;
const HEIGHT: f64 = 300.0;
/// Nothing that matters goes in the outer 40 px.
const MARGIN: f64 = 40.0;

/// The moon, with its halo fading out to its full radius.
const MOON_X: f64 = 1000.0;
const MOON_Y: f64 = 150.0;
const MOON_R: f64 = 105.0;

/// The ground band along the bottom.
const GROUND_TOP: f64 = 268.0;

/// The text block, as the estate's mastheads set it.
const NAME: TextStyle = TextStyle {
    x: 70.0,
    y: 135.0,
    size: 76.0,
    spacing: 2.0,
};
const ROOM: TextStyle = TextStyle {
    x: 74.0,
    y: 178.0,
    size: 24.0,
    spacing: 3.0,
};
const RULE_Y: f64 = 198.0;
const TAGLINE: TextStyle = TextStyle {
    x: 74.0,
    y: 232.0,
    size: 19.0,
    spacing: 0.0,
};

/// A petal: a teardrop about 18 px long before it is scaled.
const PETAL_PATH: &str = "M0 -10 C7 -10 10 -3 0 10 C-10 -3 -7 -10 0 -10 Z";
/// How close two petals' centres may be, in px.
const PETAL_GAP: f64 = 36.0;

struct TextStyle {
    x: f64,
    y: f64,
    size: f64,
    spacing: f64,
}

/// The roles a palette needs for `frame` (ADR-0006).
const ROLES: [&str; 9] = [
    "sky-top",
    "sky-bottom",
    "ground",
    "moon",
    "title",
    "room-title",
    "tagline",
    "petal",
    "accent",
];

/// The seed `frame` uses for a name when no `--seed` is given: FNV-1a over its bytes.
pub fn seed_for(name: &str) -> u64 {
    name.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Draws the masthead as SVG, and checks it against the palette before returning it.
pub fn masthead(palette: &Palette, text: &Masthead) -> Result<String, Error> {
    for (what, value) in [
        ("name", text.name),
        ("room", text.room),
        ("tagline", text.tagline),
    ] {
        if value.trim().is_empty() {
            return Err(Error::Empty { what });
        }
    }

    let missing: Vec<&'static str> = ROLES
        .into_iter()
        .filter(|role| palette.with_role(role).next().is_none())
        .collect();
    if !missing.is_empty() {
        return Err(Error::MissingRoles { roles: missing });
    }
    let colour = |role: &str| {
        palette
            .with_role(role)
            .next()
            .map(|c| c.value())
            // Invariant: every role in ROLES was found above.
            .unwrap_or_else(|| unreachable!("role {role} was checked"))
    };

    let name_end = NAME.x + SERIF.width(text.name, NAME.size, NAME.spacing);
    let room_end = ROOM.x + SERIF_ITALIC.width(text.room, ROOM.size, ROOM.spacing);
    let tagline_width = SANS.width(text.tagline, TAGLINE.size, TAGLINE.spacing);
    let tagline_end = TAGLINE.x + tagline_width;
    let limit = MOON_X - MOON_R - MARGIN;
    let over: Vec<(&'static str, f64)> = [
        ("name", name_end),
        ("room", room_end),
        ("tagline", tagline_end),
    ]
    .into_iter()
    .filter(|(_, end)| *end > limit)
    .map(|(what, end)| (what, end - limit))
    .collect();
    if !over.is_empty() {
        return Err(Error::TooLong { over });
    }
    let text_end = name_end.max(room_end).max(tagline_end);

    let seed = text.seed.unwrap_or_else(|| seed_for(text.name));
    let mut random = SplitMix64(seed);
    let petal_count = palette
        .rules()
        .petals
        .map_or(5, |p| p.min + random.below(p.max - p.min + 1));
    let petals = place_petals(&mut random, petal_count, text_end);

    let mut svg = String::new();
    // Each line of the SVG, ended with a newline.
    let line = |svg: &mut String, args: fmt::Arguments| {
        svg.write_fmt(args)
            .unwrap_or_else(|_| unreachable!("writing to a String can't fail"));
        svg.push('\n');
    };
    line(
        &mut svg,
        format_args!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}" role="img" aria-labelledby="title">"#,
            w = WIDTH,
            h = HEIGHT
        ),
    );
    line(
        &mut svg,
        format_args!(
            "<!-- Drawn by gildframe frame with the `{}` palette and seed {seed}. -->",
            escape(palette.name().as_str())
        ),
    );
    line(
        &mut svg,
        format_args!(
            r#"<title id="title">{}, {}</title>"#,
            escape(text.name),
            escape(text.room)
        ),
    );
    line(&mut svg, format_args!("<defs>"));
    line(
        &mut svg,
        format_args!(
            r#"<linearGradient id="sky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{}"/><stop offset="1" stop-color="{}"/></linearGradient>"#,
            colour("sky-top"),
            colour("sky-bottom")
        ),
    );
    let moon = colour("moon");
    line(
        &mut svg,
        format_args!(
            r#"<radialGradient id="moon" cx=".5" cy=".5" r=".5"><stop offset="0" stop-color="{moon}"/><stop offset=".7" stop-color="{moon}"/><stop offset="1" stop-color="{moon}" stop-opacity="0"/></radialGradient>"#
        ),
    );
    line(
        &mut svg,
        format_args!(
            r#"<path id="petal" d="{PETAL_PATH}" fill="{}"/>"#,
            colour("petal")
        ),
    );
    line(&mut svg, format_args!("</defs>"));
    line(
        &mut svg,
        format_args!(r#"<rect width="{WIDTH}" height="{HEIGHT}" fill="url(#sky)"/>"#),
    );
    line(
        &mut svg,
        format_args!(r#"<circle cx="{MOON_X}" cy="{MOON_Y}" r="{MOON_R}" fill="url(#moon)"/>"#),
    );
    line(
        &mut svg,
        format_args!(
            r#"<rect y="{GROUND_TOP}" width="{WIDTH}" height="{}" fill="{}"/>"#,
            HEIGHT - GROUND_TOP,
            colour("ground")
        ),
    );
    for petal in &petals {
        let opacity = if petal.opacity < 1.0 {
            format!(r#" opacity="{}""#, num(petal.opacity))
        } else {
            String::new()
        };
        line(
            &mut svg,
            format_args!(
                r##"<use href="#petal" transform="translate({} {}) rotate({}) scale({})"{opacity}/>"##,
                num(petal.x),
                num(petal.y),
                num(petal.angle),
                num(petal.scale)
            ),
        );
    }
    line(
        &mut svg,
        format_args!(
            r#"<text x="{}" y="{}" font-family="Liberation Serif, serif" font-size="{}" letter-spacing="{}" fill="{}">{}</text>"#,
            NAME.x,
            NAME.y,
            NAME.size,
            NAME.spacing,
            colour("title"),
            escape(text.name)
        ),
    );
    line(
        &mut svg,
        format_args!(
            r#"<text x="{}" y="{}" font-family="Liberation Serif, serif" font-size="{}" font-style="italic" letter-spacing="{}" fill="{}">{}</text>"#,
            ROOM.x,
            ROOM.y,
            ROOM.size,
            ROOM.spacing,
            colour("room-title"),
            escape(text.room)
        ),
    );
    line(
        &mut svg,
        format_args!(
            r#"<line x1="{}" y1="{RULE_Y}" x2="{}" y2="{RULE_Y}" stroke="{}" stroke-width="2"/>"#,
            TAGLINE.x,
            num(tagline_end),
            colour("accent")
        ),
    );
    line(
        &mut svg,
        format_args!(
            r#"<text x="{}" y="{}" font-family="Liberation Sans, sans-serif" font-size="{}" fill="{}">{}</text>"#,
            TAGLINE.x,
            TAGLINE.y,
            TAGLINE.size,
            colour("tagline"),
            escape(text.tagline)
        ),
    );
    line(&mut svg, format_args!("</svg>"));

    // `frame` never prints art that `check` fails against the same palette.
    match check_svg(palette, &svg) {
        Ok((findings, _)) if findings.is_empty() => Ok(svg),
        Ok((findings, _)) => Err(Error::FailsCheck { findings }),
        // Invariant: frame writes well-formed SVG with no stylesheet and no `<use>` loop,
        // which the tests hold.
        Err((message, _)) => unreachable!("frame wrote SVG check can't read: {message}"),
    }
}

/// One petal's placement.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Petal {
    x: f64,
    y: f64,
    angle: f64,
    scale: f64,
    opacity: f64,
}

/// Places petals in the open sky between the text and the moon, and, when that gap is
/// narrow, in the band above the name too; never in the outer 40 px, the moon, the
/// ground band, or the text block.
fn place_petals(random: &mut SplitMix64, count: u32, text_end: f64) -> Vec<Petal> {
    let between = (
        text_end + 30.0,
        MOON_X - MOON_R - 25.0,
        50.0,
        GROUND_TOP - 25.0,
    );
    let above = (MARGIN + 20.0, MOON_X - MOON_R - 25.0, MARGIN + 10.0, 72.0);
    let zones: Vec<(f64, f64, f64, f64)> = if between.1 - between.0 >= 120.0 {
        vec![between]
    } else if between.1 > between.0 {
        vec![between, above]
    } else {
        vec![above]
    };
    let mut petals: Vec<Petal> = Vec::new();
    for _ in 0..count {
        // Try spread-out spots first; if none is free, take the last one tried, so the
        // count is always kept, and only the spacing gives.
        let mut spot = (0.0, 0.0);
        for _ in 0..200 {
            let zone = zones[random.below(zones.len() as u32) as usize];
            spot = (
                random.between(zone.0, zone.1),
                random.between(zone.2, zone.3),
            );
            if petals
                .iter()
                .all(|p| (p.x - spot.0).hypot(p.y - spot.1) >= PETAL_GAP)
            {
                break;
            }
        }
        petals.push(Petal {
            x: round(spot.0),
            y: round(spot.1),
            angle: round(random.between(0.0, 360.0)),
            scale: round(random.between(1.2, 1.8)),
            opacity: round(random.between(0.75, 1.0).min(1.0)),
        });
    }
    petals
}

/// SplitMix64: a small, fixed generator, so a dependency update never moves a room's
/// petals (ADR-0006).
struct SplitMix64(u64);

impl SplitMix64 {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// A number in `0..n`.
    fn below(&mut self, n: u32) -> u32 {
        (self.next() % u64::from(n.max(1))) as u32
    }

    /// A number in `low..high`.
    fn between(&mut self, low: f64, high: f64) -> f64 {
        let unit = (self.next() >> 11) as f64 / (1u64 << 53) as f64;
        low + unit * (high - low)
    }
}

/// Rounds to one decimal place, so the SVG reads cleanly.
fn round(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}

/// A number as SVG writes it: no trailing `.0`.
fn num(value: f64) -> String {
    let rounded = round(value);
    if rounded.fract() == 0.0 {
        format!("{rounded:.0}")
    } else {
        format!("{rounded:.1}")
    }
}

/// Text made safe for XML content and attribute values.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

#[cfg(test)]
mod tests;
