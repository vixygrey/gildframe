//! Gildframe's own masthead, the first `frame` painted (#8), is what `frame` draws today:
//! if `frame`'s drawing changes, this fails until the committed file is redrawn.

use std::process::Command;

#[test]
fn the_committed_masthead_is_what_frame_draws() {
    let output = Command::new(env!("CARGO_BIN_EXE_gildframe"))
        .args([
            "frame",
            "--name",
            "Gildframe",
            "--room",
            "the gallery",
            "--tagline",
            "One palette, hung in every room.",
        ])
        .output()
        .expect("gildframe runs");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        include_str!("../.assets/gildframe-masthead.svg"),
        "redraw .assets/gildframe-masthead.svg with the command in this test"
    );
}
