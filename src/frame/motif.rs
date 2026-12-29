//! Room motifs, drawn in code from the palette's roles ([motifs](../../docs/decisions/motifs.md)).
//!
//! Each motif stands on the ground band in the slot on the right where the placeholder
//! draws its moon, in place of that moon, and is drawn only from palette roles.

use std::fmt;

use super::{Layout, num, push_line};
use crate::palette::Hex;

/// Declares [`Motif`] and [`Motif::ALL`] from one list, so every motif in the catalogue
/// is in `ALL` and the tests that loop over it check every motif (#107).
macro_rules! catalogue {
    ($($(#[$meta:meta])* $motif:ident,)+) => {
        /// A room's motif, named for the room's repository.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Motif {
            $($(#[$meta])* $motif,)+
        }

        impl Motif {
            /// Every motif in the catalogue, in the order it is declared.
            pub const ALL: [Self; [$(Self::$motif),+].len()] = [$(Self::$motif),+];
        }
    };
}

catalogue! {
    /// vixygrey, the front gate: a gothic manor against a full moon, a blossoming branch
    /// across the moon.
    Vixygrey,
    /// Wychhollow, the manor: a gabled manor with two spired towers under a full moon.
    Wychhollow,
    /// Briarcrypt, the strongroom: a briar-wrapped iron door with a glowing keyhole.
    Briarcrypt,
    /// Hexward, the scrying room: a unicursal hexagram sigil in a hexagon, a crescent at its heart.
    HexwardMcp,
    /// Malefica, the inquest: scales before a full moon, weighing a petal against a gem.
    MaleficaMcp,
    /// Hallow, the threshold: candles on a doorstep under a crescent moon.
    Hallow,
    /// vixentec-site, the parlour: a full moon behind a blossoming branch.
    VixentecSite,
    /// Hedgewitch, the grounds: a briar hedge under a crescent moon, shears resting on it, one pressed blossom.
    Hedgewitch,
    /// Wyrdleaf, the library: an open book whose pages root into the ground, a Leaf thread linking two pages.
    Wyrdleaf,
    /// Quickening, the nursery: a seedling in a clay pot on a windowsill under a crescent moon, a petal on the sill.
    Quickening,
    /// Gildframe, the gallery: an ornate empty portrait frame in Bone line-work, with a
    /// petal caught on its lower edge.
    Gildframe,
    /// Muniment, the muniment room: a charter hanging from a rod on a stand, a Leaf wax seal
    /// at its foot, a petal caught on its rolled top.
    Muniment,
}

impl Motif {
    /// The motif's name, the room's repository name, as `--motif` takes it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Vixygrey => "vixygrey",
            Self::Wychhollow => "wychhollow",
            Self::Briarcrypt => "briarcrypt",
            Self::HexwardMcp => "hexward-mcp",
            Self::MaleficaMcp => "malefica-mcp",
            Self::Hallow => "hallow",
            Self::VixentecSite => "vixentec-site",
            Self::Hedgewitch => "hedgewitch",
            Self::Wyrdleaf => "wyrdleaf",
            Self::Quickening => "quickening",
            Self::Gildframe => "gildframe",
            Self::Muniment => "muniment",
        }
    }

    /// How many of the piece's petals the motif draws itself, out of the palette's count.
    pub(super) fn petals(self) -> u32 {
        match self {
            Self::Vixygrey => 0,
            Self::Wychhollow => 0,
            Self::Briarcrypt => 0,
            Self::HexwardMcp => 0,
            Self::MaleficaMcp => 1,
            Self::Hallow => 0,
            Self::VixentecSite => 0,
            Self::Hedgewitch => 0,
            Self::Wyrdleaf => 0,
            Self::Quickening => 1,
            Self::Gildframe => 1,
            Self::Muniment => 1,
        }
    }

    /// Draws the motif into `svg`, standing on the ground band in the moon's slot. A motif
    /// whose room has a moon draws it here; the placeholder's moon isn't drawn.
    pub(super) fn draw(self, svg: &mut String, layout: &Layout, colours: &Colours) {
        let slot = Slot::of(layout);
        match self {
            Self::Vixygrey => in_local_units(svg, &slot, self, |svg| front_gate(svg, colours)),
            Self::Wychhollow => in_local_units(svg, &slot, self, |svg| manor(svg, colours)),
            Self::Briarcrypt => in_local_units(svg, &slot, self, |svg| strongroom(svg, colours)),
            Self::HexwardMcp => in_local_units(svg, &slot, self, |svg| scrying_room(svg, colours)),
            Self::MaleficaMcp => in_local_units(svg, &slot, self, |svg| inquest(svg, colours)),
            Self::Hallow => in_local_units(svg, &slot, self, |svg| threshold(svg, colours)),
            Self::VixentecSite => in_local_units(svg, &slot, self, |svg| parlour(svg, colours)),
            Self::Hedgewitch => in_local_units(svg, &slot, self, |svg| grounds(svg, colours)),
            Self::Wyrdleaf => in_local_units(svg, &slot, self, |svg| library(svg, colours)),
            Self::Quickening => in_local_units(svg, &slot, self, |svg| nursery(svg, colours)),
            Self::Gildframe => portrait_frame(svg, &slot, colours, layout),
            Self::Muniment => in_local_units(svg, &slot, self, |svg| muniment_room(svg, colours)),
        }
    }
}

/// The colours a motif may draw with, each from a palette role.
pub(super) struct Colours {
    /// Bone line-work, from the `moon` role.
    pub line: Hex,
    /// Silhouettes, from the `ground` role.
    pub ink: Hex,
    /// Small glows, such as lit windows, from the `accent` role.
    pub accent: Hex,
    /// Blossoms, from the `petal` role.
    pub petal: Hex,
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

/// Draws a motif in local units: the slot is `BASE_WIDTH` units wide at every size, the
/// origin is the middle of the slot's foot on the ground band, and y grows downward, so
/// everything standing above the ground has a negative y.
fn in_local_units(svg: &mut String, slot: &Slot, motif: Motif, body: impl FnOnce(&mut String)) {
    let k = slot.width() / BASE_WIDTH;
    push_line(
        svg,
        format_args!(
            r#"<g id="motif-{}" transform="translate({} {}) scale({})">"#,
            motif.name(),
            num(f64::midpoint(slot.left, slot.right)),
            num(slot.bottom),
            scale(k)
        ),
    );
    body(svg);
    push_line(svg, format_args!("</g>"));
}

/// A group of paths sharing their paint: `attributes` go on the group, each `d` on a path.
fn paths(svg: &mut String, attributes: fmt::Arguments, ds: &[&str]) {
    push_line(svg, format_args!("<g {attributes}>"));
    for d in ds {
        push_line(svg, format_args!(r#"<path d="{d}"/>"#));
    }
    push_line(svg, format_args!("</g>"));
}

/// A scale factor to four decimal places, so a motif keeps its proportions at every size.
fn scale(k: f64) -> String {
    let text = format!("{k:.4}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// A full moon with its halo, in the placeholder's `moon` gradient, solid to 0.7 of `r`.
fn full_moon(svg: &mut String, cx: f64, cy: f64, r: f64) {
    push_line(
        svg,
        format_args!(
            r#"<circle cx="{}" cy="{}" r="{}" fill="url(#moon)"/>"#,
            num(cx),
            num(cy),
            num(r)
        ),
    );
}

/// A blossom of five round petals around a Bone heart, `s` times its usual size. It is a
/// blossom on a branch, not one of the piece's drifting petals.
fn blossom(svg: &mut String, colours: &Colours, (x, y): (f64, f64), s: f64) {
    let petal = colours.petal;
    let mut circles = String::new();
    for i in 0..5_u8 {
        let angle = (f64::from(i) * 72.0 - 90.0).to_radians();
        circles.push_str(&format!(
            r#"<circle cx="{}" cy="{}" r="{}"/>"#,
            num(x + angle.cos() * 3.4 * s),
            num(y + angle.sin() * 3.4 * s),
            num(3.0 * s)
        ));
    }
    push_line(svg, format_args!(r#"<g fill="{petal}">{circles}</g>"#));
    push_line(
        svg,
        format_args!(
            r#"<circle cx="{}" cy="{}" r="{}" fill="{}"/>"#,
            num(x),
            num(y),
            num(1.3 * s),
            colours.line
        ),
    );
}

/// A fern frond `length` long rising from `(x, y)`, curling toward `side` (-1 left, 1
/// right), tilted by `angle` degrees, with six pairs of leaflets that shorten toward its tip.
fn frond(
    svg: &mut String,
    colours: &Colours,
    (x, y): (f64, f64),
    length: f64,
    angle: f64,
    side: f64,
) {
    // The stem is a quadratic curve from the base, through a control point, to the tip.
    let (cx, cy) = (side * length * 0.15, -length * 0.55);
    let (tx, ty) = (side * length * 0.45, -length);
    let stem = format!("M0 0 Q{} {} {} {}", num(cx), num(cy), num(tx), num(ty));
    let mut leaflets = String::new();
    for i in 1..=6_u8 {
        let t = f64::from(i) / 7.0;
        let (px, py) = (
            2.0 * t * (1.0 - t) * cx + t * t * tx,
            2.0 * t * (1.0 - t) * cy + t * t * ty,
        );
        let l = 9.0 * (1.0 - t * 0.7);
        leaflets.push_str(&format!(
            "M{px} {py} l{} {} M{px} {py} l{} {}",
            num(-l * 0.8),
            num(-l * 0.5),
            num(l * 0.8),
            num(-l * 0.5),
            px = num(px),
            py = num(py)
        ));
    }
    push_line(
        svg,
        format_args!(
            r#"<g transform="translate({} {}) rotate({})" stroke="{}" fill="none" stroke-linecap="round">"#,
            num(x),
            num(y),
            num(angle),
            colours.ink
        ),
    );
    push_line(
        svg,
        format_args!(r#"<path d="{stem}" stroke-width="1.6"/>"#),
    );
    push_line(
        svg,
        format_args!(r#"<path d="{leaflets}" stroke-width="1.2"/>"#),
    );
    push_line(svg, format_args!("</g>"));
}

/// A lit window: an arch `w` wide and `h` tall, its sill at `(x, y)`, the left corner.
/// It glows: a blurred copy lies under it.
fn lit_window(svg: &mut String, colours: &Colours, (x, y): (f64, f64), w: f64, h: f64) {
    let r = w / 2.0;
    for glow in [GLOW, ""] {
        push_line(
            svg,
            format_args!(
                r#"<path d="M{} {} h{} v{} a{} {} 0 0 0 {} 0 Z" fill="{}"{glow}/>"#,
                num(x),
                num(y),
                num(w),
                num(r - h),
                num(r),
                num(r),
                num(-w),
                colours.accent
            ),
        );
    }
}

/// A soft glow in the accent colour: the masthead's `glow` filter, a Gaussian blur.
const GLOW: &str = r#" opacity=".7" filter="url(#glow)""#;

/// The front gate's manor, in Ink: the main house and its gables, the spired central tower
/// and its spire, the two side towers, and the porch.
const MANOR: [&str; 7] = [
    "M-82 0 V-58 L-66 -84 L-50 -58 V-66 H-28 L0 -108 L28 -66 H46 V-74 L60 -100 L74 -74 V0 Z",
    "M-7 -72 V-126 H13 V-72 Z",
    "M-10 -126 L3 -186 L16 -126 Z",
    "M-74 -58 V-90 L-66 -116 L-58 -90 V-58 Z",
    "M54 -80 V-104 L60 -128 L66 -104 V-80 Z",
    "M-40 0 V-14 H44 V0 Z",
    "M1 -186 a2 2 0 1 0 4 0 a2 2 0 1 0 -4 0 Z",
];

/// The iron cresting along the manor's roof ridges, in Ink.
const CRESTING: &str = "M-24 -71 V-77 M-19 -78 V-84 M-14 -85 V-91 M-9 -92 V-98 M15 -92 V-98 M20 -85 V-91 M25 -78 V-84 M30 -71 V-77 M50 -82 V-87 M54 -89 V-94 M66 -89 V-94 M70 -82 V-87";

/// The front gate's lit windows: the sill's left corner, the width and the height.
const MANOR_WINDOWS: [((f64, f64), f64, f64); 8] = [
    ((-1.0, -102.0), 8.0, 12.0),
    ((-2.0, -44.0), 10.0, 19.0),
    ((-42.0, -30.0), 7.0, 14.5),
    ((38.0, -30.0), 7.0, 14.5),
    ((-69.0, -44.0), 6.0, 12.0),
    ((57.0, -50.0), 6.0, 12.0),
    ((-30.0, -56.0), 6.0, 12.0),
    ((30.0, -56.0), 6.0, 12.0),
];

/// The blossoming branch reaching in from the top right across the moon, and two twigs, in
/// Ink: each path and its width.
const BRANCH: [(&str, f64); 3] = [
    (
        "M101 -210 C80 -196 60 -200 36 -186 C20 -177 6 -176 -14 -186",
        5.0,
    ),
    ("M62 -197 C56 -212 46 -218 36 -220", 2.5),
    ("M28 -182 C24 -168 16 -160 6 -158", 2.5),
];

/// The blossoms on the branch: where each sits, and its size.
const BRANCH_BLOSSOMS: [((f64, f64), f64); 5] = [
    ((36.0, -220.0), 1.0),
    ((-14.0, -186.0), 1.0),
    ((6.0, -158.0), 1.0),
    ((76.0, -200.0), 0.9),
    ((50.0, -192.0), 0.8),
];

/// vixygrey's motif, the front gate: a gothic manor in Ink against a full moon, with a
/// spired tower, iron cresting, lit windows and ferns at its foot, and a blossoming branch
/// reaching across the moon from the top right.
fn front_gate(svg: &mut String, colours: &Colours) {
    let ink = colours.ink;
    full_moon(svg, 18.0, -144.0, 80.0);
    push_line(svg, format_args!(r#"<g fill="{ink}">"#));
    for d in MANOR {
        push_line(svg, format_args!(r#"<path d="{d}"/>"#));
    }
    push_line(svg, format_args!("</g>"));
    push_line(
        svg,
        format_args!(
            r#"<path d="{CRESTING}" stroke="{ink}" stroke-width="1.3" stroke-linecap="round"/>"#
        ),
    );
    for (sill, w, h) in MANOR_WINDOWS {
        lit_window(svg, colours, sill, w, h);
    }
    for (base, length, angle, side) in [
        ((-86.0, 0.0), 24.0, -6.0, -1.0),
        ((-80.0, 0.0), 22.0, 4.0, 1.0),
        ((78.0, 0.0), 28.0, 14.0, 1.0),
        ((84.0, 0.0), 20.0, -6.0, -1.0),
    ] {
        frond(svg, colours, base, length, angle, side);
    }
    for (d, width) in BRANCH {
        push_line(
            svg,
            format_args!(
                r#"<path d="{d}" stroke="{ink}" stroke-width="{}" fill="none" stroke-linecap="round"/>"#,
                num(width)
            ),
        );
    }
    for (at, s) in BRANCH_BLOSSOMS {
        blossom(svg, colours, at, s);
    }
}

/// Wychhollow's manor, in Ink: the house with its central gable, the two spired towers, and
/// the chimneys.
const WYCHHOLLOW: [&str; 4] = [
    "M-62 0 V-78 H-30 L0 -122 L30 -78 H62 V0 Z",
    "M-80 0 V-112 L-67 -152 L-54 -112 V0 Z",
    "M54 0 V-112 L67 -152 L80 -112 V0 Z",
    "M-46 -78 V-92 H-38 V-78 Z M38 -78 V-96 H46 V-78 Z",
];

/// Wychhollow's lit arched windows: the sill's left corner, the width and the height.
const WYCHHOLLOW_WINDOWS: [((f64, f64), f64, f64); 5] = [
    ((-32.0, -40.0), 8.0, 16.0),
    ((-4.0, -40.0), 8.0, 16.0),
    ((24.0, -40.0), 8.0, 16.0),
    ((-70.0, -80.0), 6.0, 13.0),
    ((64.0, -80.0), 6.0, 13.0),
];

/// Wychhollow's motif, the manor: a gabled manor in Ink with two spired towers under a full
/// moon, a round lit window in its gable and lit arched windows below.
fn manor(svg: &mut String, colours: &Colours) {
    full_moon(svg, 0.0, -150.0, 76.0);
    paths(svg, format_args!(r#"fill="{}""#, colours.ink), &WYCHHOLLOW);
    for glow in [GLOW, ""] {
        push_line(
            svg,
            format_args!(
                r#"<circle cx="0" cy="-96" r="5" fill="{}"{glow}/>"#,
                colours.accent
            ),
        );
    }
    for (sill, w, h) in WYCHHOLLOW_WINDOWS {
        lit_window(svg, colours, sill, w, h);
    }
}

/// The strongroom's door: its stone arch and its iron leaf, in Ink edged with Bone.
const DOOR: [(&str, f64); 2] = [
    ("M-62 0 V-112 A62 62 0 0 1 62 -112 V0", 2.5),
    ("M-48 0 V-110 A48 48 0 0 1 48 -110 V0 Z", 2.0),
];

/// The briars climbing each side of the door and over its arch.
const BRIARS: &str = "M-74 0 C-58 -20 -76 -40 -60 -62 C-46 -82 -74 -100 -60 -126 C-50 -146 -36 -162 -12 -172 C8 -180 22 -170 30 -164 M74 0 C60 -24 78 -46 62 -70 C50 -88 72 -108 60 -132 C56 -142 50 -150 44 -156";

/// Thorns on the briars: where each sits, and the way it points, in degrees.
const THORNS: [(f64, f64, f64); 10] = [
    (-66.0, -18.0, -120.0),
    (-64.0, -50.0, 60.0),
    (-66.0, -92.0, -110.0),
    (-56.0, -138.0, 50.0),
    (-30.0, -166.0, -30.0),
    (4.0, -176.0, 10.0),
    (66.0, -30.0, 110.0),
    (66.0, -80.0, -60.0),
    (64.0, -118.0, 120.0),
    (52.0, -146.0, 70.0),
];

/// Leaves on the briars: where each sits, and the way it points, in degrees.
const BRIAR_LEAVES: [(f64, f64, f64); 5] = [
    (-62.0, -64.0, -160.0),
    (-50.0, -150.0, -60.0),
    (20.0, -170.0, 20.0),
    (62.0, -96.0, -20.0),
    (68.0, -48.0, 10.0),
];

/// Briarcrypt's motif, the strongroom: an arched iron door with planks, riveted straps and
/// a keyhole glowing in the accent colour, wrapped in thorned briars.
fn strongroom(svg: &mut String, colours: &Colours) {
    let (line, ink, accent) = (colours.line, colours.ink, colours.accent);
    for (d, width) in DOOR {
        push_line(
            svg,
            format_args!(
                r#"<path d="{d}" fill="{ink}" stroke="{line}" stroke-width="{}" stroke-linejoin="round"/>"#,
                num(width)
            ),
        );
    }
    push_line(
        svg,
        format_args!(
            r#"<path d="M-24 -2 V-150 M0 -2 V-158 M24 -2 V-150" stroke="{line}" stroke-width=".8" opacity=".5"/>"#
        ),
    );
    push_line(
        svg,
        format_args!(r#"<path d="M-48 -126 H48 M-48 -28 H48" stroke="{line}" stroke-width="3"/>"#),
    );
    let mut rivets = String::new();
    for x in [-40, -16, 16, 40] {
        for y in [-126, -28] {
            rivets.push_str(&format!(r#"<circle cx="{x}" cy="{y}" r="1.8"/>"#));
        }
    }
    push_line(svg, format_args!(r#"<g fill="{line}">{rivets}</g>"#));
    push_line(
        svg,
        format_args!(r#"<circle cx="0" cy="-72" r="10" fill="{accent}"{GLOW}/>"#),
    );
    push_line(
        svg,
        format_args!(
            r#"<path d="M0 -80 a6 6 0 0 1 3.5 10.9 L6 -58 H-6 L-3.5 -69.1 A6 6 0 0 1 0 -80 Z" fill="{accent}"/>"#
        ),
    );
    push_line(
        svg,
        format_args!(
            r#"<path d="{BRIARS}" fill="none" stroke="{line}" stroke-width="2.2" stroke-linecap="round"/>"#
        ),
    );
    for (x, y, angle) in THORNS {
        push_line(
            svg,
            format_args!(
                r#"<path d="M-2.4 0 L0 -7 L2.4 0 Z" transform="translate({} {}) rotate({})" fill="{line}"/>"#,
                num(x),
                num(y),
                num(angle)
            ),
        );
    }
    for (x, y, angle) in BRIAR_LEAVES {
        push_line(
            svg,
            format_args!(
                r#"<path d="M0 0 C3 -5 9 -6 13 -3 C9 0 3 1 0 0 Z" transform="translate({} {}) rotate({})" fill="{ink}" stroke="{line}"/>"#,
                num(x),
                num(y),
                num(angle)
            ),
        );
    }
}
/// A crescent moon in Bone, lit on its right, `r` in radius.
fn crescent(svg: &mut String, colours: &Colours, (cx, cy): (f64, f64), r: f64) {
    let inner = r * 1.25;
    push_line(
        svg,
        format_args!(
            r#"<path d="M{x} {top} A{r} {r} 0 1 1 {x} {bottom} A{inner} {inner} 0 0 0 {x} {top} Z" fill="{}"/>"#,
            colours.line,
            x = num(cx),
            top = num(cy - r),
            bottom = num(cy + r),
            r = num(r),
            inner = num(inner)
        ),
    );
}

/// The scrying room's sigil: the hexagon's centre, its radius, and the hexagram's.
const SIGIL_CENTRE: f64 = -89.0;
const HEXAGON_RADIUS: f64 = 88.0;
const HEXAGRAM_RADIUS: f64 = 70.0;

/// A point `r` from the sigil's centre, `degrees` clockwise from straight up.
fn sigil_point(r: f64, degrees: f64) -> String {
    let angle = (degrees - 90.0).to_radians();
    format!(
        "{} {}",
        num(angle.cos() * r),
        num(SIGIL_CENTRE + angle.sin() * r)
    )
}

/// Hexward's motif, the scrying room: a unicursal hexagram glowing in the accent colour
/// inside a hexagon, standing on its lower point, with a Bone crescent at its heart.
fn scrying_room(svg: &mut String, colours: &Colours) {
    let (line, ink, accent) = (colours.line, colours.ink, colours.accent);
    let hexagon: Vec<String> = (0..6_u8)
        .map(|i| sigil_point(HEXAGON_RADIUS, f64::from(i) * 60.0))
        .collect();
    push_line(
        svg,
        format_args!(
            r#"<path d="M{} Z" fill="{ink}" stroke="{line}" stroke-width="2.5" stroke-linejoin="round"/>"#,
            hexagon.join(" L")
        ),
    );
    // One line through the six points: top, lower right, upper left, bottom, upper right,
    // lower left, and back to the top.
    let hexagram: Vec<String> = [0.0, 120.0, 300.0, 180.0, 60.0, 240.0]
        .into_iter()
        .map(|degrees| sigil_point(HEXAGRAM_RADIUS, degrees))
        .collect();
    let hexagram = hexagram.join(" L");
    for (width, opacity) in [("4", GLOW), ("2.2", "")] {
        push_line(
            svg,
            format_args!(
                r#"<path d="M{hexagram} Z" fill="none" stroke="{accent}" stroke-width="{width}" stroke-linejoin="round"{opacity}/>"#
            ),
        );
    }
    crescent(svg, colours, (-3.0, SIGIL_CENTRE), 11.0);
}

/// The inquest's scales, in Ink: the foot, the post, the beam, and the two pans.
const SCALES: [&str; 5] = [
    "M-26 0 L-18 -10 H18 L26 0 Z",
    "M-3.5 -170 H3.5 V-8 H-3.5 Z M-7 -172 a7 7 0 1 0 14 0 a7 7 0 1 0 -14 0 Z",
    "M-84 -144 L84 -156 L84 -151 L-84 -139 Z",
    "M-104 -84 H-56 A24 12 0 0 1 -104 -84 Z",
    "M56 -96 H104 A24 12 0 0 1 56 -96 Z",
];

/// The chains from the beam's ends to the pans.
const CHAINS: &str = "M-80 -141 L-100 -84 M-80 -141 L-60 -84 M80 -153 L60 -96 M80 -153 L100 -96";

/// Malefica's motif, the inquest: scales in Ink before a full moon, weighing a petal, low
/// in the left pan, against a gem in the accent colour, high in the right.
fn inquest(svg: &mut String, colours: &Colours) {
    let ink = colours.ink;
    full_moon(svg, 0.0, -158.0, 64.0);
    paths(svg, format_args!(r#"fill="{ink}""#), &SCALES);
    push_line(
        svg,
        format_args!(r#"<path d="{CHAINS}" stroke="{ink}" stroke-width="1.4" fill="none"/>"#),
    );
    push_line(
        svg,
        format_args!(
            r#"<path d="M80 -112 L86 -104 L80 -96 L74 -104 Z" fill="{}"/>"#,
            colours.accent
        ),
    );
    // The petal in the low pan, one of the piece's petals.
    push_line(
        svg,
        format_args!(
            r##"<use href="#petal" transform="translate(-80 -92) rotate(80) scale(.75)"/>"##
        ),
    );
}

/// The threshold's candles: the foot's left corner, the width, and the height.
const CANDLES: [((f64, f64), f64, f64); 7] = [
    ((-86.0, -14.0), 10.0, 32.0),
    ((-66.0, -14.0), 9.0, 20.0),
    ((-26.0, -28.0), 12.0, 46.0),
    ((-6.0, -28.0), 14.0, 64.0),
    ((18.0, -28.0), 11.0, 34.0),
    ((60.0, -14.0), 10.0, 26.0),
    ((78.0, -14.0), 9.0, 16.0),
];

/// Hallow's motif, the threshold: an arched doorway on two stone steps under a crescent
/// moon, with Bone candles on the steps, each lit with a flame and a glow in the accent
/// colour.
fn threshold(svg: &mut String, colours: &Colours) {
    let (line, ink, accent) = (colours.line, colours.ink, colours.accent);
    crescent(svg, colours, (52.0, -176.0), 24.0);
    push_line(
        svg,
        format_args!(
            r#"<path d="M-44 -26 V-128 A44 44 0 0 1 44 -128 V-26" fill="{ink}" stroke="{line}" stroke-width="2" stroke-linejoin="round"/>"#
        ),
    );
    push_line(
        svg,
        format_args!(
            r#"<path d="M-96 0 V-14 H96 V0 Z M-74 -14 V-28 H74 V-14 Z" fill="{ink}" stroke="{line}" stroke-width="1.5" stroke-linejoin="round"/>"#
        ),
    );
    for ((x, y), w, h) in CANDLES {
        push_line(
            svg,
            format_args!(
                r#"<path d="M{} {} h{} v{} h{} Z" fill="{line}"/>"#,
                num(x),
                num(y),
                num(w),
                num(-h),
                num(-w)
            ),
        );
        // The flame stands above the wick, with a soft glow around it.
        let (cx, top) = (x + w / 2.0, y - h);
        push_line(
            svg,
            format_args!(
                r#"<circle cx="{}" cy="{}" r="5" fill="{accent}"{GLOW}/>"#,
                num(cx),
                num(top - 7.0)
            ),
        );
        push_line(
            svg,
            format_args!(
                r#"<path d="M{x} {tip} C{right} {mid} {right2} {base} {x} {base} C{left2} {base} {left} {mid} {x} {tip} Z" fill="{accent}"/>"#,
                x = num(cx),
                tip = num(top - 13.0),
                mid = num(top - 7.0),
                base = num(top - 2.0),
                right = num(cx + 3.5),
                right2 = num(cx + 3.0),
                left = num(cx - 3.5),
                left2 = num(cx - 3.0)
            ),
        );
    }
}

/// The parlour's branch and its twigs, in Ink: each path and its width.
const PARLOUR_BRANCH: [(&str, f64); 4] = [
    (
        "M100 -206 C80 -190 56 -196 26 -170 C6 -152 -8 -128 -24 -96 C-34 -78 -48 -66 -70 -58",
        7.0,
    ),
    ("M58 -192 C52 -210 40 -216 26 -216", 3.5),
    ("M14 -158 C0 -170 -16 -174 -32 -170", 3.0),
    ("M-20 -104 C-6 -96 2 -82 2 -68", 3.0),
];

/// The parlour's trunk, in Ink: it rises from the ground band at the slot's left, flaring at
/// its foot, and the branch grows from its top, so the motif stands on the ground.
const PARLOUR_TRUNK: [(&str, f64); 1] = [("M-80 0 C-80 -24 -70 -46 -46 -67", 9.0)];

/// The flare of the parlour's trunk where it meets the ground.
const PARLOUR_ROOTS: &str = "M-94 0 C-87 -3 -85 -9 -85 -16 H-75 C-75 -9 -73 -3 -66 0 Z";

/// The blossoms on the parlour's branch: where each sits, and its size.
const PARLOUR_BLOSSOMS: [((f64, f64), f64); 7] = [
    ((26.0, -216.0), 1.2),
    ((-32.0, -170.0), 1.1),
    ((2.0, -68.0), 1.1),
    ((-70.0, -58.0), 1.2),
    ((84.0, -198.0), 1.0),
    ((40.0, -180.0), 0.9),
    ((-24.0, -96.0), 1.0),
];

/// vixentec-site's motif, the parlour: a full moon behind a blossoming branch in Ink, which
/// grows from a trunk standing on the ground.
fn parlour(svg: &mut String, colours: &Colours) {
    full_moon(svg, 20.0, -126.0, 85.0);
    push_line(
        svg,
        format_args!(r#"<path d="{PARLOUR_ROOTS}" fill="{}"/>"#, colours.ink),
    );
    for (d, width) in PARLOUR_TRUNK.into_iter().chain(PARLOUR_BRANCH) {
        push_line(
            svg,
            format_args!(
                r#"<path d="{d}" stroke="{}" stroke-width="{}" fill="none" stroke-linecap="round"/>"#,
                colours.ink,
                num(width)
            ),
        );
    }
    for (at, s) in PARLOUR_BLOSSOMS {
        blossom(svg, colours, at, s);
    }
}

/// The grounds' hedge, in Ink: a row of rounded crowns along the ground.
const HEDGE: &str = "M-102 0 V-40 C-100 -58 -86 -64 -72 -60 C-66 -78 -46 -82 -34 -70 C-24 -88 0 -90 12 -74 C24 -86 46 -84 52 -68 C66 -76 86 -70 90 -56 C100 -54 104 -46 102 -38 V0 Z";

/// Thorns along the hedge's crown: where each sits, and the way it leans, in degrees.
const HEDGE_THORNS: [(f64, f64, f64); 7] = [
    (-90.0, -50.0, -30.0),
    (-60.0, -70.0, 10.0),
    (-30.0, -78.0, -20.0),
    (0.0, -84.0, 0.0),
    (30.0, -80.0, 15.0),
    (60.0, -70.0, 30.0),
    (88.0, -60.0, 40.0),
];

/// Hedgewitch's motif, the grounds: a briar hedge under a crescent moon, with shears resting
/// open on its crown and one pressed blossom on its face.
fn grounds(svg: &mut String, colours: &Colours) {
    let (line, ink) = (colours.line, colours.ink);
    crescent(svg, colours, (-48.0, -172.0), 24.0);
    push_line(
        svg,
        format_args!(r#"<path d="{HEDGE}" fill="{ink}" stroke="{line}" stroke-opacity=".5"/>"#),
    );
    for (x, y, angle) in HEDGE_THORNS {
        push_line(
            svg,
            format_args!(
                r#"<path d="M-2 0 L0 -6 L2 0 Z" transform="translate({} {}) rotate({})" fill="{line}" opacity=".8"/>"#,
                num(x),
                num(y),
                num(angle)
            ),
        );
    }
    // The shears, open, resting across the crown: two blades from the pivot, the pivot, and
    // the two looped handles.
    push_line(
        svg,
        format_args!(
            r#"<g transform="translate(10 -96) rotate(-14)" fill="none" stroke="{line}" stroke-width="2" stroke-linecap="round">"#
        ),
    );
    push_line(
        svg,
        format_args!(r#"<path d="M0 0 L-58 -6 L-62 -2 Z M0 0 L-58 8 L-62 4 Z" fill="{line}"/>"#),
    );
    push_line(svg, format_args!(r#"<circle r="2.2" fill="{line}"/>"#));
    push_line(
        svg,
        format_args!(
            r#"<ellipse cx="22" cy="-8" rx="13" ry="8"/><ellipse cx="22" cy="10" rx="13" ry="8"/>"#
        ),
    );
    push_line(svg, format_args!(r#"<path d="M0 0 L10 -5 M0 0 L10 6"/>"#));
    push_line(svg, format_args!("</g>"));
    blossom(svg, colours, (40.0, -40.0), 1.6);
}

/// The library's roots, from the book's lower edge down into the ground band.
const ROOTS: [&str; 9] = [
    "M0 -40 C-4 -26 4 -16 -2 0 C-6 10 -2 18 -8 26",
    "M-2 0 C-12 6 -20 6 -28 14",
    "M-44 -44 C-40 -30 -52 -20 -50 -8 C-48 2 -58 10 -66 20",
    "M-50 -8 C-60 -10 -68 -6 -74 0",
    "M-84 -38 C-90 -26 -86 -14 -96 -4 C-100 2 -104 8 -104 16",
    "M44 -42 C38 -30 50 -18 46 -6 C42 4 52 12 60 22",
    "M46 -6 C56 -8 64 -4 70 4",
    "M84 -36 C92 -24 86 -10 96 0 C100 6 98 14 102 20",
    "M20 -42 C22 -28 14 -20 16 -8",
];

/// The library's open book: its left and right pages, meeting at the spine.
const PAGES: [&str; 2] = [
    "M0 -40 C-30 -52 -66 -50 -96 -36 V-128 C-66 -142 -30 -142 0 -128 Z",
    "M0 -40 C30 -52 66 -50 96 -36 V-128 C66 -142 30 -142 0 -128 Z",
];

/// Wyrdleaf's motif, the library: an open book whose pages root into the ground, with a
/// thread in the accent colour linking two pages.
fn library(svg: &mut String, colours: &Colours) {
    let (line, ink, accent) = (colours.line, colours.ink, colours.accent);
    paths(
        svg,
        format_args!(r#"fill="none" stroke="{line}" stroke-width="1.8" stroke-linecap="round""#),
        &ROOTS,
    );
    paths(
        svg,
        format_args!(r#"fill="{ink}" stroke="{line}" stroke-width="2" stroke-linejoin="round""#),
        &PAGES,
    );
    // Six faint lines of text on each page.
    let mut lines = String::new();
    for i in 0..6_u8 {
        let y = f64::from(i) * 12.0;
        lines.push_str(&format!(
            "M-84 {} C-62 {} -32 {} -12 {} M12 {} C32 {} 62 {} 84 {} ",
            num(y - 114.0),
            num(y - 124.0),
            num(y - 124.0),
            num(y - 116.0),
            num(y - 116.0),
            num(y - 124.0),
            num(y - 124.0),
            num(y - 114.0)
        ));
    }
    push_line(
        svg,
        format_args!(
            r#"<path d="{}" fill="none" stroke="{line}" stroke-width=".9" opacity=".55"/>"#,
            lines.trim_end()
        ),
    );
    push_line(
        svg,
        format_args!(
            r#"<path d="M-46 -94 C-30 -150 30 -156 50 -82" fill="none" stroke="{accent}" stroke-width="1.8" stroke-linecap="round"/>"#
        ),
    );
    push_line(
        svg,
        format_args!(
            r#"<g fill="{accent}"><circle cx="-46" cy="-94" r="2.6"/><circle cx="50" cy="-82" r="2.6"/></g>"#
        ),
    );
}

/// Quickening's motif, the nursery: an arched window with a crescent moon in one pane, a
/// seedling in a clay pot on the sill, and one petal resting beside it.
fn nursery(svg: &mut String, colours: &Colours) {
    let (line, ink, accent) = (colours.line, colours.ink, colours.accent);
    push_line(
        svg,
        format_args!(
            r#"<path d="M-76 -14 V-160 A76 56 0 0 1 76 -160 V-14" fill="none" stroke="{line}" stroke-width="2.2" stroke-linejoin="round"/>"#
        ),
    );
    push_line(
        svg,
        format_args!(
            r#"<path d="M0 -14 V-216 M-76 -110 H76" stroke="{line}" stroke-width="1.6"/>"#
        ),
    );
    crescent(svg, colours, (40.0, -168.0), 16.0);
    // The sill, the pot and its rim, in Ink edged with Bone.
    push_line(
        svg,
        format_args!(
            r#"<path d="M-96 0 V-14 H96 V0 Z" fill="{ink}" stroke="{line}" stroke-width="1.5"/>"#
        ),
    );
    push_line(
        svg,
        format_args!(
            r#"<path d="M-20 -48 H20 L14 -14 H-14 Z" fill="{ink}" stroke="{line}" stroke-width="1.6" stroke-linejoin="round"/>"#
        ),
    );
    push_line(
        svg,
        format_args!(
            r#"<rect x="-23" y="-54" width="46" height="7" rx="1.5" fill="{ink}" stroke="{line}" stroke-width="1.6"/>"#
        ),
    );
    // The seedling: its stem, and two leaves in the accent colour.
    push_line(
        svg,
        format_args!(
            r#"<path d="M0 -54 C-2 -68 2 -78 0 -92" fill="none" stroke="{line}" stroke-width="2" stroke-linecap="round"/>"#
        ),
    );
    push_line(
        svg,
        format_args!(
            r#"<path d="M0 -84 C-6 -96 -22 -98 -26 -92 C-20 -84 -8 -82 0 -84 Z M0 -90 C6 -102 22 -104 26 -98 C20 -90 8 -88 0 -90 Z" fill="{accent}"/>"#
        ),
    );
    // The petal on the sill, one of the piece's petals.
    push_line(
        svg,
        format_args!(
            r##"<use href="#petal" transform="translate(52 -18) rotate(78) scale(.75)"/>"##
        ),
    );
}

/// The muniment room's stand, in Bone: two slender posts on splayed feet, and the rod across
/// their tops that the charter hangs from.
const STAND: &str = "M-74 0 V-196 M74 0 V-196 M-86 0 L-74 -10 L-62 0 M62 0 L74 -10 L86 0";

/// The charter, in Ink: its sheet hanging from the roll, the lower edge waving.
const CHARTER: &str = "M-48 -190 H48 V-66 C36 -58 20 -62 4 -66 C-14 -70 -32 -66 -48 -58 Z";

/// Muniment's motif, the muniment room: a charter in Ink edged with Bone, ruled with faint
/// lines, hanging partly unrolled from a Bone rod on a slender stand. A wax seal in the accent
/// colour hangs from its foot on a ribbon, and one petal is caught on its rolled top.
fn muniment_room(svg: &mut String, colours: &Colours) {
    let (line, ink, accent, petal) = (colours.line, colours.ink, colours.accent, colours.petal);
    push_line(
        svg,
        format_args!(
            r#"<path d="{STAND}" fill="none" stroke="{line}" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/>"#
        ),
    );
    push_line(
        svg,
        format_args!(
            r#"<path d="M-84 -196 H84" stroke="{line}" stroke-width="3" stroke-linecap="round"/>"#
        ),
    );
    push_line(
        svg,
        format_args!(
            r#"<g fill="{line}"><circle cx="-87" cy="-196" r="3.6"/><circle cx="87" cy="-196" r="3.6"/></g>"#
        ),
    );
    push_line(
        svg,
        format_args!(
            r#"<path d="{CHARTER}" fill="{ink}" stroke="{line}" stroke-width="2" stroke-linejoin="round"/>"#
        ),
    );
    // The roll over the rod, with the curl of each end.
    push_line(
        svg,
        format_args!(
            r#"<rect x="-56" y="-204" width="112" height="15" rx="7.5" fill="{ink}" stroke="{line}" stroke-width="1.8"/>"#
        ),
    );
    push_line(
        svg,
        format_args!(
            r#"<g fill="none" stroke="{line}" stroke-width="1.2"><circle cx="-48.5" cy="-196.5" r="3.5"/><circle cx="48.5" cy="-196.5" r="3.5"/></g>"#
        ),
    );
    // Nine faint ruled lines, the last one short.
    let mut rules = String::new();
    for i in 0..9_u8 {
        let y = -176.0 + f64::from(i) * 11.0;
        let end = if i == 8 { 6.0 } else { 36.0 };
        rules.push_str(&format!("M-36 {} H{} ", num(y), num(end)));
    }
    push_line(
        svg,
        format_args!(
            r#"<path d="{}" fill="none" stroke="{line}" stroke-width=".9" opacity=".55"/>"#,
            rules.trim_end()
        ),
    );
    // The ribbon from the charter's foot to the seal, and its two tails below it.
    push_line(
        svg,
        format_args!(
            r#"<path d="M-3 -66 C-8 -54 -10 -46 -7 -36 M3 -66 C8 -54 10 -46 7 -36 M-5 -19 L-12 -4 M5 -19 L12 -4" fill="none" stroke="{petal}" stroke-width="2.4" stroke-linecap="round"/>"#
        ),
    );
    // The wax seal, glowing, and the ring pressed into it.
    for glow in [GLOW, ""] {
        push_line(
            svg,
            format_args!(r#"<circle cx="0" cy="-27" r="11" fill="{accent}"{glow}/>"#),
        );
    }
    push_line(
        svg,
        format_args!(
            r#"<circle cx="0" cy="-27" r="6.5" fill="none" stroke="{ink}" stroke-width="1.2" opacity=".5"/>"#
        ),
    );
    // The petal caught on the roll, one of the piece's petals.
    push_line(
        svg,
        format_args!(
            r##"<use href="#petal" transform="translate(36 -206) rotate(-24) scale(.75)"/>"##
        ),
    );
}
