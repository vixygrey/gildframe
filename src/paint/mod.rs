//! `gildframe paint`: a target's file for a palette, and a check that a committed one
//! hasn't drifted ([paint](../../docs/decisions/paint.md)).

use std::collections::BTreeMap;
use std::fmt;

use crate::palette::Palette;

/// A paint target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// `{"name": ..., "colors": {key: "#rrggbb"}}`, as Hallow's `theme/palette.json`.
    Json,
    /// A stylesheet of one `:root` block of custom properties, `--key: #rrggbb;`, for
    /// vixentec-site.
    Css,
    /// A colours file of `SETTING #rrggbb` lines, the settings the palette's `paint "kitty"`
    /// block maps, which Hallow's kitty config includes.
    Kitty,
    /// A `[palettes.NAME]` table of `key = "#rrggbb"`, which Hallow adds to its Starship layout.
    Starship,
}

impl Target {
    /// Every target, in the order `PAINT_TARGETS` names them.
    pub const ALL: [Self; 4] = [Self::Json, Self::Css, Self::Kitty, Self::Starship];

    /// The name a palette's `paint` node uses for the target.
    pub fn name(self) -> &'static str {
        match self {
            Self::Json => "json",
            Self::Css => "css",
            Self::Kitty => "kitty",
            Self::Starship => "starship",
        }
    }
}

/// Why a target couldn't be painted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// Two colours would get the same key.
    KeyClash {
        target: &'static str,
        key: String,
        colours: (String, String),
    },
    /// The palette's `paint "kitty"` block is missing, or doesn't map all 16 terminal colours.
    KittySlots {
        /// The palette.
        palette: String,
        /// The slots from `color0` to `color15` it doesn't map.
        missing: Vec<String>,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::KeyClash {
                target,
                key,
                colours: (one, two),
            } => write!(
                f,
                "colours `{one}` and `{two}` would both be `{key}` in the {target} target\n  rename one of them in the palette's `paint \"{target}\"` block"
            ),
            Self::KittySlots { palette, missing } => write!(
                f,
                "the `{palette}` palette doesn't map kitty's {}, which a terminal needs\n  add a `key` for each to the palette's `paint \"kitty\"` block, such as `key \"{}\" colour=\"...\"`",
                missing.join(", "),
                missing.first().map_or("color0", String::as_str)
            ),
        }
    }
}

impl std::error::Error for Error {}

/// The target's file for the palette.
pub fn paint(palette: &Palette, target: Target) -> Result<String, Error> {
    match target {
        Target::Json => json(palette),
        Target::Css => css(palette),
        Target::Kitty => kitty(palette),
        Target::Starship => starship(palette),
    }
}

/// Every key a target writes, with its value. For `kitty`, the settings its `paint` block
/// maps, in the block's order; for the others, every colour, keyed by its rename or else its
/// name: in snake_case for `json` and `starship`, as it is for `css`.
fn keys(palette: &Palette, target: Target) -> Result<Vec<(String, String)>, Error> {
    if target == Target::Kitty {
        return kitty_settings(palette);
    }
    let renames = palette.paint_block(target.name()).map(|b| &b.keys);
    let mut keys: Vec<(String, String)> = Vec::new();
    let mut owners: BTreeMap<String, String> = BTreeMap::new();
    for colour in palette.colours() {
        let name = colour.name().as_str();
        let key = renames
            .and_then(|keys| keys.iter().find(|(_, c)| c.as_str() == name))
            .map_or_else(
                || match target {
                    Target::Css => name.to_owned(),
                    Target::Json | Target::Kitty | Target::Starship => name.replace('-', "_"),
                },
                |(key, _)| key.clone(),
            );
        if let Some(owner) = owners.insert(key.clone(), name.to_owned()) {
            return Err(Error::KeyClash {
                target: target.name(),
                key,
                colours: (owner, name.to_owned()),
            });
        }
        keys.push((key, colour.value().to_string().to_ascii_lowercase()));
    }
    Ok(keys)
}

fn json(palette: &Palette) -> Result<String, Error> {
    let keys = keys(palette, Target::Json)?;
    // Names and keys are kebab- or snake-case ASCII, and values are hex, so nothing needs
    // escaping in JSON.
    let mut out = format!(
        "{{\n  \"name\": \"{}\",\n  \"colors\": {{\n",
        palette.name()
    );
    for (index, (key, value)) in keys.iter().enumerate() {
        let comma = if index + 1 < keys.len() { "," } else { "" };
        out.push_str(&format!("    \"{key}\": \"{value}\"{comma}\n"));
    }
    out.push_str("  }\n}\n");
    Ok(out)
}

fn css(palette: &Palette) -> Result<String, Error> {
    let keys = keys(palette, Target::Css)?;
    // The palette's name and the keys are kebab-case ASCII, and values are hex, so nothing
    // can end the comment or needs escaping in CSS.
    let mut out = format!(
        "/* Generated by gildframe paint css from the `{}` palette. Regenerate it; don't edit it. */\n:root {{\n",
        palette.name()
    );
    for (key, value) in &keys {
        out.push_str(&format!("  --{key}: {value};\n"));
    }
    out.push_str("}\n");
    Ok(out)
}

/// The settings the palette's `paint "kitty"` block maps, in its order, refusing a block that
/// leaves any of `color0` to `color15` unmapped.
fn kitty_settings(palette: &Palette) -> Result<Vec<(String, String)>, Error> {
    let mapped = palette
        .paint_block("kitty")
        .map_or(&[][..], |b| &b.keys[..]);
    let missing: Vec<String> = (0..16)
        .map(|n| format!("color{n}"))
        .filter(|slot| !mapped.iter().any(|(key, _)| key == slot))
        .collect();
    if !missing.is_empty() {
        return Err(Error::KittySlots {
            palette: palette.name().to_string(),
            missing,
        });
    }
    Ok(mapped
        .iter()
        .filter_map(|(key, colour)| {
            // The parser only accepts a `key` naming one of the palette's colours.
            let colour = palette.colour(colour.as_str())?;
            Some((key.clone(), colour.value().to_string().to_ascii_lowercase()))
        })
        .collect())
}

