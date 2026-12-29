//! `gildframe frame`: a placeholder masthead, code-drawn from a palette
//! ([frame](../../docs/decisions/frame.md)).
//!
//! It draws, back to front, the sky, a moon with its halo, distant hills, the ground band, a
//! room's motif or none, low mist, five or six petals, a fine grain and the text
//! ([art](../../docs/decisions/art.md)). The same input always gives the same SVG.

mod metrics;
mod motif;

use std::fmt;
use std::fmt::Write as _;

use crate::check::{Finding, check_svg};
use crate::palette::Palette;
use metrics::{SANS, SERIF, SERIF_ITALIC};
pub use motif::Motif;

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
    /// Which piece of art to draw.
    pub size: Size,
    /// The room's motif; `None` draws the placeholder, which borrows none.
    pub motif: Option<Motif>,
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
    /// The drawing couldn't be rendered to PNG.
    Render(crate::render::Error),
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
                    "the text runs into the moon or motif on the right, or the outer 40 px: {}\n  shorten it",
                    parts.join(", ")
                )
            }
            Self::FailsCheck { findings } => {
                write!(
                    f,
                    "the masthead would fail `gildframe check` against this palette:"
                )?;
                for finding in findings {
                    write!(f, "\n  {}: {}", finding.at, finding.message)?;
                }
                write!(f, "\n  change the palette's colours so the art passes")
            }
            Self::Render(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for Error {}

/// Which piece of art to draw (the frame decision).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Size {
    /// The README masthead, 1200 by 300 (PNG at 2400 by 600).
    #[default]
    Masthead,
    /// The social preview, 1280 by 640 (PNG at the same size).
    Social,
}

impl Size {
    /// The art's size in px as the master guide gives it, which is its PNG's size.
    pub fn pixels(self) -> (u32, u32) {
        let layout = self.layout();
        let scale = f64::from(layout.png_scale);
        (
            (layout.width * scale).round() as u32,
            (layout.height * scale).round() as u32,
        )
    }

    fn layout(self) -> &'static Layout {
        match self {
            Self::Masthead => &MASTHEAD,
            Self::Social => &SOCIAL,
        }
    }
}

/// Nothing that matters goes in the outer 40 px.
const MARGIN: f64 = 40.0;

/// A petal: a teardrop about 18 px long before it is scaled.
const PETAL_PATH: &str = "M0 -10 C7 -10 10 -3 0 10 C-10 -3 -7 -10 0 -10 Z";

/// Where everything goes on one size of art, in px.
struct Layout {
    width: f64,
    height: f64,
    /// How much larger the PNG is than the SVG's own size (the frame decision).
    png_scale: f32,
    /// The moon, with its halo fading out to its full radius.
    moon_x: f64,
    moon_y: f64,
    moon_r: f64,
    /// The top of the ground band along the bottom.
    ground_top: f64,
    name: TextStyle,
    room: TextStyle,
    rule_y: f64,
    rule_width: f64,
    tagline: TextStyle,
    /// The range petals are scaled by, and how close their centres may be.
    petal_scale: (f64, f64),
    petal_gap: f64,
    /// Padding around the petals' open sky, scaled to the art's size.
    padding: f64,
    /// The top of the open sky between the text and the moon.
    sky_top: f64,
    /// The band above the name petals may also use, from top to bottom.
    above_name: (f64, f64),
}

/// The masthead, as the estate's mastheads set their text.
const MASTHEAD: Layout = Layout {
    width: 1200.0,
    height: 300.0,
    png_scale: 2.0,
    moon_x: 1000.0,
    moon_y: 150.0,
    moon_r: 105.0,
    ground_top: 268.0,
    name: TextStyle {
        x: 70.0,
        y: 135.0,
        size: 76.0,
        spacing: 2.0,
    },
    room: TextStyle {
        x: 74.0,
        y: 178.0,
        size: 24.0,
        spacing: 3.0,
    },
    rule_y: 198.0,
    rule_width: 2.0,
    tagline: TextStyle {
        x: 74.0,
        y: 232.0,
        size: 19.0,
        spacing: 0.0,
    },
    petal_scale: (1.2, 1.8),
    petal_gap: 36.0,
    padding: 1.0,
    sky_top: 50.0,
    above_name: (50.0, 72.0),
};

