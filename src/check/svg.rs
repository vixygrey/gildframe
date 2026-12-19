//! SVG art: colours, petals, the saturated colour and text contrast (the check decision).
//!
//! Paint is resolved here: presentation attributes, the `style` attribute, inheritance,
//! `currentColor`, and `<use>` with its transform. An SVG with a CSS `<style>` element is
//! refused, so nothing is half-checked.

use std::collections::HashMap;
use std::str::FromStr;

use roxmltree::{Document, Node};
use svgtypes::{Color, Length, LengthUnit, Paint, PaintFallback, SimplePathSegment};

use super::contrast::{self, LARGE_TEXT, NORMAL_TEXT};
use super::geometry::{Affine, Bounds};
use super::{Finding, FindingKind, Position, in_palette, off_palette};
use crate::palette::{Hex, Palette};

const XLINK: &str = "http://www.w3.org/1999/xlink";

/// Properties whose values are colours.
const PAINT: &[&str] = &["fill", "stroke"];
const COLOUR: &[&str] = &["stop-color", "flood-color", "lighting-color", "color"];

/// Elements that are never drawn where they stand; `<use>` can still draw what's inside
/// `<defs>` and `<symbol>`.
const NOT_DRAWN: &[&str] = &[
    "defs",
    "symbol",
    "clipPath",
    "mask",
    "pattern",
    "marker",
    "linearGradient",
    "radialGradient",
    "filter",
    "title",
    "desc",
    "metadata",
];

/// How deep `<use>` may nest before it is taken to be a loop.
const MAX_USE_DEPTH: usize = 32;

/// The share of the canvas the saturated colour may fill on one shape (the check decision).
const SMALL_ACCENT_SHARE: f64 = 0.01;

type Uncheckable = (String, String);

pub(super) fn check(
    palette: &Palette,
    text: &str,
) -> Result<(Vec<Finding>, Vec<String>), Uncheckable> {
    let document = Document::parse(text).map_err(|error| {
        (
            format!("it isn't well-formed XML: {error}"),
            "fix the XML; check reads SVG files".to_owned(),
        )
    })?;
    if let Some(style) = document
        .descendants()
        .find(|n| n.is_element() && n.tag_name().name() == "style")
    {
        let at = document.text_pos_at(style.range().start);
        return Err((
            format!(
                "it has a CSS `<style>` stylesheet at line {}, column {}, which check can't resolve",
                at.row, at.col
            ),
            "write the colours as attributes on the elements; CSS stylesheets aren't supported (the check decision)"
                .to_owned(),
        ));
    }

    let mut walker = Walker::new(palette, &document);
    walker.colours();
    let root = document.root_element();
    walker.walk(root, State::initial(), 0)?;
    walker.petal_rule(root);
    walker.findings.sort_by_key(|f| f.at);
    Ok((walker.findings, walker.notes))
}

/// What an element inherits, and the transform to the canvas.
#[derive(Debug, Clone, Copy)]
struct State {
    transform: Affine,
    fill: Fill,
    /// The `color` property, which `currentColor` names.
    colour: Hex,
    /// Font size in px, or `None` when it uses another unit (judged as normal text).
    font_size: Option<f64>,
    font_weight: u16,
}

