//! `gildframe paint`: a target's file for a palette, and a check that a committed one
//! hasn't drifted ([paint](../../docs/decisions/paint.md)).

use std::collections::BTreeMap;
use std::fmt;

use crate::palette::{NOCTALIA_KEYS, Palette};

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
    /// A Noctalia palette in format 2, its dark variant only: the roles and terminal colours the
    /// palette's `paint "noctalia"` block maps.
    Noctalia,
}

impl Target {
    /// Every target, in the order `PAINT_TARGETS` names them.
    pub const ALL: [Self; 5] = [
        Self::Json,
        Self::Css,
        Self::Kitty,
        Self::Starship,
        Self::Noctalia,
    ];

    /// The name a palette's `paint` node uses for the target.
    pub fn name(self) -> &'static str {
        match self {
            Self::Json => "json",
            Self::Css => "css",
            Self::Kitty => "kitty",
            Self::Starship => "starship",
            Self::Noctalia => "noctalia",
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
    /// The palette's `paint` block for a target that writes only what it maps is missing, or
    /// leaves out settings the target needs: `color0` to `color15` for `kitty`, and every
    /// role and terminal colour for `noctalia`.
    Unmapped {
        /// The target.
        target: &'static str,
        /// The palette.
        palette: String,
        /// The settings it doesn't map.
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
            Self::Unmapped {
                target,
                palette,
                missing,
            } => write!(
                f,
                "the `{palette}` palette's `paint \"{target}\"` block doesn't map {}, which the {target} target needs\n  add a `key` for each to the block, such as `key \"{}\" colour=\"...\"`",
                missing.join(", "),
                missing.first().map_or("", String::as_str)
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
        Target::Noctalia => noctalia(palette),
    }
}

/// Every key a target writes, with its value. For `kitty`, the settings its `paint` block
/// maps, in the block's order; for the others, every colour, keyed by its rename or else its
/// name: in snake_case for `json` and `starship`, as it is for `css`.
fn keys(palette: &Palette, target: Target) -> Result<Vec<(String, String)>, Error> {
    match target {
        Target::Kitty => {
            let slots: Vec<String> = (0..16).map(|n| format!("color{n}")).collect();
            return mapped(palette, target, &slots);
        }
        Target::Noctalia => return mapped(palette, target, &NOCTALIA_KEYS),
        Target::Json | Target::Css | Target::Starship => {}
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
                    Target::Json | Target::Kitty | Target::Starship | Target::Noctalia => {
                        name.replace('-', "_")
                    }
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

/// The settings the palette's `paint` block for `target` maps, in the block's order, refusing a
/// block that leaves any of `needed` unmapped.
fn mapped<S: AsRef<str>>(
    palette: &Palette,
    target: Target,
    needed: &[S],
) -> Result<Vec<(String, String)>, Error> {
    let mapped = palette
        .paint_block(target.name())
        .map_or(&[][..], |b| &b.keys[..]);
    let missing: Vec<String> = needed
        .iter()
        .map(AsRef::as_ref)
        .filter(|slot| !mapped.iter().any(|(key, _)| key == slot))
        .map(str::to_owned)
        .collect();
    if !missing.is_empty() {
        return Err(Error::Unmapped {
            target: target.name(),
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

fn noctalia(palette: &Palette) -> Result<String, Error> {
    let values: BTreeMap<String, String> = keys(palette, Target::Noctalia)?.into_iter().collect();
    // `keys` refused the palette unless every key is mapped. The file follows the format's
    // order, not the block's, so it doesn't change when the block is reordered.
    let value = |key: &str| values.get(key).map_or("", String::as_str);
    let mut out = String::from("{\n  \"version\": 2,\n  \"dark\": {\n");
    for key in NOCTALIA_KEYS.iter().filter(|key| !key.contains('.')) {
        out.push_str(&format!("    \"{key}\": \"{}\",\n", value(key)));
    }
    out.push_str("    \"terminal\": {\n");
    for key in [
        "background",
        "foreground",
        "cursor",
        "cursor_text",
        "selection_bg",
        "selection_fg",
    ] {
        out.push_str(&format!(
            "      \"{key}\": \"{}\",\n",
            value(&format!("terminal.{key}"))
        ));
    }
    let colours = [
        "black", "red", "green", "yellow", "blue", "magenta", "cyan", "white",
    ];
    for group in ["normal", "bright"] {
        out.push_str(&format!("      \"{group}\": {{\n"));
        for (n, colour) in colours.iter().enumerate() {
            let comma = if n + 1 < colours.len() { "," } else { "" };
            out.push_str(&format!(
                "        \"{colour}\": \"{}\"{comma}\n",
                value(&format!("terminal.{group}.{colour}"))
            ));
        }
        out.push_str(if group == "normal" {
            "      },\n"
        } else {
            "      }\n"
        });
    }
    out.push_str("    }\n  }\n}\n");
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
        Target::Noctalia => variant_in(committed),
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

/// A Noctalia palette's dark variant, every string in it by its path, such as `primary` or
/// `terminal.normal.red`, if the file is JSON with a `dark` object of strings and objects.
fn variant_in(text: &str) -> Option<BTreeMap<String, String>> {
    fn walk(
        prefix: &str,
        value: &serde_json::Value,
        out: &mut BTreeMap<String, String>,
    ) -> Option<()> {
        for (key, value) in value.as_object()? {
            let path = if prefix.is_empty() {
                key.clone()
            } else {
                format!("{prefix}.{key}")
            };
            match value {
                serde_json::Value::String(text) => {
                    out.insert(path, text.clone());
                }
                serde_json::Value::Object(_) => walk(&path, value, out)?,
                _ => return None,
            }
        }
        Some(())
    }
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    let mut out = BTreeMap::new();
    walk("", value.get("dark")?, &mut out)?;
    Some(out)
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
