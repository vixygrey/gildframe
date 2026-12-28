//! Palettes: named colours, the roles each one plays, and the rules for using them,
//! read from a KDL file ([palette-format](../../docs/decisions/palette-format.md)).
//!
//! The format is documented in `docs/palette.md`.

mod error;
mod parse;

use std::fmt;
use std::path::Path;

pub use error::{Error, Problem, ProblemKind};

/// A palette: its name, its colours in file order, and its rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Palette {
    name: Name,
    colours: Vec<Colour>,
    rules: Rules,
    paint: Vec<PaintBlock>,
}

/// The paint targets a palette's `paint` node may name ([paint](../../docs/decisions/paint.md)).
pub const PAINT_TARGETS: &[&str] = &["json", "css", "kitty", "starship", "noctalia"];

/// A `paint` block: one target's renames of the palette's colours.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaintBlock {
    /// The target, one of `PAINT_TARGETS`.
    pub target: String,
    /// Each rename: the key the target writes, and the colour it names.
    pub keys: Vec<(String, Name)>,
}

/// The Estate palette's source, compiled in from `palettes/estate.kdl` (the estate-palette decision).
pub const ESTATE_SOURCE: &str = include_str!("../../palettes/estate.kdl");

impl Palette {
    /// The Estate palette, compiled in, which `check` uses unless given another
    /// ([check](../../docs/decisions/check.md)).
    pub fn estate() -> Self {
        // Invariant: `palettes/estate.kdl` parses; the `estate_parses` test fails the build's
        // tests otherwise, so this can't fail in a tested binary.
        Self::parse(ESTATE_SOURCE, "palettes/estate.kdl")
            .unwrap_or_else(|error| panic!("the built-in Estate palette doesn't parse:\n{error}"))
    }

    /// Reads and parses the palette file at `path`.
    pub fn load(path: &Path) -> Result<Self, Error> {
        let source = std::fs::read_to_string(path).map_err(|source| Error::Read {
            path: path.to_path_buf(),
            source,
        })?;
        Self::parse(&source, &path.display().to_string())
    }

    /// Parses palette source. `origin` names where it came from, such as its path, and
    /// starts every error message.
    pub fn parse(source: &str, origin: &str) -> Result<Self, Error> {
        parse::parse(source, origin)
    }

    /// The palette's name.
    pub fn name(&self) -> &Name {
        &self.name
    }

    /// The colours, in the order the file gives them.
    pub fn colours(&self) -> &[Colour] {
        &self.colours
    }

    /// The colour with this name, if the palette has one.
    pub fn colour(&self, name: &str) -> Option<&Colour> {
        self.colours
            .iter()
            .find(|colour| colour.name.as_str() == name)
    }

    /// The colours that play this role, in file order.
    pub fn with_role<'a>(&'a self, role: &'a str) -> impl Iterator<Item = &'a Colour> + 'a {
        self.colours
            .iter()
            .filter(move |colour| colour.roles.iter().any(|r| r.as_str() == role))
    }

    /// The palette's rules.
    pub fn rules(&self) -> &Rules {
        &self.rules
    }

    /// The palette's renames for a paint target, if it has a `paint` block for it.
    pub fn paint_block(&self, target: &str) -> Option<&PaintBlock> {
        self.paint.iter().find(|block| block.target == target)
    }
}

/// A colour: its name, its value, and the roles it plays (at least one).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Colour {
    name: Name,
    value: Hex,
    roles: Vec<Name>,
}

impl Colour {
    /// The colour's name, unique in its palette.
    pub fn name(&self) -> &Name {
        &self.name
    }

    /// The colour's value.
    pub fn value(&self) -> Hex {
        self.value
    }

    /// The roles the colour plays, in the order the file gives them.
    pub fn roles(&self) -> &[Name] {
        &self.roles
    }
}

/// A palette, colour or role name: lowercase kebab-case, a letter first, then letters,
/// digits and single hyphens, ending in a letter or digit.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Name(String);

impl Name {
    /// Checks `text` against the naming rule.
    pub fn new(text: &str) -> Option<Self> {
        let mut previous_was_hyphen = false;
        for (index, c) in text.chars().enumerate() {
            let ok = match c {
                'a'..='z' => true,
                '0'..='9' => index > 0,
                '-' => index > 0 && !previous_was_hyphen,
                _ => false,
            };
            if !ok {
                return None;
            }
            previous_was_hyphen = c == '-';
        }
        (!text.is_empty() && !previous_was_hyphen).then(|| Self(text.to_owned()))
    }

    /// The name as written.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A colour value, from `#RRGGBB` in either case.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Hex {
    red: u8,
    green: u8,
    blue: u8,
}

impl Hex {
    /// Reads `#RRGGBB`, six hex digits in either case.
    pub fn parse(text: &str) -> Option<Self> {
        let digits = text.strip_prefix('#')?;
        if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let channel = |at: usize| u8::from_str_radix(&digits[at..at + 2], 16).ok();
        Some(Self {
            red: channel(0)?,
            green: channel(2)?,
            blue: channel(4)?,
        })
    }

