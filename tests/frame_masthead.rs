//! Gildframe's own art, drawn by `frame` with its motif (#8, #9, #11, #73), is what `frame` draws today:
//! if `frame`'s drawing changes, these fail until the committed files are redrawn with the
//! commands in `.assets/BRAND.md`.

use std::process::Command;

const TEXT: [&str; 6] = [
    "--name",
    "Gildframe",
    "--room",
    "the gallery",
    "--tagline",
    "One palette, hung in every room.",
];

fn frame(extra: &[&str]) -> Vec<u8> {
    let output = Command::new(env!("CARGO_BIN_EXE_gildframe"))
        .args(["frame", "--motif", "gildframe"])
        .args(extra)
        .args(TEXT)
        .output()
        .expect("gildframe runs");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    output.stdout
}

/// Width and height from a PNG's IHDR chunk.
fn dimensions(png: &[u8]) -> (u32, u32) {
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n", "a PNG signature");
    let read = |at: usize| u32::from_be_bytes([png[at], png[at + 1], png[at + 2], png[at + 3]]);
    (read(16), read(20))
}

#[test]
fn the_committed_masthead_is_what_frame_draws() {
    assert_eq!(
        String::from_utf8_lossy(&frame(&[])),
        include_str!("../.assets/gildframe-masthead.svg"),
        "redraw .assets/gildframe-masthead.svg as .assets/BRAND.md shows"
    );
}

#[test]
fn the_committed_social_preview_is_what_frame_draws() {
    assert_eq!(
        String::from_utf8_lossy(&frame(&["--size", "social"])),
        include_str!("../.assets/gildframe-social-preview.svg"),
        "redraw .assets/gildframe-social-preview.svg as .assets/BRAND.md shows"
    );
}

/// The PNGs are checked for their size, not their bytes: rasterising can differ in the last
/// bit of a pixel between processors, and the SVG tests above already hold the drawing.
#[test]
fn the_committed_pngs_are_at_the_guides_sizes() {
    assert_eq!(
        dimensions(include_bytes!("../.assets/gildframe-masthead.png")),
        (2400, 600)
    );
    assert_eq!(
        dimensions(include_bytes!("../.assets/gildframe-social-preview.png")),
        (1280, 640)
    );
}
