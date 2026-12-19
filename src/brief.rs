//! `gildframe brief`: a room's image-model prompt, built from its brand guide, the master
//! guide and the palette ([brief](../docs/decisions/brief.md)).
//!
//! Nothing of the master guide is copied here: its Layout and Don't sections are read from
//! the file given and quoted as written.

use std::fmt;
use std::path::Path;

use crate::frame::Size;
use crate::palette::{Direction, Palette};

/// The palette roles a prompt describes, in the order it lists them (the brief decision).
const ART_ROLES: [&str; 7] = [
    "sky-top",
    "sky-bottom",
    "silhouette",
    "ground",
    "moon",
    "accent",
    "petal",
];

/// Why a prompt couldn't be built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// The room's brand guide lacks something the prompt needs.
    Brand {
        origin: String,
        missing: &'static str,
    },
    /// The master guide lacks a section the prompt quotes.
    Guide {
        origin: String,
        missing: &'static str,
    },
    /// The palette has no colour for these art roles.
    MissingRoles { roles: Vec<&'static str> },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Brand { origin, missing } => write!(
                f,
                "{origin}: the room's brand guide has no {missing}\n  add it, in the shape .assets/BRAND.md uses: an Identity table with **Name** and **Room** rows, and a **Motif.** paragraph"
            ),
            Self::Guide { origin, missing } => write!(
                f,
                "{origin}: the master guide has no {missing}\n  check --guide names Muniment's .assets/BRAND.md, the estate's master guide, and that the section is still called that"
            ),
            Self::MissingRoles { roles } => write!(
                f,
                "the palette has no colour for the art role(s) {}\n  add `role=` to the palette's colours for each, as docs/palette.md shows",
                roles.join(", ")
            ),
        }
    }
}

impl std::error::Error for Error {}

/// What a room's brand guide says about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Room {
    pub name: String,
    pub room: String,
    pub motif: String,
}

/// What the prompt quotes from the master guide, as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guide {
    /// The Layout section's "Masthead and social preview" part.
    pub layout: String,
    /// The Layout section's "All pieces" part.
    pub all_pieces: String,
    /// The Don't section.
    pub donts: String,
}

/// Reads a room's `.assets/BRAND.md`: the Identity table's Name and Room, and the Motif.
pub fn read_room(text: &str, origin: &str) -> Result<Room, Error> {
    let missing = |what| Error::Brand {
        origin: origin.to_owned(),
        missing: what,
    };
    let row = |label: &str| {
        text.lines().find_map(|line| {
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            (cells.len() >= 4 && cells[1] == format!("**{label}**"))
                .then(|| cells[2].trim_matches('*').trim().to_owned())
                .filter(|value| !value.is_empty())
        })
    };
    let name = row("Name").ok_or_else(|| missing("**Name** row in its Identity table"))?;
    let room = row("Room").ok_or_else(|| missing("**Room** row in its Identity table"))?;
    let motif =
        paragraph_after(text, "**Motif.**").ok_or_else(|| missing("**Motif.** paragraph"))?;
    Ok(Room { name, room, motif })
}

/// Reads the master guide's Layout parts and Don't list.
pub fn read_guide(text: &str, origin: &str) -> Result<Guide, Error> {
    let missing = |what| Error::Guide {
        origin: origin.to_owned(),
        missing: what,
    };
    let layout_section =
        section(text, "## Layout").ok_or_else(|| missing("`## Layout` section"))?;
    let part = |heading: &str| {
        let mut lines = layout_section
            .lines()
            .skip_while(|l| l.trim_end() != heading);
        lines.next()?;
        let body: Vec<&str> = lines.take_while(|l| !l.starts_with("### ")).collect();
        Some(body.join("\n").trim().to_owned()).filter(|b| !b.is_empty())
    };
    Ok(Guide {
        layout: part("### Masthead and social preview").ok_or_else(|| {
            missing("`### Masthead and social preview` part in its Layout section")
        })?,
        all_pieces: part("### All pieces")
            .ok_or_else(|| missing("`### All pieces` part in its Layout section"))?,
        donts: section(text, "## Don't")
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .ok_or_else(|| missing("`## Don't` section"))?,
    })
}

/// What the prompt asks to attach as the style reference, for this size (the brief decision):
/// the file `--reference` gives, or else the profile's art, named by the repository it lives in.
pub fn reference(given: Option<&Path>, size: Size) -> String {
    match given {
        Some(path) => path.display().to_string(),
        None => {
            let file = match size {
                Size::Masthead => "vixygrey-masthead.jpeg",
                Size::Social => "vixygrey-social-preview.png",
            };
            format!("the profile's art, vixygrey/vixygrey's .assets/{file},")
        }
    }
}