fn kitty(palette: &Palette) -> Result<String, Error> {
    let settings = keys(palette, Target::Kitty)?;
    let mut out = format!(
        "# Generated by gildframe paint kitty from the `{}` palette. Regenerate it; don't edit it.\n",
        palette.name()
    );
    for (setting, value) in &settings {
        out.push_str(&format!("{setting} {value}\n"));
    }
    Ok(out)
}

fn starship(palette: &Palette) -> Result<String, Error> {
    let keys = keys(palette, Target::Starship)?;
    // The palette's name is kebab-case ASCII, a bare TOML key; keys are snake_case and values
    // hex, so nothing needs quoting or escaping.
    let mut out = format!(
        "# Generated by gildframe paint starship from the `{name}` palette. Regenerate it; don't edit it.\n[palettes.{name}]\n",
        name = palette.name()
    );
    for (key, value) in &keys {
        out.push_str(&format!("{key} = \"{value}\"\n"));
    }
    Ok(out)
}

/// How a committed file differs from what `paint` prints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Drift {
    /// The colours that differ, by key: added (in the palette, not the file), removed (in the
    /// file, not the palette), and changed (file value, palette value).
    Colours {
        added: Vec<String>,
        removed: Vec<String>,
        changed: Vec<(String, String, String)>,
    },
    /// The file differs, but not in its colours: layout, order or name.
    Layout,
}

impl fmt::Display for Drift {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Colours {
                added,
                removed,
                changed,
            } => {
                let mut parts = Vec::new();
                if !added.is_empty() {
                    parts.push(format!("missing {}", added.join(", ")));
                }
                if !removed.is_empty() {
                    parts.push(format!("not in the palette: {}", removed.join(", ")));
                }
                for (key, was, now) in changed {
                    parts.push(format!("{key} is {was}, the palette says {now}"));
                }
                write!(f, "{}", parts.join("; "))
            }
            Self::Layout => write!(
                f,
                "its colours match, but its layout, order or name differs from what paint prints"
            ),
        }
    }
}

/// Whether `committed` is exactly what `paint` prints, and if not, how it differs.
pub fn check(palette: &Palette, target: Target, committed: &str) -> Result<Option<Drift>, Error> {
    let painted = paint(palette, target)?;
    if committed == painted {
        return Ok(None);
    }
    let wanted: BTreeMap<String, String> = keys(palette, target)?.into_iter().collect();
    let found = match target {
        Target::Json => colours_in(committed),
        Target::Css => properties_in(committed),
        Target::Kitty => settings_in(committed),
        Target::Starship => table_in(committed),
    };
    let Some(found) = found else {
        return Ok(Some(Drift::Layout));
    };
    let added: Vec<String> = wanted
        .keys()
        .filter(|k| !found.contains_key(*k))
        .cloned()
        .collect();
    let removed: Vec<String> = found
        .keys()
        .filter(|k| !wanted.contains_key(*k))
        .cloned()
        .collect();
    let changed: Vec<(String, String, String)> = wanted
        .iter()
        .filter_map(|(k, v)| {
            found
                .get(k)
                .filter(|f| !f.eq_ignore_ascii_case(v))
                .map(|f| (k.clone(), f.clone(), v.clone()))
        })
        .collect();
    if added.is_empty() && removed.is_empty() && changed.is_empty() {
        Ok(Some(Drift::Layout))
    } else {
        Ok(Some(Drift::Colours {
            added,
            removed,
            changed,
        }))
    }
}

/// The `colors` object of a JSON file, if it has one of strings.
fn colours_in(text: &str) -> Option<BTreeMap<String, String>> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    value
        .get("colors")?
        .as_object()?
        .iter()
        .map(|(k, v)| Some((k.clone(), v.as_str()?.to_owned())))
        .collect()
}

/// The custom properties of a stylesheet's `:root` block, one `--key: value;` to a line, if
/// it has such a block.
fn properties_in(text: &str) -> Option<BTreeMap<String, String>> {
    let start = text.find(":root {")? + ":root {".len();
    let block = &text[start..start + text[start..].find('}')?];
    block
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| {
            let (key, value) = line.strip_prefix("--")?.split_once(':')?;
            let value = value.trim().strip_suffix(';')?;
            Some((key.trim().to_owned(), value.trim().to_owned()))
        })
        .collect()
}

/// A kitty colours file's `SETTING #rrggbb` lines, skipping comments, if every other line is
/// one.
fn settings_in(text: &str) -> Option<BTreeMap<String, String>> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            let (setting, value) = line.split_once(char::is_whitespace)?;
            Some((setting.to_owned(), value.trim().to_owned()))
        })
        .collect()
}

/// The `key = "value"` lines of a Starship file's first `[palettes.NAME]` table, if it has
/// one and every line in it is one.
fn table_in(text: &str) -> Option<BTreeMap<String, String>> {
    let mut lines = text.lines().map(str::trim);
    lines.find(|line| line.starts_with("[palettes."))?;
    lines
        .take_while(|line| !line.starts_with('['))
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            let (key, value) = line.split_once('=')?;
            let value = value.trim().strip_prefix('"')?.strip_suffix('"')?;
            Some((key.trim().to_owned(), value.to_owned()))
        })
        .collect()
}

#[cfg(test)]
mod tests;