impl State {
    fn initial() -> Self {
        let black = Hex::from_rgb([0, 0, 0]);
        Self {
            transform: Affine::IDENTITY,
            fill: Fill::Colour(black),
            colour: black,
            font_size: Some(16.0),
            font_weight: 400,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Fill {
    None,
    Colour(Hex),
    /// A gradient or pattern, whose colours are checked through its stops.
    Reference,
}

struct Walker<'a, 'input> {
    palette: &'a Palette,
    document: &'a Document<'input>,
    ids: HashMap<&'a str, Node<'a, 'input>>,
    saturated: Option<Hex>,
    backgrounds: Vec<Hex>,
    petals: usize,
    findings: Vec<Finding>,
    notes: Vec<String>,
}

impl<'a, 'input> Walker<'a, 'input> {
    fn new(palette: &'a Palette, document: &'a Document<'input>) -> Self {
        let ids = document
            .descendants()
            .filter_map(|n| n.attribute("id").map(|id| (id, n)))
            .collect();
        let colour_of =
            |name: &crate::palette::Name| palette.colour(name.as_str()).map(|c| c.value());
        let rules = palette.rules();
        let saturated = rules.saturated.as_ref().and_then(|s| colour_of(&s.only));
        let backgrounds = rules
            .background
            .as_ref()
            .map(|b| [&b.from, &b.to].into_iter().filter_map(colour_of).collect())
            .unwrap_or_default();
        Self {
            palette,
            document,
            ids,
            saturated,
            backgrounds,
            petals: 0,
            findings: Vec::new(),
            notes: Vec::new(),
        }
    }

    fn position(&self, offset: usize) -> (usize, usize) {
        let at = self.document.text_pos_at(offset);
        (at.row as usize, at.col as usize)
    }

    fn note_at(&mut self, node: Node, what: &str) {
        let (line, column) = self.position(node.range().start);
        self.notes
            .push(format!("line {line}, column {column}: {what}"));
    }

    /// Every colour anywhere in the file, drawn or not, must be a palette colour.
    fn colours(&mut self) {
        for node in self.document.descendants().filter(Node::is_element) {
            for attribute in node.attributes() {
                let name = attribute.name();
                let start = attribute.range_value().start;
                if name == "style" {
                    for (offset, property, value) in declarations(attribute.value()) {
                        self.colour_value(node, property, value, start + offset);
                    }
                } else {
                    self.colour_value(node, name, attribute.value(), start);
                }
            }
        }
    }

    fn colour_value(&mut self, node: Node, property: &str, value: &str, offset: usize) {
        let colours: Vec<Color> = if PAINT.contains(&property) {
            match Paint::from_str(value) {
                Ok(Paint::Color(colour)) => vec![colour],
                Ok(Paint::FuncIRI(_, Some(PaintFallback::Color(colour)))) => vec![colour],
                Ok(_) => Vec::new(),
                Err(_) => {
                    self.note_at(
                        node,
                        &format!("can't read `{property}` value `{value}`; it wasn't checked"),
                    );
                    Vec::new()
                }
            }
        } else if COLOUR.contains(&property) {
            match value.trim() {
                "currentColor" | "inherit" | "none" => Vec::new(),
                text => match Color::from_str(text) {
                    Ok(colour) => vec![colour],
                    Err(_) => {
                        self.note_at(
                            node,
                            &format!("can't read `{property}` value `{value}`; it wasn't checked"),
                        );
                        Vec::new()
                    }
                },
            }
        } else {
            return;
        };
        for colour in colours {
            let hex = hex(colour);
            if !in_palette(self.palette, hex) {
                let (line, column) = self.position(offset);
                self.findings.push(off_palette(
                    Position::Text { line, column },
                    hex,
                    value.trim(),
                    self.palette,
                ));
            }
        }
    }

    /// Draws `node` and what's inside it, unless it is never drawn where it stands.
    fn walk(
        &mut self,
        node: Node<'a, 'input>,
        inherited: State,
        depth: usize,
    ) -> Result<(), Uncheckable> {
        if !node.is_element() || NOT_DRAWN.contains(&node.tag_name().name()) {
            return Ok(());
        }
        self.draw(node, inherited, depth)
    }

    /// Draws `node` and what's inside it.
    fn draw(
        &mut self,
        node: Node<'a, 'input>,
        inherited: State,
        depth: usize,
    ) -> Result<(), Uncheckable> {
        let state = self.state(node, inherited);
        if is_petal(node) {
            self.petals += 1;
        }
        match node.tag_name().name() {
            "use" => return self.draw_use(node, state, depth),
            "rect" | "circle" | "ellipse" | "polygon" | "polyline" | "path" => {
                self.shape(node, state)
            }
            "text" | "tspan" if has_text(node) => self.text(node, state),
            _ => {}
        }
        for child in node.children() {
            self.walk(child, state, depth)?;
        }
        Ok(())
    }

    /// Draws what a `<use>` references, moved by its `x` and `y`, even from inside `<defs>`.
    fn draw_use(
        &mut self,
        node: Node<'a, 'input>,
        state: State,
        depth: usize,
    ) -> Result<(), Uncheckable> {
        if depth >= MAX_USE_DEPTH {
            let (line, column) = self.position(node.range().start);
            return Err((
                format!(
                    "its `<use>` elements nest more than {MAX_USE_DEPTH} deep at line {line}, column {column}, or form a loop"
                ),
                "make sure no `<use>` draws an element that contains it".to_owned(),
            ));
        }
        let href = node
            .attribute("href")
            .or_else(|| node.attribute((XLINK, "href")));
        let Some(target) = href
            .and_then(|h| h.strip_prefix('#'))
            .and_then(|id| self.ids.get(id).copied())
        else {
            self.note_at(
                node,
                &format!(
                    "`<use>` draws `{}`, which isn't in the file; nothing was drawn",
                    href.unwrap_or("")
                ),
            );
            return Ok(());
        };
        let (Some(x), Some(y)) = (offset(node, "x"), offset(node, "y")) else {
            self.note_at(node, "this `<use>` places its copy in units other than px, so what it draws wasn't judged");
            return Ok(());
        };
        let moved = State {
            transform: state.transform.then(Affine::translate(x, y)),
            ..state
        };
        if target.tag_name().name() == "symbol" {
            let symbol = self.state(target, moved);
            if is_petal(target) {
                self.petals += 1;
            }
            for child in target.children() {
                self.walk(child, symbol, depth + 1)?;
            }
            return Ok(());
        }
        self.draw(target, moved, depth + 1)
    }

    /// The element's state: its own transform, and its properties over the inherited ones.
    fn state(&mut self, node: Node, inherited: State) -> State {
        let mut state = inherited;
        if let Some(transform) = node.attribute("transform") {
            match svgtypes::Transform::from_str(transform) {
                Ok(t) => state.transform = inherited.transform.then(Affine::from(t)),
                Err(_) => self.note_at(node, &format!("can't read `transform` `{transform}`; shapes inside it were sized without it")),
            }
        }
        // An unreadable `color` is noted by `colours`; the inherited one stays.
        if let Some(value) = property(node, "color")
            && let Ok(colour) = Color::from_str(value.trim())
        {
            state.colour = hex(colour);
        }
        if let Some(value) = property(node, "fill") {
            state.fill = match Paint::from_str(value) {
                Ok(Paint::None) => Fill::None,
                Ok(Paint::Color(colour)) => Fill::Colour(hex(colour)),
                Ok(Paint::CurrentColor) => Fill::Colour(state.colour),
                Ok(Paint::Inherit) => inherited.fill,
                // A gradient, a pattern, or a value that can't be read (noted by `colours`):
                // there is no one colour to judge.
                Ok(_) | Err(_) => Fill::Reference,
            };
        }
        if let Some(value) = property(node, "font-size") {
            state.font_size = match Length::from_str(value.trim()) {
                Ok(Length {
                    number,
                    unit: LengthUnit::None | LengthUnit::Px,
                }) => Some(number),
                Ok(Length {
                    number,
                    unit: LengthUnit::Pt,
                }) => Some(number * 4.0 / 3.0),
                _ if value.trim() == "inherit" => inherited.font_size,
                _ => None,
            };
        }
        if let Some(value) = property(node, "font-weight") {
            state.font_weight = match value.trim() {
                "bold" | "bolder" => 700,
                "normal" | "lighter" => 400,
                "inherit" => inherited.font_weight,
                // An unreadable weight counts as normal, the stricter case for contrast.
                number => number.parse().unwrap_or(400),
            };
        }
        state
    }

    /// The saturated colour may fill only small shapes.
    fn shape(&mut self, node: Node, state: State) {
        let Some(saturated) = self.saturated else {
            return;
        };
        if state.fill != Fill::Colour(saturated) {
            return;
        }
        let Some(canvas) = self.canvas_area() else {
            self.note_at(node, "the canvas has no `viewBox`, or `width` and `height` in px, so this saturated fill's size wasn't judged");
            return;
        };
        let Some(bounds) = shape_bounds(node) else {
            self.note_at(node, "this shape's size can't be read (units other than px, or no points), so its saturated fill wasn't judged");
            return;
        };
        let share = bounds.transformed(state.transform).area() / canvas;
        if share > SMALL_ACCENT_SHARE {
            let (line, column) = self.position(node.range().start);
            let percent = (share * 1000.0).round() / 10.0;
            let colour = saturated.to_string();
            self.findings.push(Finding {
                at: Position::Text { line, column },
                message: format!(
                    "the saturated colour {colour} fills a `<{}>` covering {percent}% of the canvas; it may fill only small accents, up to 1%",
                    node.tag_name().name()
                ),
                fix: "use it for a stroke or a small accent, or fill the shape with another palette colour".to_owned(),
                kind: FindingKind::SaturatedLargeFill {
                    colour,
                    percent_of_canvas: percent,
                },
            });
        }
    }

    /// Text: never in the saturated colour, and readable on the background.
    fn text(&mut self, node: Node, state: State) {
        let (line, column) = self.position(node.range().start);
        let colour = match state.fill {
            Fill::None => return,
            Fill::Reference => {
                self.note_at(node, "this text is filled with a gradient, a pattern or a paint that can't be read, so its contrast wasn't judged");
                return;
            }
            Fill::Colour(colour) => colour,
        };
        if Some(colour) == self.saturated {
            self.findings.push(Finding {
                at: Position::Text { line, column },
                kind: FindingKind::SaturatedTextFill {
                    colour: colour.to_string(),
                },
                message: format!("text is filled with the saturated colour {colour}, which is for small accents, never text"),
                fix: "fill the text with a text colour from the palette".to_owned(),
            });
        }
        if self.backgrounds.is_empty() {
            let note = "contrast wasn't judged: the palette has no `background` rule".to_owned();
            if !self.notes.contains(&note) {
                self.notes.push(note);
            }
            return;
        }
        let Some((background, ratio)) = self
            .backgrounds
            .iter()
            .map(|&b| (b, contrast::ratio(colour, b)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
        else {
            return;
        };
        let large = state
            .font_size
            .is_some_and(|size| size >= 24.0 || (size >= 18.66 && state.font_weight >= 700));
        let required = if large { LARGE_TEXT } else { NORMAL_TEXT };
        if ratio < required {
            let shown = (ratio * 100.0).floor() / 100.0;
            self.findings.push(Finding {
                at: Position::Text { line, column },
                kind: FindingKind::Contrast {
                    text: colour.to_string(),
                    background: background.to_string(),
                    ratio: shown,
                    required,
                },
                message: format!(
                    "text in {colour} has {shown}:1 contrast on the background {background}; {} text needs {required}:1 (WCAG AA)",
                    if large { "large" } else { "normal" }
                ),
                fix: "use a lighter or darker text colour from the palette, or make the text large".to_owned(),
            });
        }
    }

    /// The canvas area: the root's `viewBox`, or its `width` by `height` in px.
    fn canvas_area(&self) -> Option<f64> {
        let root = self.document.root_element();
        if let Some(view_box) = root.attribute("viewBox") {
            let view_box = svgtypes::ViewBox::from_str(view_box).ok()?;
            return Some(view_box.w * view_box.h).filter(|area| *area > 0.0);
        }
        Some(length(root, "width")? * length(root, "height")?).filter(|area| *area > 0.0)
    }

    fn petal_rule(&mut self, root: Node) {
        let Some(petals) = self.palette.rules().petals else {
            return;
        };
        let found = self.petals;
        if found < petals.min as usize || found > petals.max as usize {
            let (line, column) = self.position(root.range().start);
            self.findings.push(Finding {
                at: Position::Text { line, column },
                kind: FindingKind::PetalCount {
                    found,
                    min: petals.min,
                    max: petals.max,
                },
                message: format!(
                    "the art has {found} petal(s); the palette's `petals` rule allows {} to {}",
                    petals.min, petals.max
                ),
                fix: "add or remove petals; a petal is marked with `id=\"petal\"`, an id starting `petal-`, or `class=\"petal\"`"
                    .to_owned(),
            });
        }
    }
}

/// `name: value` declarations in a `style` attribute, with each value's byte offset.
fn declarations(style: &str) -> Vec<(usize, &str, &str)> {
    let mut found = Vec::new();
    let mut at = 0;
    for declaration in style.split(';') {
        if let Some((name, value)) = declaration.split_once(':') {
            let value_start = at + name.len() + 1;
            let trimmed_start = value.len() - value.trim_start().len();
            let value = value.trim().trim_end_matches("!important").trim_end();
            found.push((value_start + trimmed_start, name.trim(), value));
        }
        at += declaration.len() + 1;
    }
    found
}

/// A property's value: the `style` attribute's declaration if there is one, else the
/// presentation attribute.
fn property<'n>(node: Node<'n, '_>, name: &str) -> Option<&'n str> {
    node.attribute("style")
        .and_then(|style| {
            declarations(style)
                .into_iter()
                .rev()
                .find(|(_, property, _)| *property == name)
                .map(|(_, _, value)| value)
        })
        .or_else(|| node.attribute(name))
}

fn is_petal(node: Node) -> bool {
    node.attribute("id")
        .is_some_and(|id| id == "petal" || id.starts_with("petal-"))
        || node
            .attribute("class")
            .is_some_and(|class| class.split_whitespace().any(|c| c == "petal"))
}

/// Whether the element directly holds visible text.
fn has_text(node: Node) -> bool {
    node.children()
        .any(|child| child.is_text() && child.text().is_some_and(|t| !t.trim().is_empty()))
}

fn hex(colour: Color) -> Hex {
    Hex::from_rgb([colour.red, colour.green, colour.blue])
}

/// A length attribute in px (or unitless); `None` when absent or in another unit.
fn length(node: Node, name: &str) -> Option<f64> {
    match Length::from_str(node.attribute(name)?.trim()).ok()? {
        Length {
            number,
            unit: LengthUnit::None | LengthUnit::Px,
        } => Some(number),
        _ => None,
    }
}

/// A `<use>` offset: 0 when absent, `None` in a unit other than px.
fn offset(node: Node, name: &str) -> Option<f64> {
    match node.attribute(name) {
        None => Some(0.0),
        Some(_) => length(node, name),
    }
}

/// The shape's bounding box in its own coordinates. A path's box includes its curves'
/// control points, so it can be larger than the drawn curve (the check decision).
fn shape_bounds(node: Node) -> Option<Bounds> {
    let number = |name: &str| offset(node, name);
    match node.tag_name().name() {
        "rect" => {
            let (x, y) = (number("x")?, number("y")?);
            Bounds::of([
                (x, y),
                (x + length(node, "width")?, y + length(node, "height")?),
            ])
        }
        "circle" => {
            let (cx, cy, r) = (number("cx")?, number("cy")?, length(node, "r")?);
            Bounds::of([(cx - r, cy - r), (cx + r, cy + r)])
        }
        "ellipse" => {
            let (cx, cy) = (number("cx")?, number("cy")?);
            let (rx, ry) = (length(node, "rx")?, length(node, "ry")?);
            Bounds::of([(cx - rx, cy - ry), (cx + rx, cy + ry)])
        }
        "polygon" | "polyline" => {
            Bounds::of(svgtypes::PointsParser::from(node.attribute("points")?))
        }
        "path" => {
            let mut points = Vec::new();
            // Drawing stops at the first error in a path's data, so measuring does too.
            for segment in
                svgtypes::SimplifyingPathParser::from(node.attribute("d")?).map_while(Result::ok)
            {
                match segment {
                    SimplePathSegment::MoveTo { x, y } | SimplePathSegment::LineTo { x, y } => {
                        points.push((x, y))
                    }
                    SimplePathSegment::CurveTo {
                        x1,
                        y1,
                        x2,
                        y2,
                        x,
                        y,
                    } => {
                        points.extend([(x1, y1), (x2, y2), (x, y)]);
                    }
                    SimplePathSegment::Quadratic { x1, y1, x, y } => {
                        points.extend([(x1, y1), (x, y)])
                    }
                    SimplePathSegment::ClosePath => {}
                }
            }
            Bounds::of(points)
        }
        _ => None,
    }
}
