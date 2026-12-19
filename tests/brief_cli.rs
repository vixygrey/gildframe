//! `gildframe brief` from the command line: a `--reference` that isn't a file is refused
//! before anything is read (the brief decision).

use std::process::Command;

#[test]
fn a_reference_that_isnt_a_file_is_refused() {
    let output = Command::new(env!("CARGO_BIN_EXE_gildframe"))
        .args([
            "brief",
            "--guide",
            "no-such-guide.md",
            "--reference",
            "no-such-art.png",
        ])
        .output()
        .expect("gildframe runs");
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("--reference no-such-art.png isn't a file"),
        "{stderr}"
    );
    assert!(output.stdout.is_empty());
}