/// The social preview, as the estate's social previews set their text.
const SOCIAL: Layout = Layout {
    width: 1280.0,
    height: 640.0,
    png_scale: 1.0,
    moon_x: 1010.0,
    moon_y: 290.0,
    moon_r: 160.0,
    ground_top: 590.0,
    name: TextStyle {
        x: 90.0,
        y: 300.0,
        size: 112.0,
        spacing: 3.0,
    },
    room: TextStyle {
        x: 96.0,
        y: 362.0,
        size: 34.0,
        spacing: 4.0,
    },
    rule_y: 395.0,
    rule_width: 3.0,
    tagline: TextStyle {
        x: 96.0,
        y: 445.0,
        size: 26.0,
        spacing: 0.0,
    },
    petal_scale: (1.8, 2.6),
    petal_gap: 54.0,
    padding: 1.5,
    sky_top: 60.0,
    above_name: (60.0, 180.0),
};

struct TextStyle {
    x: f64,
    y: f64,
    size: f64,
    spacing: f64,
}

/// The roles a palette needs for `frame` (the frame decision).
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

/// Draws the art as PNG at its size's scale (the frame decision): the SVG is drawn and checked first.
pub fn png(palette: &Palette, text: &Masthead) -> Result<Vec<u8>, Error> {
    let svg = masthead(palette, text)?;
    crate::render::png(&svg, text.size.layout().png_scale).map_err(Error::Render)
}

