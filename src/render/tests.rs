use super::*;

/// Width and height from a PNG's IHDR chunk.
fn dimensions(png: &[u8]) -> (u32, u32) {
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n", "a PNG signature");
    let read = |at: usize| u32::from_be_bytes([png[at], png[at + 1], png[at + 2], png[at + 3]]);
    (read(16), read(20))
}

fn svg(body: &str) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 50" width="100" height="50">{body}</svg>"#
    )
}

#[test]
fn renders_at_the_svgs_size_times_the_scale() {
    let png = png(
        &svg(r##"<rect width="100" height="50" fill="#14060B"/>"##),
        1.0,
    )
    .expect("renders");
    assert_eq!(dimensions(&png), (100, 50));
    let png = png_at(2.0);
    assert_eq!(dimensions(&png), (200, 100));
}

fn png_at(scale: f32) -> Vec<u8> {
    png(
        &svg(r##"<rect width="100" height="50" fill="#14060B"/>"##),
        scale,
    )
    .expect("renders")
}

#[test]
fn colours_come_out_as_drawn() {
    let png = png(
        &svg(r##"<rect width="100" height="50" fill="#3D0716"/>"##),
        1.0,
    )
    .expect("renders");
    let pixmap = Pixmap::decode_png(&png).expect("a PNG tiny-skia reads");
    let pixel = pixmap.pixel(50, 25).expect("a pixel").demultiply();
    assert_eq!(
        (pixel.red(), pixel.green(), pixel.blue(), pixel.alpha()),
        (0x3D, 0x07, 0x16, 255)
    );
}

#[test]
fn text_in_the_bundled_faces_renders() {
    for family in [
        "Liberation Serif",
        "Liberation Sans",
        "serif",
        "sans-serif",
        "Missing, serif",
    ] {
        let text = format!(r#"<text y="30" font-family="{family}" font-size="20">Gild</text>"#);
        png(&svg(&text), 1.0).unwrap_or_else(|e| panic!("{family}: {e}"));
    }
    png(
        &svg(r#"<text y="30" font-style="italic" font-family="Liberation Serif">Gild</text>"#),
        1.0,
    )
    .expect("italic serif is bundled");
    png(&svg(r#"<text y="30">no family</text>"#), 1.0).expect("text with no family is serif");
}

#[test]
fn text_the_bundled_faces_cannot_set_is_refused() {
    let refused = |text: &str| match png(&svg(text), 1.0) {
        Err(Error::Fonts(problems)) => problems,
        other => panic!("expected a font refusal, got {other:?}"),
    };
    let problems = refused(r#"<text y="30" font-family="Comic Sans MS, cursive">a</text>"#);
    assert_eq!(
        problems,
        ["`font-family: `Comic Sans MS`, cursive` names no bundled face"]
    );
    assert!(
        refused(r#"<text y="30" font-family="serif" font-weight="bold">a</text>"#)[0]
            .contains("weight 700")
    );
    assert!(
        refused(r#"<text y="30" font-family="sans-serif" font-style="italic">a</text>"#)[0]
            .contains("italic sans")
    );
    assert!(refused(r#"<text y="30" font-family="serif">漢</text>"#)[0].contains("U+6F22"));
}

#[test]
fn linked_images_are_refused() {
    assert_eq!(
        png(
            &svg(r#"<image href="/etc/passwd" width="10" height="10"/>"#),
            1.0
        ),
        Err(Error::Image)
    );
}

#[test]
fn malformed_svg_is_refused() {
    assert!(matches!(png("<svg><rect></svg>", 1.0), Err(Error::Svg(_))));
}

#[test]
fn every_refusal_says_what_to_do() {
    for error in [
        Error::Svg("x".into()),
        Error::Image,
        Error::Fonts(vec!["x".into()]),
        Error::Size {
            width: 0.0,
            height: 0.0,
        },
    ] {
        let text = error.to_string();
        assert!(text.lines().count() >= 2, "{text}");
    }
}
