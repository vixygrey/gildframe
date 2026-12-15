use resvg::tiny_skia::{Color, Paint, Pixmap, Rect, Transform};

use super::*;

const NIGHTSHADE: [u8; 3] = [0x14, 0x06, 0x0B];
const WINE: [u8; 3] = [0x3D, 0x07, 0x16];
const BONE: [u8; 3] = [0xF6, 0xEC, 0xE4];
const OFF: [u8; 3] = [0x00, 0xC0, 0xFF];

/// A rectangle painted over a test image: x, y, width, height, colour and alpha.
type Patch = (f32, f32, f32, f32, [u8; 3], u8);

/// A 100 by 100 PNG, Nightshade, with patches painted over it.
fn png(rects: &[Patch]) -> Vec<u8> {
    let mut pixmap = Pixmap::new(100, 100).expect("a pixmap");
    pixmap.fill(Color::from_rgba8(
        NIGHTSHADE[0],
        NIGHTSHADE[1],
        NIGHTSHADE[2],
        255,
    ));
    for &(x, y, w, h, [r, g, b], a) in rects {
        let mut paint = Paint::default();
        paint.set_color_rgba8(r, g, b, a);
        paint.anti_alias = false;
        let rect = Rect::from_xywh(x, y, w, h).expect("a rectangle");
        pixmap.fill_rect(rect, &paint, Transform::identity(), None);
    }
    pixmap.encode_png().expect("a PNG")
}

fn judge(bytes: &[u8], format: Format) -> (Vec<Finding>, Vec<String>) {
    check(&Palette::estate(), bytes, format).unwrap_or_else(|(m, f)| panic!("{m}\n{f}"))
}

#[test]
fn art_in_palette_colours_and_their_blends_passes() {
    // Wine sky, a Bone moon, and a half-and-half Nightshade-Bone glow between.
    let glow = [0, 1, 2].map(|c| ((u16::from(NIGHTSHADE[c]) + u16::from(BONE[c])) / 2) as u8);
    let (findings, notes) = judge(
        &png(&[
            (0.0, 50.0, 100.0, 50.0, WINE, 255),
            (60.0, 10.0, 30.0, 30.0, BONE, 255),
            (50.0, 10.0, 10.0, 30.0, glow, 255),
        ]),
        Format::Png,
    );
    assert_eq!(findings, []);
    assert_eq!(notes, [NOTE]);
}

#[test]
fn grain_within_the_tolerance_passes() {
    let mut rects = Vec::new();
    for i in 0..100u8 {
        let jitter = (i % 7) as i16 - 3;
        let grain = NIGHTSHADE.map(|c| (i16::from(c) + jitter).clamp(0, 255) as u8);
        rects.push((f32::from(i), 0.0, 1.0, 100.0, grain, 255));
    }
    assert_eq!(judge(&png(&rects), Format::Png).0, []);
}

#[test]
fn a_new_hue_covering_more_than_1_percent_is_a_finding() {
    // 10 by 50 of an off-palette cyan: 5% of the image, starting at (20, 30).
    let (findings, _) = judge(&png(&[(20.0, 30.0, 10.0, 50.0, OFF, 255)]), Format::Png);
    assert_eq!(findings.len(), 1, "{findings:#?}");
    let finding = &findings[0];
    assert_eq!(finding.at, Position::Pixel { x: 20, y: 30 });
    let FindingKind::OffPaletteArea {
        percent_of_image,
        delta_e,
        ..
    } = &finding.kind
    else {
        panic!("expected an off-palette area, got {finding:?}");
    };
    assert!((percent_of_image - 5.0).abs() < 1e-9, "{percent_of_image}");
    assert!(*delta_e > TOLERANCE);
    assert!(
        finding.message.contains("cover 5% of the art"),
        "{}",
        finding.message
    );
}

#[test]
fn a_new_hue_under_1_percent_isnt_a_finding() {
    // 5 by 1 pixels: 0.05% of the image.
    assert_eq!(
        judge(&png(&[(0.0, 0.0, 5.0, 1.0, OFF, 255)]), Format::Png).0,
        []
    );
}

#[test]
fn mostly_transparent_pixels_arent_judged() {
    let mut pixmap = Pixmap::new(10, 10).expect("a pixmap");
    pixmap.fill(Color::from_rgba8(OFF[0], OFF[1], OFF[2], 100));
    let (findings, notes) = judge(&pixmap.encode_png().expect("a PNG"), Format::Png);
    assert_eq!(findings, []);
    assert!(
        notes.iter().any(|n| n.contains("mostly transparent")),
        "{notes:?}"
    );
}

#[test]
fn jpeg_is_read_too() {
    // tests/fixtures/raster-off-hue.jpg: 200 by 100, Nightshade with a 20 px band of
    // #00C0FF (10%), made with Pillow 11.3.0 at quality 95, no chroma subsampling.
    let (findings, _) = judge(
        include_bytes!("../../../tests/fixtures/raster-off-hue.jpg"),
        Format::Jpeg,
    );
    assert_eq!(findings.len(), 1, "{findings:#?}");
    let FindingKind::OffPaletteArea {
        percent_of_image, ..
    } = &findings[0].kind
    else {
        panic!("expected an off-palette area");
    };
    assert!((percent_of_image - 10.0).abs() <= 0.5, "{percent_of_image}");
}

#[test]
fn an_image_over_the_pixel_limit_is_refused_before_decoding() {
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut bytes, 8000, 8000);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        // Only the header is written: the refusal must come before any pixel is read.
        encoder.write_header().expect("a PNG header");
    }
    let error = check(&Palette::estate(), &bytes, Format::Png).expect_err("too large");
    assert!(error.0.contains("8000 x 8000"), "{}", error.0);
}

#[test]
fn a_damaged_file_is_refused() {
    let error = check(&Palette::estate(), b"\x89PNG not really", Format::Png).expect_err("damaged");
    assert!(
        error.0.starts_with("it isn't a PNG check can read"),
        "{}",
        error.0
    );
    let error = check(&Palette::estate(), b"not a jpeg", Format::Jpeg).expect_err("damaged");
    assert!(
        error.0.starts_with("it isn't a JPEG check can read"),
        "{}",
        error.0
    );
}

#[test]
fn a_palette_without_art_roles_is_refused() {
    let palette = Palette::parse(
        "palette \"ui\" {\n    colour \"cyan\" \"#7FC4C0\" role=\"hue\"\n}\n",
        "ui.kdl",
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let error = check(&palette, &png(&[]), Format::Png).expect_err("no art roles");
    assert!(error.0.contains("none of the art roles"), "{}", error.0);
}

#[test]
fn gildframes_own_rendered_art_passes() {
    let (findings, _) = judge(
        include_bytes!("../../../.assets/gildframe-masthead.png"),
        Format::Png,
    );
    assert_eq!(findings, [], "the placeholder masthead is on-palette");
}
