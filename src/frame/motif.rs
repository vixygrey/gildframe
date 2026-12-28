//! Room motifs, drawn in code from the palette's roles ([motifs](../../docs/decisions/motifs.md)).
//!
//! Each motif stands on the ground band in the slot on the right where the placeholder
//! draws its moon, in place of that moon, and is drawn only from palette roles.

use super::{Layout, num, push_line};
use crate::palette::Hex;

/// A room's motif, named for the room's repository.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motif {
    /// Gildframe, the gallery: an ornate empty portrait frame in Bone line-work, with a
    /// petal caught on its lower edge.
    Gildframe,
}

impl Motif {
    /// The motif's name, the room's repository name, as `--motif` takes it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Gildframe => "gildframe",
        }
    }

    /// How many of the piece's petals the motif draws itself, out of the palette's count.
    pub(super) fn petals(self) -> u32 {
        match self {
            Self::Gildframe => 1,
        }
    }

    /// Draws the motif into `svg`, standing on the ground band in the moon's slot. A motif
    /// whose room has a moon draws it here; the placeholder's moon isn't drawn.
    pub(super) fn draw(self, svg: &mut String, layout: &Layout, colours: &Colours) {
        match self {
            Self::Gildframe => portrait_frame(svg, &Slot::of(layout), colours, layout),
        }
    }
}

/// The colours a motif may draw with, each from a palette role.
pub(super) struct Colours {
    /// Bone line-work, from the `moon` role.
    pub line: Hex,
}

/// The motif's slot: the moon's width, from the moon's top down to the ground band.
struct Slot {
    left: f64,
    right: f64,
    bottom: f64,
}

impl Slot {
    fn of(layout: &Layout) -> Self {
        Self {
            left: layout.moon_x - layout.moon_r,
            right: layout.moon_x + layout.moon_r,
            bottom: layout.ground_top,
        }
    }

    fn width(&self) -> f64 {
        self.right - self.left
    }
}

/// The masthead's slot width, which the frame's strokes and ornaments are sized for.
const BASE_WIDTH: f64 = 210.0;

/// Gildframe's motif: a portrait frame of three borders, rosettes at its corners, lozenges
/// on its sides, leaves curling from its top corners, a shell crest, and a petal caught on
/// its lower edge.
fn portrait_frame(svg: &mut String, slot: &Slot, colours: &Colours, layout: &Layout) {
    let k = slot.width() / BASE_WIDTH;
    let width = slot.width() * 0.72;
    let height = width * 1.3;
    let cx = f64::midpoint(slot.left, slot.right);
    let (x0, x1) = (cx - width / 2.0, cx + width / 2.0);
    let y1 = slot.bottom - 2.0 * k;
    let y0 = y1 - height;
    let line = colours.line;

    push_line(
        svg,
        format_args!(
            r#"<g id="motif-gildframe" fill="none" stroke="{line}" stroke-linejoin="round" stroke-linecap="round">"#
        ),
    );
    // Three borders: the outer moulding, an inner bead, and the sight edge.
    for (inset, stroke) in [(0.0, 3.0), (9.0, 1.5), (16.0, 1.0)] {
        let inset = inset * k;
        push_line(
            svg,
            format_args!(
                r#"<rect x="{}" y="{}" width="{}" height="{}" stroke-width="{}"/>"#,
                num(x0 + inset),
                num(y0 + inset),
                num(width - 2.0 * inset),
                num(height - 2.0 * inset),
                num(stroke * k)
            ),
        );
    }
    // A rosette in each corner, between the moulding and the bead, and a lozenge midway
    // down each side.
    let r = 3.0 * k;
    let at = 4.5 * k;
    for (x, y) in [
        (x0 + at, y0 + at),
        (x1 - at, y0 + at),
        (x0 + at, y1 - at),
        (x1 - at, y1 - at),
    ] {
        push_line(
            svg,
            format_args!(
                r#"<circle cx="{}" cy="{}" r="{}" stroke-width="{}"/>"#,
                num(x),
                num(y),
                num(r),
                num(k)
            ),
        );
    }
    let mid = f64::midpoint(y0, y1);
    for x in [x0 + at, x1 - at] {
        push_line(
            svg,
            format_args!(
                r#"<path d="M{} {} L{} {} L{} {} L{} {} Z" stroke-width="{}"/>"#,
                num(x),
                num(mid - 6.0 * k),
                num(x + 3.0 * k),
                num(mid),
                num(x),
                num(mid + 6.0 * k),
                num(x - 3.0 * k),
                num(mid),
                num(k)
            ),
        );
    }
    // The shell crest above the top edge: its outline, three ribs, and a finial.
    let (half, rise) = (24.0 * k, 16.0 * k);
    push_line(
        svg,
        format_args!(
            r#"<path d="M{} {y0} C{} {} {} {} {cx} {} C{} {} {} {} {} {y0}" stroke-width="{}"/>"#,
            num(cx - half),
            num(cx - half),
            num(y0 - 0.65 * rise),
            num(cx - 0.6 * half),
            num(y0 - rise),
            num(y0 - rise),
            num(cx + 0.6 * half),
            num(y0 - rise),
            num(cx + half),
            num(y0 - 0.65 * rise),
            num(cx + half),
            num(2.0 * k),
            y0 = num(y0),
            cx = num(cx)
        ),
    );
    for (dx, dy) in [
        (-0.75, 0.45),
        (-0.4, 0.85),
        (0.0, 1.0),
        (0.4, 0.85),
        (0.75, 0.45),
    ] {
        push_line(
            svg,
            format_args!(
                r#"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke-width="{}"/>"#,
                num(cx),
                num(y0),
                num(cx + dx * half),
                num(y0 - dy * rise),
                num(k)
            ),
        );
    }
    push_line(
        svg,
        format_args!(
            r#"<circle cx="{}" cy="{}" r="{}" stroke-width="{}"/>"#,
            num(cx),
            num(y0 - rise - 3.0 * k),
            num(2.5 * k),
            num(k)
        ),
    );
    // A leaf curling out and up from each top corner.
    for (x, out) in [(x0, -1.0), (x1, 1.0)] {
        push_line(
            svg,
            format_args!(
                r#"<path d="M{} {} C{} {} {} {} {} {} C{} {} {} {} {} {}" stroke-width="{}"/>"#,
                num(x),
                num(y0 + 22.0 * k),
                num(x + out * 9.0 * k),
                num(y0 + 16.0 * k),
                num(x + out * 10.0 * k),
                num(y0 + 2.0 * k),
                num(x + out * 4.0 * k),
                num(y0 - 4.0 * k),
                num(x + out * 1.0 * k),
                num(y0 - 7.0 * k),
                num(x + out * 5.0 * k),
                num(y0 - 11.0 * k),
                num(x + out * 8.0 * k),
                num(y0 - 8.0 * k),
                num(1.5 * k)
            ),
        );
    }
    push_line(svg, format_args!("</g>"));
    // The petal caught on the lower edge, one of the piece's petals.
    push_line(
        svg,
        format_args!(
            r##"<use href="#petal" transform="translate({} {}) rotate(115) scale({})"/>"##,
            num(x0 + 0.68 * width),
            num(y1 - 2.0 * k),
            num(layout.petal_scale.0)
        ),
    );
}
