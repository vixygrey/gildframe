//! `gildframe paint`: a target's file for a palette, and a check that a committed one
//! hasn't drifted ([ADR-0011](../../docs/decisions/0011-paint-and-json.md)).

use std::collections::BTreeMap;
use std::fmt;

use crate::palette::Palette;

/// A paint target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// `{"name": ..., "colors": {key: "#rrggbb"}}`, as Hallow's `theme/palette.json`.
    Json,
}

impl Target {
    /// Every target, in the order `PAINT_TARGETS` names them.
    pub const ALL: [Self; 1] = [Self::Json];

    /// The name a palette's `paint` node uses for the target.
    pub fn name(self) -> &'static str {
        match self {
            Self::Json => "json",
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
        }
    }
}

impl std::error::Error for Error {}

/// The target's file for the palette.
pub fn paint(palette: &Palette, target: Target) -> Result<String, Error> {
    match target {
        Target::Json => json(palette),
    }
}

/// Every colour's key for a target: its rename, or its name in snake_case.
fn keys(palette: &Palette, target: Target) -> Result<Vec<(String, String)>, Error> {
    let renames = palette.paint_block(target.name()).map(|b| &b.keys);
    let mut keys: Vec<(String, String)> = Vec::new();
    let mut owners: BTreeMap<String, String> = BTreeMap::new();
    for colour in palette.colours() {
        let name = colour.name().as_str();
        let key = renames
            .and_then(|keys| keys.iter().find(|(_, c)| c.as_str() == name))
            .map_or_else(|| name.replace('-', "_"), |(key, _)| key.clone());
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
    let found = colours_in(committed);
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

#[cfg(test)]
mod tests;
