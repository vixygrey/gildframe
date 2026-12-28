//! Palette errors: each problem with its position, what is wrong, what was expected, and
//! what to do next ([palette-format](../../docs/decisions/palette-format.md)).

use std::fmt;
use std::path::PathBuf;

/// Why a palette couldn't be loaded.
#[derive(Debug)]
pub enum Error {
    /// The file couldn't be read.
    Read {
        /// The file.
        path: PathBuf,
        /// Why reading failed.
        source: std::io::Error,
    },
    /// The file was read, and holds one or more problems; every one is listed.
    Invalid {
        /// Where the source came from, such as its path.
        origin: String,
        /// The problems, in the order they appear in the file.
        problems: Vec<Problem>,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read { path, source } => write!(
                f,
                "{}: can't read the palette: {source}\n  check the path, and that the file is readable",
                path.display()
            ),
            Self::Invalid { origin, problems } => {
                for (index, problem) in problems.iter().enumerate() {
                    if index > 0 {
                        writeln!(f)?;
                    }
                    write!(f, "{origin}:{problem}")?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Read { source, .. } => Some(source),
            Self::Invalid { .. } => None,
        }
    }
}

/// One problem in a palette file, at a 1-based line and column.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// The line, counting from 1.
    pub line: usize,
    /// The column, in characters, counting from 1.
    pub column: usize,
    /// What is wrong.
    pub kind: ProblemKind,
}

/// Prints `LINE:COLUMN: what`, then the expected form and the next step, indented.
impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (what, expected, next) = self.kind.describe();
        write!(f, "{}:{}: {what}", self.line, self.column)?;
        if let Some(expected) = expected {
            write!(f, "\n  expected {expected}")?;
        }
        write!(f, "\n  {next}")
    }
}

/// What is wrong, as a type, so callers and tests can match on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProblemKind {
    /// The KDL itself doesn't parse.
    Syntax {
        /// The KDL parser's message.
        message: String,
        /// The KDL parser's hint, when it gives one.
        help: Option<String>,
    },
    /// A node Gildframe doesn't know in this place.
    UnknownNode {
        /// The node's name.
        name: String,
        /// Where it is: "the file", "palette", "rules".
        within: &'static str,
        /// The nodes allowed there.
        allowed: &'static [&'static str],
    },
    /// A property Gildframe doesn't know on this node.
    UnknownProperty {
        /// The node.
        node: &'static str,
        /// The property.
        name: String,
        /// The properties the node takes.
        allowed: &'static [&'static str],
    },
    /// A required property is missing.
    MissingProperty {
        /// The node.
        node: &'static str,
        /// The property.
        name: &'static str,
    },
    /// A node has more or fewer arguments than it takes.
    WrongArguments {
        /// The node.
        node: &'static str,
        /// How many it takes, and what they are.
        expected: &'static str,
        /// How many it has.
        found: usize,
    },
    /// A value has the wrong type, such as a number where a string goes.
    WrongType {
        /// What the value is for.
        what: String,
        /// The type it must be.
        expected: &'static str,
    },
    /// A value isn't one of the words allowed there.
    NotAllowed {
        /// What the value is for.
        what: String,
        /// The value.
        value: String,
        /// The values allowed.
        allowed: &'static [&'static str],
    },
    /// A type annotation, such as `(rgb)"#14060B"`, which palettes don't use.
    TypeAnnotation,
    /// A node takes no children block, and has one.
    UnexpectedChildren {
        /// The node.
        node: &'static str,
    },
    /// The file has no `palette` node.
    NoPalette,
    /// The palette has no colours.
    NoColours,
    /// Something that may appear once appears again.
    Duplicate {
        /// What is duplicated, such as "colour `moss`" or "the `petals` rule".
        what: String,
        /// Where it first appeared.
        first_line: usize,
    },
    /// A name breaks the naming rule.
    InvalidName {
        /// What the name is for: "palette name", "colour name", "role".
        what: &'static str,
        /// The name.
        name: String,
    },
    /// A colour value isn't `#RRGGBB`.
    InvalidHex {
        /// The colour.
        colour: String,
        /// The value.
        value: String,
    },
    /// A colour has no roles.
    NoRoles {
        /// The colour.
        colour: String,
    },
    /// A colour has the same role twice.
    DuplicateRole {
        /// The colour.
        colour: String,
        /// The role.
        role: String,
    },
    /// A rule names a colour the palette doesn't have.
    UnknownColour {
        /// The rule and property, such as "`background` `from`".
        rule: String,
        /// The colour named.
        name: String,
    },
    /// A paint target's key breaks the key rule.
    InvalidKey {
        /// The key.
        key: String,
        /// The target whose block holds it, whose rule it breaks.
        target: String,
    },
    /// The `petals` rule's numbers are out of order or below 1.
    PetalRange {
        /// The fewest.
        min: i128,
        /// The most.
        max: i128,
    },
}