    /// A colour from its red, green and blue channels.
    pub fn from_rgb([red, green, blue]: [u8; 3]) -> Self {
        Self { red, green, blue }
    }

    /// The red, green and blue channels.
    pub fn rgb(self) -> [u8; 3] {
        [self.red, self.green, self.blue]
    }
}

/// kitty's colour settings besides `color0` to `color255`, which a `paint "kitty"` block may map.
pub const KITTY_SETTINGS: &[&str] = &[
    "foreground",
    "background",
    "selection_foreground",
    "selection_background",
    "cursor",
    "cursor_text_color",
    "cursor_trail_color",
    "url_color",
    "active_border_color",
    "inactive_border_color",
    "bell_border_color",
    "visual_bell_color",
    "active_tab_foreground",
    "active_tab_background",
    "inactive_tab_foreground",
    "inactive_tab_background",
    "tab_bar_background",
    "tab_bar_margin_color",
    "mark1_foreground",
    "mark1_background",
    "mark2_foreground",
    "mark2_background",
    "mark3_foreground",
    "mark3_background",
];

/// Whether `text` is one of kitty's colour settings: `KITTY_SETTINGS`, or `color0` to
/// `color255`, written without leading zeros.
pub fn is_kitty_setting(text: &str) -> bool {
    KITTY_SETTINGS.contains(&text)
        || text.strip_prefix("color").is_some_and(|n| {
            !n.is_empty()
                && n.bytes().all(|b| b.is_ascii_digit())
                && (n == "0" || !n.starts_with('0'))
                && n.parse::<u16>().is_ok_and(|n| n <= 255)
        })
}

/// The roles and terminal colours of a Noctalia palette in format 2, in the format's order, by
/// their path in a variant: every one a `paint "noctalia"` block must map.
pub const NOCTALIA_KEYS: [&str; 37] = [
    "primary",
    "on_primary",
    "secondary",
    "on_secondary",
    "tertiary",
    "on_tertiary",
    "error",
    "on_error",
    "surface",
    "on_surface",
    "on_surface_variant",
    "surface_container",
    "outline_variant",
    "hover",
    "on_hover",
    "terminal.background",
    "terminal.foreground",
    "terminal.cursor",
    "terminal.cursor_text",
    "terminal.selection_bg",
    "terminal.selection_fg",
    "terminal.normal.black",
    "terminal.normal.red",
    "terminal.normal.green",
    "terminal.normal.yellow",
    "terminal.normal.blue",
    "terminal.normal.magenta",
    "terminal.normal.cyan",
    "terminal.normal.white",
    "terminal.bright.black",
    "terminal.bright.red",
    "terminal.bright.green",
    "terminal.bright.yellow",
    "terminal.bright.blue",
    "terminal.bright.magenta",
    "terminal.bright.cyan",
    "terminal.bright.white",
];

/// A paint target's key (the paint decision): for `css`, a custom property name in lowercase
/// kebab-case, as colour names are; for `kitty`, one of kitty's colour settings; for
/// `noctalia`, one of `NOCTALIA_KEYS`; for `json`
/// and `starship`, lowercase snake_case. A case is a letter first, then letters, digits and
/// single separators, ending in a letter or digit.
pub fn is_key(target: &str, text: &str) -> bool {
    match target {
        "css" => Name::new(text).is_some(),
        "kitty" => is_kitty_setting(text),
        "noctalia" => NOCTALIA_KEYS.contains(&text),
        _ => Name::new(&text.replace('_', "-")).is_some() && !text.contains('-'),
    }
}

/// Uppercase `#RRGGBB`; each brush writes the case its target expects.
impl fmt::Display for Hex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:02X}{:02X}{:02X}", self.red, self.green, self.blue)
    }
}

/// The palette's rules; each is optional, and present at most once.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Rules {
    /// The art's background.
    pub background: Option<Background>,
    /// The one saturated colour, and where it may go.
    pub saturated: Option<Saturated>,
    /// How many petals art may carry.
    pub petals: Option<Petals>,
}

/// `background "gradient" from=COLOUR to=COLOUR direction=...`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Background {
    /// The colour the gradient starts from.
    pub from: Name,
    /// The colour the gradient ends at.
    pub to: Name,
    /// Which way the gradient runs.
    pub direction: Direction,
}

/// Which way a gradient runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Top to bottom.
    Vertical,
    /// Left to right.
    Horizontal,
}

/// `saturated only=COLOUR use="small-accents"`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Saturated {
    /// The only saturated colour.
    pub only: Name,
    /// Where it may be used.
    pub use_: SaturatedUse,
}

/// Where the saturated colour may be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaturatedUse {
    /// Small accents only: rules, lit windows, sigils, glows; never fills or text.
    SmallAccents,
}

/// `petals min=N max=N`, with `1 <= min <= max`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Petals {
    /// The fewest petals art may carry.
    pub min: u32,
    /// The most petals art may carry.
    pub max: u32,
}

#[cfg(test)]
mod tests;
