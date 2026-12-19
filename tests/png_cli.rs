//! PNG from the command line: `frame --png` at the master guide's sizes, and `render`
//! (the render decision). Tests run with standard output on a pipe, so PNG is allowed.

use std::path::Path;
use std::process::Command;

fn gildframe(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_gildframe"))
        .args(args)
        .output()
        .expect("gildframe runs")
}

/// Width and height from a PNG's IHDR chunk.
fn dimensions(png: &[u8]) -> (u32, u32) {
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n", "a PNG signature");
    let read = |at: usize| u32::from_be_bytes([png[at], png[at + 1], png[at + 2], png[at + 3]]);
    (read(16), read(20))
}

const TEXT: [&str; 6] = [
    "--name",
    "Gildframe",
    "--room",
    "the gallery",
    "--tagline",
    "One palette, hung in every room.",
];

#[test]
fn frame_png_is_at_the_guides_sizes() {
    for (size, expected) in [("masthead", (2400, 600)), ("social", (1280, 640))] {
        let mut args = vec!["frame", "--png", "--size", size];
        args.extend(TEXT);
        let output = gildframe(&args);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(dimensions(&output.stdout), expected, "{size}");
    }
}

#[test]
fn render_draws_an_svg_file_at_a_scale() {
    let path = std::env::temp_dir().join(format!("gildframe-render-{}.svg", std::process::id()));
    std::fs::write(
        &path,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="120" height="30"><rect width="120" height="30" fill="#14060B"/><text y="20" font-family="Liberation Serif">Gild</text></svg>"##,
    )
    .expect("write a test SVG");
    let output = gildframe(&["render", "--scale", "2", &path.to_string_lossy()]);
    std::fs::remove_file(&path).expect("remove the test SVG");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(dimensions(&output.stdout), (240, 60));
}

#[test]
fn render_refuses_a_missing_file_and_unbundled_fonts_with_status_2() {
    let output = gildframe(&["render", "/nonexistent/art.svg"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("can't read it"));

    let path = std::env::temp_dir().join(format!("gildframe-fonts-{}.svg", std::process::id()));
    std::fs::write(
        &path,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"><text font-family="Papyrus">a</text></svg>"#,
    )
    .expect("write a test SVG");
    let output = gildframe(&["render", &path.to_string_lossy()]);
    std::fs::remove_file(&path).expect("remove the test SVG");
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("`Papyrus`"));
    assert!(
        output.stdout.is_empty(),
        "nothing is printed when render refuses"
    );
}

#[test]
fn frame_sets_text_over_art_and_refuses_other_extensions() {
    let art = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/art-night-4x1.jpg");
    let mut args = vec!["frame", "--art", art.to_str().expect("a UTF-8 path")];
    args.extend(TEXT);
    let output = gildframe(&args);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(dimensions(&output.stdout), (2400, 600));

    let mut args = vec!["frame", "--art", "art.gif"];
    args.extend(TEXT);
    let output = gildframe(&args);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains(".png, .jpg or .jpeg"));
}
