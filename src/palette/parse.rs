//! Reads a palette from KDL source, strictly ([palette-format](../../docs/decisions/palette-format.md)).
//!
//! The reader collects every problem in the file rather than stopping at the first, and
//! returns the palette only when there are none.

use std::collections::HashMap;

use kdl::{KdlDocument, KdlEntry, KdlNode, KdlValue};

use super::error::{Error, Problem, ProblemKind};
use super::{
    Background, Colour, Direction, Hex, Name, PAINT_TARGETS, PaintBlock, Palette, Petals, Rules,
    Saturated, SaturatedUse, is_key,
};

pub(super) fn parse(source: &str, origin: &str) -> Result<Palette, Error> {
    let mut reader = Reader {
        source,
        problems: Vec::new(),
    };
    let palette = match KdlDocument::parse(source) {
        Ok(document) => reader.document(&document),
        Err(error) => {
            for diagnostic in error.diagnostics {
                let message = diagnostic
                    .message
                    .or(diagnostic.label)
                    .unwrap_or_else(|| "invalid KDL".to_owned());
                reader.report(
                    diagnostic.span.offset(),
                    ProblemKind::Syntax {
                        message,
                        help: diagnostic.help,
                    },
                );
            }
            None
        }
    };
    match palette {
        Some(palette) if reader.problems.is_empty() => Ok(palette),
        _ => {
            let mut problems = reader.problems;
            problems.sort_by_key(|problem| (problem.line, problem.column));
            Err(Error::Invalid {
                origin: origin.to_owned(),
                problems,
            })
        }
    }
}

/// A colour a rule names, checked once every colour is known.
struct Reference {
    name: String,
    offset: usize,
    rule: String,
}

struct Reader<'s> {
    source: &'s str,
    problems: Vec<Problem>,
}

