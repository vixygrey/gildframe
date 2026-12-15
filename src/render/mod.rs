//! Renders SVG to PNG with the bundled Liberation faces only
//! ([ADR-0007](../../docs/decisions/0007-banner-and-png.md)).
//!
//! No installed font is ever consulted, so the same SVG renders the same everywhere. Text
//! the bundled faces can't set is refused, not substituted or dropped, and SVG that links
//! images is refused, so rendering never reads another file.

use std::fmt;
use std::sync::Mutex;

use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{Font, FontFamily, FontStyle, Options, Resolvers, Tree};
use resvg::usvg::{FontData, FontKey, FontResolver};

/// The bundled faces, from `fonts/` (see its README for their source).
const SERIF: &[u8] = include_bytes!("../../fonts/LiberationSerif-Regular.ttf");
const SERIF_ITALIC: &[u8] = include_bytes!("../../fonts/LiberationSerif-Italic.ttf");
const SANS: &[u8] = include_bytes!("../../fonts/LiberationSans-Regular.ttf");

const SERIF_KEY: FontKey = FontKey(0);
const SERIF_ITALIC_KEY: FontKey = FontKey(1);
const SANS_KEY: FontKey = FontKey(2);

/// The bundled faces' file data, for tests that check `frame`'s metrics against them.
pub const FACES: [(&str, &[u8]); 3] = [
    ("Liberation Serif", SERIF),
    ("Liberation Serif Italic", SERIF_ITALIC),
    ("Liberation Sans", SANS),
];

/// Why an SVG couldn't be rendered.
#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// The SVG doesn't parse.
    Svg(String),
    /// The SVG links images, which rendering won't read.
    Image,
    /// Text the bundled faces can't set, each problem once.
    Fonts(Vec<String>),
    /// The image would be empty or too large to allocate.
    Size { width: f32, height: f32 },
    /// Encoding the PNG failed.
    Encode(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Svg(message) => {
                write!(f, "the SVG doesn't parse: {message}\n  fix the SVG")
            }
            Self::Image => write!(
                f,
                "the SVG links an image with `<image>`, which render won't read\n  remove the `<image>`; render draws only what the SVG itself holds"
            ),
            Self::Fonts(problems) => {
                write!(f, "the bundled fonts can't set this SVG's text:")?;
                for problem in problems {
                    write!(f, "\n  - {problem}")?;
                }
                write!(
                    f,
                    "\n  set the text in `Liberation Serif` (regular or italic) or `Liberation Sans` (regular), or `serif` or `sans-serif`"
                )
            }
            Self::Size { width, height } => write!(
                f,
                "the image would be {width} x {height} px, which can't be rendered\n  give the SVG a size, or a smaller --scale"
            ),
            Self::Encode(message) => write!(f, "encoding the PNG failed: {message}"),
        }
    }
}

impl std::error::Error for Error {}