impl ProblemKind {
    /// What is wrong, what was expected (if there's a fixed form), and what to do next.
    fn describe(&self) -> (String, Option<String>, String) {
        let list = |items: &[&str]| items.join(", ");
        match self {
            Self::Syntax { message, help } => (
                format!("the KDL doesn't parse: {message}"),
                None,
                help.clone()
                    .unwrap_or_else(|| "fix the KDL here; palettes are KDL v2".to_owned()),
            ),
            Self::UnknownNode {
                name,
                within,
                allowed,
            } => (
                format!("unknown node `{name}` in {within}"),
                Some(format!("one of: {}", list(allowed))),
                "fix the spelling, or remove the node".to_owned(),
            ),
            Self::UnknownProperty {
                node,
                name,
                allowed,
            } => (
                format!("`{node}` has no property `{name}`"),
                Some(if allowed.is_empty() {
                    "no properties".to_owned()
                } else {
                    format!("only: {}", list(allowed))
                }),
                "fix the spelling, or remove the property".to_owned(),
            ),
            Self::MissingProperty { node, name } => (
                format!("`{node}` is missing `{name}=`"),
                None,
                format!("add `{name}=` to the `{node}` node"),
            ),
            Self::WrongArguments {
                node,
                expected,
                found,
            } => (
                format!("`{node}` has {found} argument(s)"),
                Some(expected.to_string()),
                "give the node exactly the arguments it takes".to_owned(),
            ),
            Self::WrongType { what, expected } => (
                format!("{what} has the wrong type"),
                Some(expected.to_string()),
                format!("write {what} as {expected}"),
            ),
            Self::NotAllowed {
                what,
                value,
                allowed,
            } => (
                format!("{what} can't be `{value}`"),
                Some(format!("one of: {}", list(allowed))),
                "use one of the allowed values".to_owned(),
            ),
            Self::TypeAnnotation => (
                "palettes don't use KDL type annotations".to_owned(),
                None,
                "remove the `(...)` annotation".to_owned(),
            ),
            Self::UnexpectedChildren { node } => (
                format!("`{node}` takes no `{{ ... }}` block"),
                None,
                format!("move what's inside the block onto the `{node}` line, or remove it"),
            ),
            Self::NoPalette => (
                "the file has no `palette` node".to_owned(),
                Some("`palette \"NAME\" { ... }`".to_owned()),
                "wrap the colours and rules in one `palette` node".to_owned(),
            ),
            Self::NoColours => (
                "the palette has no colours".to_owned(),
                Some("at least one `colour NAME \"#RRGGBB\" role=\"ROLES\"`".to_owned()),
                "add the palette's colours".to_owned(),
            ),
            Self::Duplicate { what, first_line } => (
                format!("{what} appears again"),
                None,
                format!("keep one; the first is on line {first_line}"),
            ),
            Self::InvalidName { what, name } => (
                format!("`{name}` isn't a valid {what}"),
                Some(
                    "lowercase kebab-case: a letter, then letters, digits and single hyphens"
                        .to_owned(),
                ),
                format!("rename it, for example `{}`", suggest(name)),
            ),
            Self::InvalidHex { colour, value } => (
                format!("colour `{colour}` has the value `{value}`"),
                Some("`#RRGGBB`: `#` and six hex digits".to_owned()),
                "write the value as six hex digits; shorthand and alpha aren't used".to_owned(),
            ),
            Self::NoRoles { colour } => (
                format!("colour `{colour}` has no roles"),
                Some("`role=\"ROLE ...\"`, one or more roles separated by spaces".to_owned()),
                "say what job the colour does".to_owned(),
            ),
            Self::DuplicateRole { colour, role } => (
                format!("colour `{colour}` has the role `{role}` twice"),
                None,
                "list each role once".to_owned(),
            ),
            Self::UnknownColour { rule, name } => (
                format!("{rule} names `{name}`, which isn't a colour in this palette"),
                None,
                "name one of the palette's colours, or add the colour".to_owned(),
            ),
            Self::InvalidKey { key, target } if target == "css" => (
                format!("`{key}` isn't a valid `css` key"),
                Some(
                    "lowercase kebab-case: a letter, then letters, digits and single hyphens"
                        .to_owned(),
                ),
                format!("rename it, for example `{}`", suggest(key)),
            ),
            Self::InvalidKey { key, target } if target == "kitty" => (
                format!("`{key}` isn't one of kitty's colour settings"),
                Some(
                    "a colour setting such as `background`, `cursor` or `color0` to `color255`"
                        .to_owned(),
                ),
                "use a setting from the list in docs/commands.md, or remove the key".to_owned(),
            ),
            Self::InvalidKey { key, target } if target == "noctalia" => (
                format!("`{key}` isn't a role or terminal colour of Noctalia's palette"),
                Some(
                    "a role such as `primary` or `on_surface`, or a terminal colour such as `terminal.background` or `terminal.normal.red`"
                        .to_owned(),
                ),
                "use a key from the list in docs/commands.md, or remove the key".to_owned(),
            ),
            Self::InvalidKey { key, target } => (
                format!("`{key}` isn't a valid `{target}` key"),
                Some(
                    "lowercase snake_case: a letter, then letters, digits and single underscores"
                        .to_owned(),
                ),
                format!(
                    "rename it, for example `{}`",
                    suggest(key).replace('-', "_")
                ),
            ),
            Self::PetalRange { min, max } => (
                format!("`petals` has min={min} and max={max}"),
                Some("`1 <= min <= max`".to_owned()),
                "set min to at least 1, and no more than max".to_owned(),
            ),
        }
    }
}

/// A valid name close to `name`: lowercase, with anything else turned into single hyphens.
fn suggest(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars().flat_map(char::to_lowercase) {
        if c.is_ascii_lowercase() || (c.is_ascii_digit() && !out.is_empty()) {
            out.push(c);
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    let trimmed = out.trim_end_matches('-');
    if trimmed.is_empty() {
        "name".to_owned()
    } else {
        trimmed.to_owned()
    }
}