impl Reader<'_> {
    /// The 1-based line and character column of a byte offset.
    fn position(&self, offset: usize) -> (usize, usize) {
        let mut offset = offset.min(self.source.len());
        while !self.source.is_char_boundary(offset) {
            offset -= 1;
        }
        let before = &self.source[..offset];
        let line_start = before.rfind('\n').map_or(0, |at| at + 1);
        (
            before.matches('\n').count() + 1,
            before[line_start..].chars().count() + 1,
        )
    }

    fn line(&self, offset: usize) -> usize {
        self.position(offset).0
    }

    fn report(&mut self, offset: usize, kind: ProblemKind) {
        let (line, column) = self.position(offset);
        self.problems.push(Problem { line, column, kind });
    }

    fn document(&mut self, document: &KdlDocument) -> Option<Palette> {
        let mut palette_node: Option<&KdlNode> = None;
        for node in document.nodes() {
            match node.name().value() {
                "palette" => match palette_node {
                    None => palette_node = Some(node),
                    Some(first) => self.report(
                        node.span().offset(),
                        ProblemKind::Duplicate {
                            what: "the `palette` node".to_owned(),
                            first_line: self.line(first.span().offset()),
                        },
                    ),
                },
                other => self.report(
                    node.span().offset(),
                    ProblemKind::UnknownNode {
                        name: other.to_owned(),
                        within: "the file",
                        allowed: &["palette"],
                    },
                ),
            }
        }
        match palette_node {
            Some(node) => self.palette(node),
            None => {
                self.report(0, ProblemKind::NoPalette);
                None
            }
        }
    }

    fn palette(&mut self, node: &KdlNode) -> Option<Palette> {
        self.no_annotations(node);
        let (arguments, properties) = split(node);
        self.properties("palette", &properties, &[]);
        let name = if arguments.len() == 1 {
            self.name(arguments[0], "the palette name", "palette name")
        } else {
            self.report(
                node.span().offset(),
                ProblemKind::WrongArguments {
                    node: "palette",
                    expected: "one argument: the palette's name, such as `palette \"estate\"`",
                    found: arguments.len(),
                },
            );
            None
        };

        let mut colours: Vec<Colour> = Vec::new();
        let mut colour_lines: HashMap<String, usize> = HashMap::new();
        let mut rules: Option<(Rules, Vec<Reference>)> = None;
        let mut rules_line = 0;
        let mut paint: Vec<PaintBlock> = Vec::new();
        let mut paint_lines: HashMap<String, usize> = HashMap::new();
        let mut paint_references: Vec<Reference> = Vec::new();
        let children = node.children().map(KdlDocument::nodes).unwrap_or_default();
        for child in children {
            match child.name().value() {
                "colour" => {
                    if let Some(colour) = self.colour(child) {
                        let line = self.line(child.span().offset());
                        let key = colour.name.as_str().to_owned();
                        if let Some(&first_line) = colour_lines.get(&key) {
                            self.report(
                                child.span().offset(),
                                ProblemKind::Duplicate {
                                    what: format!("colour `{key}`"),
                                    first_line,
                                },
                            );
                        } else {
                            colour_lines.insert(key, line);
                            colours.push(colour);
                        }
                    }
                }
                "rules" => {
                    if rules.is_some() {
                        self.report(
                            child.span().offset(),
                            ProblemKind::Duplicate {
                                what: "the `rules` block".to_owned(),
                                first_line: rules_line,
                            },
                        );
                    } else {
                        rules_line = self.line(child.span().offset());
                        rules = Some(self.rules(child));
                    }
                }
                "paint" => {
                    if let Some(block) = self.paint(child, &mut paint_references) {
                        if let Some(&first_line) = paint_lines.get(&block.target) {
                            self.report(
                                child.span().offset(),
                                ProblemKind::Duplicate {
                                    what: format!("the `paint \"{}\"` block", block.target),
                                    first_line,
                                },
                            );
                        } else {
                            paint_lines
                                .insert(block.target.clone(), self.line(child.span().offset()));
                            paint.push(block);
                        }
                    }
                }
                other => self.report(
                    child.span().offset(),
                    ProblemKind::UnknownNode {
                        name: other.to_owned(),
                        within: "`palette`",
                        allowed: &["colour", "rules", "paint"],
                    },
                ),
            }
        }
        if !self.has_colour_nodes(children) {
            self.report(node.span().offset(), ProblemKind::NoColours);
        }

        let (rules, mut references) = rules.unwrap_or_default();
        references.append(&mut paint_references);
        for reference in references {
            if !colour_lines.contains_key(&reference.name) {
                self.report(
                    reference.offset,
                    ProblemKind::UnknownColour {
                        rule: reference.rule,
                        name: reference.name,
                    },
                );
            }
        }

        Some(Palette {
            name: name?,
            colours,
            rules,
            paint,
        })
    }

    /// Whether any child is a `colour` node, valid or not, so a palette whose colours all
    /// have problems isn't also reported as having none.
    fn has_colour_nodes(&self, children: &[KdlNode]) -> bool {
        children
            .iter()
            .any(|child| child.name().value() == "colour")
    }

    fn colour(&mut self, node: &KdlNode) -> Option<Colour> {
        self.no_annotations(node);
        self.no_children(node, "colour");
        let (arguments, properties) = split(node);
        let properties = self.properties("colour", &properties, &["role"]);
        if arguments.len() != 2 {
            self.report(
                node.span().offset(),
                ProblemKind::WrongArguments {
                    node: "colour",
                    expected: "two arguments: the colour's name and its `#RRGGBB` value",
                    found: arguments.len(),
                },
            );
            return None;
        }
        let name = self.name(arguments[0], "a colour's name", "colour name");
        let label = name.as_ref().map_or_else(
            || string_text(arguments[0]).unwrap_or_default(),
            |name| name.as_str().to_owned(),
        );

        let value = self
            .string(arguments[1], &format!("colour `{label}`'s value"))
            .and_then(|text| match Hex::parse(text) {
                Some(hex) => Some(hex),
                None => {
                    self.report(
                        arguments[1].span().offset(),
                        ProblemKind::InvalidHex {
                            colour: label.clone(),
                            value: text.to_owned(),
                        },
                    );
                    None
                }
            });

        let roles = match properties.get("role") {
            None => {
                self.report(
                    node.span().offset(),
                    ProblemKind::MissingProperty {
                        node: "colour",
                        name: "role",
                    },
                );
                None
            }
            Some(entry) => self.roles(entry, &label),
        };

        Some(Colour {
            name: name?,
            value: value?,
            roles: roles?,
        })
    }

    fn roles(&mut self, entry: &KdlEntry, colour: &str) -> Option<Vec<Name>> {
        let text = self.string(entry, &format!("colour `{colour}`'s `role`"))?;
        let offset = entry.span().offset();
        let mut roles: Vec<Name> = Vec::new();
        let mut valid = true;
        for word in text.split_whitespace() {
            match Name::new(word) {
                Some(role) if roles.contains(&role) => {
                    self.report(
                        offset,
                        ProblemKind::DuplicateRole {
                            colour: colour.to_owned(),
                            role: word.to_owned(),
                        },
                    );
                    valid = false;
                }
                Some(role) => roles.push(role),
                None => {
                    self.report(
                        offset,
                        ProblemKind::InvalidName {
                            what: "role",
                            name: word.to_owned(),
                        },
                    );
                    valid = false;
                }
            }
        }
        if roles.is_empty() && valid {
            self.report(
                offset,
                ProblemKind::NoRoles {
                    colour: colour.to_owned(),
                },
            );
            valid = false;
        }
        valid.then_some(roles)
    }

    /// `paint "TARGET" { key "KEY" colour="COLOUR" ... }` (the paint decision).
    fn paint(&mut self, node: &KdlNode, references: &mut Vec<Reference>) -> Option<PaintBlock> {
        self.no_annotations(node);
        let (arguments, properties) = split(node);
        self.properties("paint", &properties, &[]);
        let target = if arguments.len() == 1 {
            self.word(arguments[0], "the `paint` target", PAINT_TARGETS, |word| {
                PAINT_TARGETS.contains(&word).then(|| word.to_owned())
            })
        } else {
            self.report(
                node.span().offset(),
                ProblemKind::WrongArguments {
                    node: "paint",
                    expected: "one argument: the target, such as `paint \"json\"`",
                    found: arguments.len(),
                },
            );
            None
        };

        let mut keys: Vec<(String, Name)> = Vec::new();
        let mut key_lines: HashMap<String, usize> = HashMap::new();
        let mut colour_lines: HashMap<String, usize> = HashMap::new();
        let label = target.clone().unwrap_or_default();
        let children = node.children().map(KdlDocument::nodes).unwrap_or_default();
        for child in children {
            if child.name().value() != "key" {
                self.report(
                    child.span().offset(),
                    ProblemKind::UnknownNode {
                        name: child.name().value().to_owned(),
                        within: "`paint`",
                        allowed: &["key"],
                    },
                );
                continue;
            }
            self.no_annotations(child);
            self.no_children(child, "key");
            let (arguments, properties) = split(child);
            let properties = self.properties("key", &properties, &["colour"]);
            let line = self.line(child.span().offset());
            let key = if arguments.len() == 1 {
                self.string(arguments[0], "a key").and_then(|text| {
                    if is_key(&label, text) {
                        Some(text.to_owned())
                    } else {
                        self.report(
                            arguments[0].span().offset(),
                            ProblemKind::InvalidKey {
                                key: text.to_owned(),
                                target: label.clone(),
                            },
                        );
                        None
                    }
                })
            } else {
                self.report(
                    child.span().offset(),
                    ProblemKind::WrongArguments {
                        node: "key",
                        expected: "one argument: the key, such as `key \"bg\" colour=\"grove\"`",
                        found: arguments.len(),
                    },
                );
                None
            };
            let recorded = references.len();
            let colour = self.reference(child, &properties, "key", "colour", references);
            // Name the reference this key recorded, if it recorded one, by its block.
            if let Some(reference) = references.get_mut(recorded) {
                reference.rule = format!("`paint \"{label}\"`'s `key`");
            }
            let (Some(key), Some(colour)) = (key, colour) else {
                continue;
            };
            if let Some(&first_line) = key_lines.get(&key) {
                self.report(
                    child.span().offset(),
                    ProblemKind::Duplicate {
                        what: format!("the key `{key}`"),
                        first_line,
                    },
                );
            } else if let Some(&first_line) = colour_lines
                .get(colour.as_str())
                // kitty and Noctalia map settings, and one colour may fill several.
                .filter(|_| label != "kitty" && label != "noctalia")
            {
                self.report(
                    child.span().offset(),
                    ProblemKind::Duplicate {
                        what: format!("a rename of colour `{colour}`"),
                        first_line,
                    },
                );
            } else {
                key_lines.insert(key.clone(), line);
                colour_lines.insert(colour.as_str().to_owned(), line);
                keys.push((key, colour));
            }
        }
        Some(PaintBlock {
            target: target?,
            keys,
        })
    }

    fn rules(&mut self, node: &KdlNode) -> (Rules, Vec<Reference>) {
        self.no_annotations(node);
        let (arguments, properties) = split(node);
        self.properties("rules", &properties, &[]);
        if !arguments.is_empty() {
            self.report(
                node.span().offset(),
                ProblemKind::WrongArguments {
                    node: "rules",
                    expected: "no arguments, and the rules inside `{ ... }`",
                    found: arguments.len(),
                },
            );
        }

        let mut rules = Rules::default();
        let mut references = Vec::new();
        let mut first_lines: HashMap<&'static str, usize> = HashMap::new();
        let children = node.children().map(KdlDocument::nodes).unwrap_or_default();
        for child in children {
            let rule: &'static str = match child.name().value() {
                "background" => "background",
                "saturated" => "saturated",
                "petals" => "petals",
                other => {
                    self.report(
                        child.span().offset(),
                        ProblemKind::UnknownNode {
                            name: other.to_owned(),
                            within: "`rules`",
                            allowed: &["background", "saturated", "petals"],
                        },
                    );
                    continue;
                }
            };
            if let Some(&first_line) = first_lines.get(rule) {
                self.report(
                    child.span().offset(),
                    ProblemKind::Duplicate {
                        what: format!("the `{rule}` rule"),
                        first_line,
                    },
                );
                continue;
            }
            first_lines.insert(rule, self.line(child.span().offset()));
            self.no_annotations(child);
            self.no_children(child, rule);
            match rule {
                "background" => rules.background = self.background(child, &mut references),
                "saturated" => rules.saturated = self.saturated(child, &mut references),
                _ => rules.petals = self.petals(child),
            }
        }
        (rules, references)
    }

    fn background(
        &mut self,
        node: &KdlNode,
        references: &mut Vec<Reference>,
    ) -> Option<Background> {
        let (arguments, properties) = split(node);
        let properties = self.properties("background", &properties, &["from", "to", "direction"]);
        let kind = if arguments.len() == 1 {
            self.word(
                arguments[0],
                "the `background` kind",
                &["gradient"],
                |word| (word == "gradient").then_some(()),
            )
        } else {
            self.report(
                node.span().offset(),
                ProblemKind::WrongArguments {
                    node: "background",
                    expected: "one argument, `\"gradient\"`",
                    found: arguments.len(),
                },
            );
            None
        };
        let from = self.reference(node, &properties, "background", "from", references);
        let to = self.reference(node, &properties, "background", "to", references);
        let direction = self
            .required(node, &properties, "background", "direction")
            .and_then(|entry| {
                self.word(
                    entry,
                    "`background`'s `direction`",
                    &["vertical", "horizontal"],
                    |word| match word {
                        "vertical" => Some(Direction::Vertical),
                        "horizontal" => Some(Direction::Horizontal),
                        _ => None,
                    },
                )
            });
        kind?;
        Some(Background {
            from: from?,
            to: to?,
            direction: direction?,
        })
    }

    fn saturated(&mut self, node: &KdlNode, references: &mut Vec<Reference>) -> Option<Saturated> {
        let (arguments, properties) = split(node);
        let properties = self.properties("saturated", &properties, &["only", "use"]);
        self.no_arguments(
            node,
            "saturated",
            &arguments,
            "no arguments: `only=` and `use=`",
        );
        let only = self.reference(node, &properties, "saturated", "only", references);
        let use_ = self
            .required(node, &properties, "saturated", "use")
            .and_then(|entry| {
                self.word(entry, "`saturated`'s `use`", &["small-accents"], |word| {
                    (word == "small-accents").then_some(SaturatedUse::SmallAccents)
                })
            });
        Some(Saturated {
            only: only?,
            use_: use_?,
        })
    }

    fn petals(&mut self, node: &KdlNode) -> Option<Petals> {
        let (arguments, properties) = split(node);
        let properties = self.properties("petals", &properties, &["min", "max"]);
        self.no_arguments(
            node,
            "petals",
            &arguments,
            "no arguments: `min=` and `max=`",
        );
        let min = self
            .required(node, &properties, "petals", "min")
            .and_then(|entry| self.integer(entry, "`petals`'s `min`"));
        let max = self
            .required(node, &properties, "petals", "max")
            .and_then(|entry| self.integer(entry, "`petals`'s `max`"));
        let (min, max) = (min?, max?);
        match (u32::try_from(min), u32::try_from(max)) {
            (Ok(low), Ok(high)) if low >= 1 && low <= high => Some(Petals {
                min: low,
                max: high,
            }),
            _ => {
                self.report(node.span().offset(), ProblemKind::PetalRange { min, max });
                None
            }
        }
    }

    /// A required property that names a colour, recorded to check once every colour is known.
    fn reference(
        &mut self,
        node: &KdlNode,
        properties: &HashMap<String, &KdlEntry>,
        rule: &'static str,
        property: &'static str,
        references: &mut Vec<Reference>,
    ) -> Option<Name> {
        let entry = self.required(node, properties, rule, property)?;
        let text = self.string(entry, &format!("`{rule}`'s `{property}`"))?;
        references.push(Reference {
            name: text.to_owned(),
            offset: entry.span().offset(),
            rule: format!("`{rule}`'s `{property}`"),
        });
        // A name that breaks the naming rule can't be a colour, and is reported as unknown.
        Name::new(text)
    }

    fn required<'e>(
        &mut self,
        node: &KdlNode,
        properties: &HashMap<String, &'e KdlEntry>,
        rule: &'static str,
        property: &'static str,
    ) -> Option<&'e KdlEntry> {
        let entry = properties.get(property).copied();
        if entry.is_none() {
            self.report(
                node.span().offset(),
                ProblemKind::MissingProperty {
                    node: rule,
                    name: property,
                },
            );
        }
        entry
    }

    /// Checks a node's properties against the ones it takes, reporting unknown and repeated
    /// ones, and returns the known ones by name.
    fn properties<'e>(
        &mut self,
        node: &'static str,
        properties: &[&'e KdlEntry],
        allowed: &'static [&'static str],
    ) -> HashMap<String, &'e KdlEntry> {
        let mut known: HashMap<String, &KdlEntry> = HashMap::new();
        for &entry in properties {
            let Some(name) = entry.name().map(|name| name.value().to_owned()) else {
                continue;
            };
            if !allowed.contains(&name.as_str()) {
                self.report(
                    entry.span().offset(),
                    ProblemKind::UnknownProperty {
                        node,
                        name,
                        allowed,
                    },
                );
            } else if let Some(first) = known.get(&name) {
                let first_line = self.line(first.span().offset());
                self.report(
                    entry.span().offset(),
                    ProblemKind::Duplicate {
                        what: format!("`{node}`'s `{name}`"),
                        first_line,
                    },
                );
            } else {
                known.insert(name, entry);
            }
        }
        known
    }

    fn no_arguments(
        &mut self,
        node: &KdlNode,
        name: &'static str,
        arguments: &[&KdlEntry],
        expected: &'static str,
    ) {
        if !arguments.is_empty() {
            self.report(
                node.span().offset(),
                ProblemKind::WrongArguments {
                    node: name,
                    expected,
                    found: arguments.len(),
                },
            );
        }
    }

    fn no_children(&mut self, node: &KdlNode, name: &'static str) {
        if node.children().is_some() {
            self.report(
                node.span().offset(),
                ProblemKind::UnexpectedChildren { node: name },
            );
        }
    }

    fn no_annotations(&mut self, node: &KdlNode) {
        if let Some(annotation) = node.ty() {
            self.report(annotation.span().offset(), ProblemKind::TypeAnnotation);
        }
        for entry in node.entries() {
            if let Some(annotation) = entry.ty() {
                self.report(annotation.span().offset(), ProblemKind::TypeAnnotation);
            }
        }
    }

    fn string<'e>(&mut self, entry: &'e KdlEntry, what: &str) -> Option<&'e str> {
        match entry.value() {
            KdlValue::String(text) => Some(text),
            _ => {
                self.report(
                    entry.span().offset(),
                    ProblemKind::WrongType {
                        what: what.to_owned(),
                        expected: "a string, in quotes",
                    },
                );
                None
            }
        }
    }

    fn integer(&mut self, entry: &KdlEntry, what: &str) -> Option<i128> {
        match entry.value() {
            KdlValue::Integer(number) => Some(*number),
            _ => {
                self.report(
                    entry.span().offset(),
                    ProblemKind::WrongType {
                        what: what.to_owned(),
                        expected: "a whole number",
                    },
                );
                None
            }
        }
    }

    /// A string that must be one of `allowed`, turned into its value by `read`.
    fn word<T>(
        &mut self,
        entry: &KdlEntry,
        what: &str,
        allowed: &'static [&'static str],
        read: impl Fn(&str) -> Option<T>,
    ) -> Option<T> {
        let text = self.string(entry, what)?;
        let value = read(text);
        if value.is_none() {
            self.report(
                entry.span().offset(),
                ProblemKind::NotAllowed {
                    what: what.to_owned(),
                    value: text.to_owned(),
                    allowed,
                },
            );
        }
        value
    }

    fn name(&mut self, entry: &KdlEntry, what: &str, kind: &'static str) -> Option<Name> {
        let text = self.string(entry, what)?;
        let name = Name::new(text);
        if name.is_none() {
            self.report(
                entry.span().offset(),
                ProblemKind::InvalidName {
                    what: kind,
                    name: text.to_owned(),
                },
            );
        }
        name
    }
}

/// A node's arguments and properties, in file order.
fn split(node: &KdlNode) -> (Vec<&KdlEntry>, Vec<&KdlEntry>) {
    node.entries()
        .iter()
        .partition(|entry| entry.name().is_none())
}

fn string_text(entry: &KdlEntry) -> Option<String> {
    match entry.value() {
        KdlValue::String(text) => Some(text.clone()),
        _ => None,
    }
}