/// Renders `svg` to PNG at `scale` times its own size.
pub fn png(svg: &str, scale: f32) -> Result<Vec<u8>, Error> {
    let tree = tree(svg)?;
    let size = tree.size();
    let (width, height) = (size.width() * scale, size.height() * scale);
    let mut pixmap = Pixmap::new(width.round() as u32, height.round() as u32)
        .ok_or(Error::Size { width, height })?;
    resvg::render(
        &tree,
        Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    pixmap
        .encode_png()
        .map_err(|e| Error::Encode(e.to_string()))
}

/// Renders `svg` over what `canvas` already holds, at `scale` times its own size
/// ([ADR-0010](../../docs/decisions/0010-text-over-art.md)).
pub fn over(svg: &str, scale: f32, canvas: &mut Pixmap) -> Result<(), Error> {
    let tree = tree(svg)?;
    resvg::render(
        &tree,
        Transform::from_scale(scale, scale),
        &mut canvas.as_mut(),
    );
    Ok(())
}

/// Parses `svg` with the bundled faces only, refusing linked images and text they can't set.
fn tree(svg: &str) -> Result<Tree, Error> {
    let document = roxmltree::Document::parse(svg).map_err(|e| Error::Svg(e.to_string()))?;
    if document
        .descendants()
        .any(|n| n.is_element() && n.tag_name().name() == "image")
    {
        return Err(Error::Image);
    }

    let fonts = BundledFonts::default();
    let options = Options {
        // Text with no `font-family` is set in Liberation Serif (ADR-0007).
        font_family: "Liberation Serif".to_owned(),
        ..Options::default()
    };
    let resolvers = Resolvers {
        font: &fonts,
        ..Resolvers::default()
    };
    let tree = Tree::from_str(svg, &options, &resolvers).map_err(|e| Error::Svg(e.to_string()))?;
    let problems = fonts.problems();
    if problems.is_empty() {
        Ok(tree)
    } else {
        Err(Error::Fonts(problems))
    }
}

/// Serves only the bundled faces, and records every request it can't serve.
#[derive(Default)]
struct BundledFonts {
    problems: Mutex<Vec<String>>,
}

impl BundledFonts {
    fn note(&self, problem: String) {
        // A poisoned lock means another render thread panicked; the problems recorded so
        // far are still the truth, so keep using them.
        let mut problems = self
            .problems
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if !problems.contains(&problem) {
            problems.push(problem);
        }
    }

    fn problems(&self) -> Vec<String> {
        self.problems
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }
}

/// Which bundled family a `font-family` entry means, if any.
fn family_of(family: &FontFamily) -> Option<&'static str> {
    match family {
        FontFamily::Serif => Some("serif"),
        FontFamily::SansSerif => Some("sans"),
        FontFamily::Named(name) if name.eq_ignore_ascii_case("Liberation Serif") => Some("serif"),
        FontFamily::Named(name) if name.eq_ignore_ascii_case("Liberation Sans") => Some("sans"),
        _ => None,
    }
}

fn describe(families: &[FontFamily]) -> String {
    families
        .iter()
        .map(|family| match family {
            FontFamily::Serif => "serif".to_owned(),
            FontFamily::SansSerif => "sans-serif".to_owned(),
            FontFamily::Cursive => "cursive".to_owned(),
            FontFamily::Fantasy => "fantasy".to_owned(),
            FontFamily::Monospace => "monospace".to_owned(),
            FontFamily::Named(name) => format!("`{name}`"),
        })
        .collect::<Vec<_>>()
        .join(", ")
}

impl FontResolver for BundledFonts {
    fn select_font(&self, font: &Font) -> Option<FontKey> {
        let Some(family) = font.families().iter().find_map(family_of) else {
            self.note(format!(
                "`font-family: {}` names no bundled face",
                describe(font.families())
            ));
            return None;
        };
        if font.weight() >= 600 {
            self.note(format!(
                "text asks for weight {}, and only regular faces are bundled",
                font.weight()
            ));
            return None;
        }
        let italic = font.style() != FontStyle::Normal;
        match (family, italic) {
            ("serif", false) => Some(SERIF_KEY),
            ("serif", true) => Some(SERIF_ITALIC_KEY),
            ("sans", false) => Some(SANS_KEY),
            _ => {
                self.note("text asks for an italic sans face, which isn't bundled".to_owned());
                None
            }
        }
    }

    fn select_fallback(&self, c: char, _font: &Font, _used: &[FontKey]) -> Option<FontKey> {
        self.note(format!(
            "the character {c:?} (U+{:04X}) isn't in the bundled faces",
            u32::from(c)
        ));
        None
    }

    fn load(&self, key: FontKey) -> Option<FontData> {
        match key {
            SERIF_KEY => Some(FontData::new(SERIF, 0)),
            SERIF_ITALIC_KEY => Some(FontData::new(SERIF_ITALIC, 0)),
            SANS_KEY => Some(FontData::new(SANS, 0)),
            // Invariant: `select_font` returns only the three keys above.
            other => unreachable!("render asked to load an unknown face {other:?}"),
        }
    }
}

#[cfg(test)]
mod tests;