/// Draws the masthead as SVG, and checks it against the palette before returning it.
pub fn masthead(palette: &Palette, text: &Masthead) -> Result<String, Error> {
    let layout = text.size.layout();
    not_empty(text)?;
    require(palette, &ROLES)?;
    let colour = |role: &str| colour(palette, role);
    let measured = measure(layout, text)?;

    let seed = text.seed.unwrap_or_else(|| seed_for(text.name));
    let mut random = SplitMix64(seed);
    let petal_count = palette
        .rules()
        .petals
        .map_or(5, |p| p.min + random.below(p.max - p.min + 1));
    let drifting = petal_count.saturating_sub(text.motif.map_or(0, Motif::petals));
    let petals = place_petals(layout, &mut random, drifting, measured.text_end());
    // Drawn after the petals from the same generator, so no room's petals move (#28).
    let hills = hills(layout, &mut random);
    let (mist_seed, grain_seed) = (random.below(10_000), random.below(10_000));

    let mut svg = String::new();
    header(
        &mut svg,
        layout,
        text,
        &match text.motif {
            None => format!(
                "Drawn by gildframe frame with the `{}` palette and seed {seed}.",
                escape(palette.name().as_str())
            ),
            Some(motif) => format!(
                "Drawn by gildframe frame with the `{}` motif, the `{}` palette and seed {seed}.",
                motif.name(),
                escape(palette.name().as_str())
            ),
        },
    );
    push_line(&mut svg, format_args!("<defs>"));
    push_line(
        &mut svg,
        format_args!(
            r#"<linearGradient id="sky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{}"/><stop offset="1" stop-color="{}"/></linearGradient>"#,
            colour("sky-top"),
            colour("sky-bottom")
        ),
    );
    let moon = colour("moon");
    push_line(
        &mut svg,
        format_args!(
            r#"<radialGradient id="moon" cx=".5" cy=".5" r=".5"><stop offset="0" stop-color="{moon}"/><stop offset=".7" stop-color="{moon}"/><stop offset="1" stop-color="{moon}" stop-opacity="0"/></radialGradient>"#
        ),
    );
    push_line(
        &mut svg,
        format_args!(
            r#"<path id="petal" d="{PETAL_PATH}" fill="{}"/>"#,
            colour("petal")
        ),
    );
    let mist = Mist::new(layout, measured.text_end());
    layer_defs(
        &mut svg,
        layout,
        &mist,
        (mist_seed, grain_seed),
        (moon, colour("tagline")),
    );
    push_line(&mut svg, format_args!("</defs>"));
    push_line(
        &mut svg,
        format_args!(
            r#"<rect width="{}" height="{}" fill="url(#sky)"/>"#,
            layout.width, layout.height
        ),
    );
    if text.motif.is_none() {
        push_line(
            &mut svg,
            format_args!(
                r#"<circle cx="{}" cy="{}" r="{}" fill="url(#moon)"/>"#,
                layout.moon_x, layout.moon_y, layout.moon_r
            ),
        );
    }
    for (d, opacity) in hills.iter().zip(HILL_OPACITY) {
        push_line(
            &mut svg,
            format_args!(
                r#"<path d="{d}" fill="{}" opacity="{opacity}"/>"#,
                colour("ground")
            ),
        );
    }
    push_line(
        &mut svg,
        format_args!(
            r#"<rect y="{}" width="{}" height="{}" fill="{}"/>"#,
            layout.ground_top,
            layout.width,
            layout.height - layout.ground_top,
            colour("ground")
        ),
    );
    if let Some(motif) = text.motif {
        motif.draw(
            &mut svg,
            layout,
            &motif::Colours {
                line: moon,
                ink: colour("ground"),
                accent: colour("accent"),
                petal: colour("petal"),
            },
        );
    }
    push_line(
        &mut svg,
        format_args!(
            r#"<g mask="url(#mist-edge)"><rect x="{}" y="{}" width="{}" height="{}" filter="url(#mist)" mask="url(#mist-fade)" opacity="{MIST_OPACITY}"/></g>"#,
            num(mist.x),
            num(mist.y),
            num(mist.width),
            num(mist.height)
        ),
    );
    for petal in &petals {
        let opacity = if petal.opacity < 1.0 {
            format!(r#" opacity="{}""#, num(petal.opacity))
        } else {
            String::new()
        };
        push_line(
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
    push_line(
        &mut svg,
        format_args!(
            r#"<rect width="{}" height="{}" filter="url(#grain)" opacity="{GRAIN_OPACITY}"/>"#,
            layout.width, layout.height
        ),
    );
    text_layer(&mut svg, layout, palette, text, &measured);
    push_line(&mut svg, format_args!("</svg>"));

    // `frame` never prints art that `check` fails against the same palette.
    match check_svg(palette, &svg) {
        Ok((findings, _)) if findings.is_empty() => Ok(svg),
        Ok((findings, _)) => Err(Error::FailsCheck { findings }),
        // Invariant: frame writes well-formed SVG with no stylesheet and no `<use>` loop,
        // which the tests hold.
        Err((message, _)) => unreachable!("frame wrote SVG check can't read: {message}"),
    }
}

/// Where each line of text ends, measured with the bundled faces' widths.
struct Measured {
    name_end: f64,
    room_end: f64,
    tagline_end: f64,
}

impl Measured {
    fn text_end(&self) -> f64 {
        self.name_end.max(self.room_end).max(self.tagline_end)
    }
}

/// Refuses empty text.
fn not_empty(text: &Masthead) -> Result<(), Error> {
    for (what, value) in [
        ("name", text.name),
        ("room", text.room),
        ("tagline", text.tagline),
    ] {
        if value.trim().is_empty() {
            return Err(Error::Empty { what });
        }
    }
    Ok(())
}

/// Refuses a palette missing any of `roles`, naming them all.
fn require(palette: &Palette, roles: &[&'static str]) -> Result<(), Error> {
    let missing: Vec<&'static str> = roles
        .iter()
        .copied()
        .filter(|role| palette.with_role(role).next().is_none())
        .collect();
    if missing.is_empty() {
        Ok(())
    } else {
        Err(Error::MissingRoles { roles: missing })
    }
}

/// The colour for a role `require` has checked.
fn colour(palette: &Palette, role: &str) -> crate::palette::Hex {
    palette
        .with_role(role)
        .next()
        .map(|c| c.value())
        // Invariant: callers `require` every role before asking for its colour.
        .unwrap_or_else(|| unreachable!("role {role} was checked"))
}

/// Measures the text, refusing any line that reaches the moon's slot, where a motif stands
/// too, or the outer 40 px.
fn measure(layout: &Layout, text: &Masthead) -> Result<Measured, Error> {
    let measured = Measured {
        name_end: layout.name.x + SERIF.width(text.name, layout.name.size, layout.name.spacing),
        room_end: layout.room.x
            + SERIF_ITALIC.width(text.room, layout.room.size, layout.room.spacing),
        tagline_end: layout.tagline.x
            + SANS.width(text.tagline, layout.tagline.size, layout.tagline.spacing),
    };
    let limit = layout.moon_x - layout.moon_r - MARGIN;
    let over: Vec<(&'static str, f64)> = [
        ("name", measured.name_end),
        ("room", measured.room_end),
        ("tagline", measured.tagline_end),
    ]
    .into_iter()
    .filter(|(_, end)| *end > limit)
    .map(|(what, end)| (what, end - limit))
    .collect();
    if over.is_empty() {
        Ok(measured)
    } else {
        Err(Error::TooLong { over })
    }
}

/// The `<svg>` element, a comment, and the title.
fn header(svg: &mut String, layout: &Layout, text: &Masthead, comment: &str) {
    push_line(
        svg,
        format_args!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}" role="img" aria-labelledby="title">"#,
            w = layout.width,
            h = layout.height
        ),
    );
    push_line(svg, format_args!("<!-- {comment} -->"));
    push_line(
        svg,
        format_args!(
            r#"<title id="title">{}, {}</title>"#,
            escape(text.name),
            escape(text.room)
        ),
    );
}

/// The name, room title, accent rule and tagline, as the estate's mastheads set them.
fn text_layer(
    svg: &mut String,
    layout: &Layout,
    palette: &Palette,
    text: &Masthead,
    measured: &Measured,
) {
    push_line(
        svg,
        format_args!(
            r#"<text x="{}" y="{}" font-family="Liberation Serif, serif" font-size="{}" letter-spacing="{}" fill="{}">{}</text>"#,
            layout.name.x,
            layout.name.y,
            layout.name.size,
            layout.name.spacing,
            colour(palette, "title"),
            escape(text.name)
        ),
    );
    push_line(
        svg,
        format_args!(
            r#"<text x="{}" y="{}" font-family="Liberation Serif, serif" font-size="{}" font-style="italic" letter-spacing="{}" fill="{}">{}</text>"#,
            layout.room.x,
            layout.room.y,
            layout.room.size,
            layout.room.spacing,
            colour(palette, "room-title"),
            escape(text.room)
        ),
    );
    push_line(
        svg,
        format_args!(
            r#"<line x1="{}" y1="{y}" x2="{}" y2="{y}" stroke="{}" stroke-width="{}"/>"#,
            layout.tagline.x,
            num(measured.tagline_end),
            colour(palette, "accent"),
            layout.rule_width,
            y = layout.rule_y
        ),
    );
    push_line(
        svg,
        format_args!(
            r#"<text x="{}" y="{}" font-family="Liberation Sans, sans-serif" font-size="{}" fill="{}">{}</text>"#,
            layout.tagline.x,
            layout.tagline.y,
            layout.tagline.size,
            colour(palette, "tagline"),
            escape(text.tagline)
        ),
    );
}

/// Writes one line of SVG, ended with a newline.
fn push_line(svg: &mut String, args: fmt::Arguments) {
    svg.write_fmt(args)
        .unwrap_or_else(|_| unreachable!("writing to a String can't fail"));
    svg.push('\n');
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
fn place_petals(layout: &Layout, random: &mut SplitMix64, count: u32, text_end: f64) -> Vec<Petal> {
    let pad = layout.padding;
    let moon_left = layout.moon_x - layout.moon_r;
    let between = (
        text_end + 30.0 * pad,
        moon_left - 25.0 * pad,
        layout.sky_top,
        layout.ground_top - 25.0 * pad,
    );
    let above = (
        MARGIN + 20.0 * pad,
        moon_left - 25.0 * pad,
        layout.above_name.0,
        layout.above_name.1,
    );
    let zones: Vec<(f64, f64, f64, f64)> = if between.1 - between.0 >= 120.0 * pad {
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
                .all(|p| (p.x - spot.0).hypot(p.y - spot.1) >= layout.petal_gap)
            {
                break;
            }
        }
        petals.push(Petal {
            x: round(spot.0),
            y: round(spot.1),
            angle: round(random.between(0.0, 360.0)),
            scale: round(random.between(layout.petal_scale.0, layout.petal_scale.1)),
            opacity: round(random.between(0.75, 1.0).min(1.0)),
        });
    }
    petals
}

/// How opaque the far hills and the near hills are: Ink fading into the sky with distance.
const HILL_OPACITY: [&str; 2] = [".28", ".55"];

/// How opaque the mist and the grain are at their strongest.
const MIST_OPACITY: &str = ".35";
const GRAIN_OPACITY: &str = ".08";

/// Two lines of distant hills, far then near, as closed paths down to the ground band: a
/// gentle swell with a ragged crest, from the seed, scaled to the art's size.
fn hills(layout: &Layout, random: &mut SplitMix64) -> [String; 2] {
    let pad = layout.padding;
    // (Rise above the ground band, height of the swell, raggedness, step between points.)
    let lines = [
        (34.0 * pad, 40.0 * pad, 10.0 * pad, 24.0 * pad),
        (10.0 * pad, 22.0 * pad, 7.0 * pad, 16.0 * pad),
    ];
    lines.map(|(rise, swell, ragged, step)| {
        let base = layout.ground_top - rise;
        let phase = random.between(0.0, std::f64::consts::TAU);
        let waves = random.between(2.5, 4.0);
        let mut d = format!("M0 {}", num(layout.ground_top));
        let mut x = 0.0;
        while x < layout.width + step {
            let x_here = x.min(layout.width);
            let along = x_here / layout.width * waves * std::f64::consts::TAU;
            let crest = 0.5 + 0.35 * (along + phase).sin() + 0.15 * (2.3 * along - phase).sin();
            let y = base - swell * crest - random.between(0.0, ragged);
            d.push_str(&format!(" L{} {}", num(x_here), num(y)));
            x += step;
        }
        d.push_str(&format!(
            " L{} {} Z",
            num(layout.width),
            num(layout.ground_top)
        ));
        d
    })
}

/// The mist's band: above the ground band, from just past the text to the right edge, so it
/// never lies behind the text.
struct Mist {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

impl Mist {
    fn new(layout: &Layout, text_end: f64) -> Self {
        let pad = layout.padding;
        let x = text_end + 30.0 * pad;
        let height = 90.0 * pad;
        Self {
            x,
            y: layout.ground_top - height,
            width: layout.width - x,
            height,
        }
    }
}

/// The filters and masks the layers draw with: the motifs' glow, the mist and the grain.
/// Each takes its colour from `flood-color` or `stop-color`, palette colours `check` reads.
fn layer_defs(
    svg: &mut String,
    layout: &Layout,
    mist: &Mist,
    (mist_seed, grain_seed): (u32, u32),
    (moon, haze): (crate::palette::Hex, crate::palette::Hex),
) {
    let pad = layout.padding;
    push_line(
        svg,
        format_args!(
            r#"<filter id="glow" x="-1" y="-1" width="3" height="3"><feGaussianBlur stdDeviation="4"/></filter>"#
        ),
    );
    push_line(
        svg,
        format_args!(
            r#"<filter id="mist" x="0" y="0" width="1" height="1"><feTurbulence type="fractalNoise" baseFrequency="{} {}" numOctaves="3" seed="{mist_seed}"/><feColorMatrix type="matrix" values="0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 1.6 -0.75" result="wisps"/><feFlood flood-color="{haze}"/><feComposite in2="wisps" operator="in"/></filter>"#,
            0.004 / pad,
            0.03 / pad
        ),
    );
    push_line(
        svg,
        format_args!(
            r#"<filter id="grain" x="0" y="0" width="1" height="1"><feTurbulence type="fractalNoise" baseFrequency=".85" numOctaves="2" seed="{grain_seed}"/><feColorMatrix type="matrix" values="0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 -2.2 1.25" result="noise"/><feComponentTransfer in="noise" result="specks"><feFuncA type="discrete" tableValues="0 .5 1"/></feComponentTransfer><feFlood flood-color="{moon}"/><feComposite in2="specks" operator="in"/></filter>"#
        ),
    );
    // The mist fades in from its top and from its left edge, so it has no hard edge.
    push_line(
        svg,
        format_args!(
            r#"<linearGradient id="mist-down" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{moon}" stop-opacity="0"/><stop offset="1" stop-color="{moon}"/></linearGradient>"#
        ),
    );
    push_line(
        svg,
        format_args!(
            r#"<linearGradient id="mist-across" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="{moon}" stop-opacity="0"/><stop offset=".3" stop-color="{moon}"/></linearGradient>"#
        ),
    );
    for (id, gradient) in [("mist-fade", "mist-down"), ("mist-edge", "mist-across")] {
        push_line(
            svg,
            format_args!(
                r#"<mask id="{id}"><rect x="{}" y="{}" width="{}" height="{}" fill="url(#{gradient})"/></mask>"#,
                num(mist.x),
                num(mist.y),
                num(mist.width),
                num(mist.height)
            ),
        );
    }
}

/// SplitMix64: a small, fixed generator, so a dependency update never moves a room's
/// petals (the frame decision).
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