/// The prompt, as plain text.
pub fn prompt(
    palette: &Palette,
    room: &Room,
    guide: &Guide,
    size: Size,
    reference: &str,
) -> Result<String, Error> {
    let missing: Vec<&'static str> = ART_ROLES
        .into_iter()
        .filter(|role| palette.with_role(role).next().is_none())
        .collect();
    if !missing.is_empty() {
        return Err(Error::MissingRoles { roles: missing });
    }

    let (width, height) = size.pixels();
    let piece = match size {
        Size::Masthead => "masthead",
        Size::Social => "social preview",
    };
    let mut out = String::new();
    // Each line of the prompt, ended with a newline.
    let mut line = |text: &str| {
        out.push_str(text);
        out.push('\n');
    };

    line(&format!(
        "Paint the {piece} art for {}, \"{}\", a room in a shared visual theme called the estate: exactly {width} x {height} px.",
        room.name, room.room
    ));
    line("");
    line(
        "Art only. Leave the text area empty: no letters, words, numbers, signatures or emoji anywhere in the image. The name, room title and tagline are set over the art afterwards.",
    );
    line("");
    line(&format!("The motif, this room's own: {}", room.motif));
    line("");
    line(&format!(
        "Attach {reference} as a style reference: match its painting style, light and mood, not its subject."
    ));
    line("");
    line("Colours. Use only these:");
    let mut listed: Vec<&str> = Vec::new();
    for role in ART_ROLES {
        for colour in palette.with_role(role) {
            if listed.contains(&colour.name().as_str()) {
                continue;
            }
            listed.push(colour.name().as_str());
            let roles: Vec<&str> = colour
                .roles()
                .iter()
                .map(|r| r.as_str())
                .filter(|r| ART_ROLES.contains(r))
                .collect();
            line(&format!(
                "- {} {}: {}",
                colour.name(),
                colour.value(),
                roles.join(", ")
            ));
        }
    }
    let rules = palette.rules();
    let named = |name: &crate::palette::Name| {
        palette.colour(name.as_str()).map_or_else(
            || name.to_string(),
            |c| format!("{} ({})", c.name(), c.value()),
        )
    };
    if let Some(background) = &rules.background {
        let (start, end) = match background.direction {
            Direction::Vertical => ("at the top", "at the bottom"),
            Direction::Horizontal => ("on the left", "on the right"),
        };
        line(&format!(
            "- The background is a gradient from {} {start} to {} {end}.",
            named(&background.from),
            named(&background.to)
        ));
    }
    if let Some(saturated) = &rules.saturated {
        line(&format!(
            "- {} is the only saturated colour: keep it to small accents, never large fills.",
            named(&saturated.only)
        ));
    }
    if let Some(petals) = rules.petals {
        let petal_colours: Vec<String> = palette
            .with_role("petal")
            .map(|c| format!("{} ({})", c.name(), c.value()))
            .collect();
        line(&format!(
            "- Draw {} to {} loose petals in {}, never more.",
            petals.min,
            petals.max,
            petal_colours.join(" or ")
        ));
    }
    line("");
    line(
        "Layout, quoted from the estate's master guide. Where it names the manor or the blossom branch, those belong to the profile's own art: paint this room's motif in their place.",
    );
    line("");
    line(&guide.layout);
    line(&guide.all_pieces);
    line("");
    line("Don't, quoted from the estate's master guide:");
    line("");
    line(&guide.donts);
    Ok(out)
}

/// The lines of a `## Heading` section, up to the next `## ` heading.
fn section(text: &str, heading: &str) -> Option<String> {
    let mut lines = text.lines().skip_while(|l| l.trim_end() != heading);
    lines.next()?;
    Some(
        lines
            .take_while(|l| !l.starts_with("## "))
            .collect::<Vec<_>>()
            .join("\n"),
    )
}

/// The paragraph that starts with `marker`, without it, joined onto one line.
fn paragraph_after(text: &str, marker: &str) -> Option<String> {
    let mut lines = text
        .lines()
        .skip_while(|l| !l.trim_start().starts_with(marker));
    let first = lines
        .next()?
        .trim_start()
        .strip_prefix(marker)?
        .trim()
        .to_owned();
    let rest: Vec<&str> = lines
        .take_while(|l| !l.trim().is_empty())
        .map(str::trim)
        .collect();
    let paragraph = std::iter::once(first.as_str())
        .chain(rest)
        .collect::<Vec<_>>()
        .join(" ");
    let paragraph = paragraph.trim().to_owned();
    (!paragraph.is_empty()).then_some(paragraph)
}

#[cfg(test)]
mod tests;
