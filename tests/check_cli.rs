//! `gildframe check` as people and Hedgewitch run it: exit statuses, the built-in palette
//! and `--palette`, and `--json` against `docs/check.schema.json` (the check decision).

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const SCHEMA: &str = include_str!("../docs/check.schema.json");

/// A temporary folder for one test, removed when dropped.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("gildframe-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&path).expect("a temporary folder");
        Self(path)
    }

    fn file(&self, name: &str, contents: &str) -> PathBuf {
        let path = self.0.join(name);
        std::fs::write(&path, contents).expect("write a test file");
        path
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_dir_all(&self.0) {
            eprintln!("couldn't remove {}: {error}", self.0.display());
        }
    }
}

fn check(args: &[&Path]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_gildframe"))
        .arg("check")
        .args(args)
        .output()
        .expect("gildframe runs")
}

fn status(output: &Output) -> i32 {
    output.status.code().expect("an exit status, not a signal")
}

/// Estate art with five marked petals, all on-palette, readable text, and a small Leaf accent.
const GOOD_ART: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 300">
<defs><path id="petal" d="M0 0 Q4 -4 8 0 Q4 4 0 0" fill="#FFC2EC"/></defs>
<rect width="1200" height="300" fill="#1F2423"/>
<use href="#petal" x="600" y="40"/><use href="#petal" x="650" y="80"/><use href="#petal" x="700" y="60"/>
<use href="#petal" x="760" y="90"/><use href="#petal" x="820" y="50"/>
<rect x="900" y="150" width="6" height="10" fill="#A8E88F"/>
<text x="60" y="140" font-size="64" fill="#F8F8F2">Gildframe</text>
<text x="64" y="180" font-size="24" fill="#FFC2EC">the gallery</text>
<text x="64" y="220" font-size="18" fill="#D5ECDC">One palette, hung in every room.</text>
</svg>
"##;

#[test]
fn good_art_and_themes_pass_against_estate() {
    let folder = Folder::new("pass");
    let art = folder.file("masthead.svg", GOOD_ART);
    let theme = folder.file("kitty.conf", "background #262B2A\nforeground #F8F8F2\n");
    let output = check(&[&art, &theme]);
    assert_eq!(
        status(&output),
        0,
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("2 file(s) pass, against the `estate` palette")
    );
}

#[test]
fn findings_exit_1_and_print_file_line_and_column() {
    let folder = Folder::new("findings");
    let theme = folder.file("theme.conf", "fg #123456\n");
    let output = check(&[&theme]);
    assert_eq!(status(&output), 1);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.starts_with(&format!(
            "{}:1:4: `#123456` isn't a colour in the `estate` palette\n",
            theme.display()
        )),
        "{stdout}"
    );
}

#[test]
fn an_uncheckable_file_exits_2() {
    let folder = Folder::new("uncheckable");
    let art = folder.file(
        "styled.svg",
        "<svg xmlns=\"http://www.w3.org/2000/svg\"><style>rect{}</style></svg>",
    );
    let output = check(&[&art]);
    assert_eq!(status(&output), 2);
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("can't check: it has a CSS `<style>` stylesheet")
    );
}

#[test]
fn palette_checks_against_another_palette_and_an_invalid_one_exits_2() {
    let folder = Folder::new("palette");
    let palette = folder.file(
        "mono.kdl",
        "palette \"mono\" {\n    colour \"ink\" \"#123456\" role=\"foreground\"\n}\n",
    );
    let theme = folder.file("theme.conf", "fg #123456\n");
    let output = Command::new(env!("CARGO_BIN_EXE_gildframe"))
        .args(["check", "--palette"])
        .arg(&palette)
        .arg(&theme)
        .output()
        .expect("gildframe runs");
    assert_eq!(
        status(&output),
        0,
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stderr).contains("against the `mono` palette"));

    let broken = folder.file("broken.kdl", "palette \"broken\" {\n    colur \"x\"\n}\n");
    let output = Command::new(env!("CARGO_BIN_EXE_gildframe"))
        .args(["check", "--palette"])
        .arg(&broken)
        .arg(&theme)
        .output()
        .expect("gildframe runs");
    assert_eq!(status(&output), 2);
    assert!(String::from_utf8_lossy(&output.stderr).contains("unknown node `colur`"));
}

#[test]
fn json_matches_the_schema_for_every_kind_of_finding_note_and_error() {
    let folder = Folder::new("json");
    // Every finding kind: off-palette, petal count (none here), saturated text and large
    // fill, contrast; a note (gradient-filled text); and an error (a missing file).
    let art = folder.file(
        "all.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">
<rect width="100" height="100" fill="#123456"/>
<rect width="50" height="50" fill="#A8E88F"/>
<text font-size="12" fill="#A8E88F">red</text>
<text font-size="12" fill="#8F6B78">dim</text>
<text fill="url(#g)">gradient</text>
</svg>
"##,
    );
    let missing = folder.0.join("missing.svg");
    let output = Command::new(env!("CARGO_BIN_EXE_gildframe"))
        .args(["check", "--json"])
        .arg(&art)
        .arg(&missing)
        .output()
        .expect("gildframe runs");
    assert_eq!(status(&output), 2);

    let report: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("--json prints JSON");
    let schema: serde_json::Value = serde_json::from_str(SCHEMA).expect("the schema is JSON");
    let validator = jsonschema::validator_for(&schema).expect("the schema is a valid JSON Schema");
    let problems: Vec<String> = validator
        .iter_errors(&report)
        .map(|e| e.to_string())
        .collect();
    assert!(problems.is_empty(), "{problems:#?}\n{report:#}");

    let kinds: Vec<&str> = report["files"][0]["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .filter_map(|f| f["kind"].as_str())
        .collect();
    for kind in [
        "off_palette",
        "petal_count",
        "saturated_text_fill",
        "saturated_large_fill",
        "contrast",
    ] {
        assert!(kinds.contains(&kind), "no {kind} finding in {kinds:?}");
    }
    assert_eq!(
        report["files"][0]["notes"].as_array().map(Vec::len),
        Some(1)
    );
    assert_eq!(report["errors"].as_array().map(Vec::len), Some(1));
}

#[test]
fn json_for_raster_art_matches_the_schema() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/raster-off-hue.jpg");
    let output = Command::new(env!("CARGO_BIN_EXE_gildframe"))
        .args(["check", "--json"])
        .arg(&fixture)
        .output()
        .expect("gildframe runs");
    assert_eq!(status(&output), 1);
    let report: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("--json prints JSON");
    let schema: serde_json::Value = serde_json::from_str(SCHEMA).expect("the schema is JSON");
    let validator = jsonschema::validator_for(&schema).expect("a valid schema");
    let problems: Vec<String> = validator
        .iter_errors(&report)
        .map(|e| e.to_string())
        .collect();
    assert!(problems.is_empty(), "{problems:#?}\n{report:#}");
    assert_eq!(report["files"][0]["kind"], "raster");
    let finding = &report["files"][0]["findings"][0];
    assert_eq!(finding["kind"], "off_palette_area");
    assert!(
        finding.get("x").is_some() && finding.get("line").is_none(),
        "{finding:#}"
    );
}

#[test]
fn the_schema_rejects_a_finding_with_both_kinds_of_position() {
    let schema: serde_json::Value = serde_json::from_str(SCHEMA).expect("the schema is JSON");
    let validator = jsonschema::validator_for(&schema).expect("a valid schema");
    let report = serde_json::json!({
        "palette": "estate",
        "files": [{
            "path": "a.svg", "kind": "svg", "notes": [],
            "findings": [{
                "line": 1, "column": 1, "x": 0, "y": 0, "kind": "off_palette",
                "message": "m", "fix": "f", "colour": "#123456", "written": "#123456"
            }]
        }],
        "errors": []
    });
    assert!(!validator.is_valid(&report));
}

#[test]
fn the_schema_rejects_a_finding_with_fields_from_another_kind() {
    let schema: serde_json::Value = serde_json::from_str(SCHEMA).expect("the schema is JSON");
    let validator = jsonschema::validator_for(&schema).expect("a valid schema");
    let report = serde_json::json!({
        "palette": "estate",
        "files": [{
            "path": "a.svg", "kind": "svg", "notes": [],
            "findings": [{
                "line": 1, "column": 1, "kind": "off_palette", "message": "m", "fix": "f",
                "colour": "#123456", "written": "#123456", "found": 3
            }]
        }],
        "errors": []
    });
    assert!(!validator.is_valid(&report));
}

#[test]
fn paint_json_round_trips_through_check() {
    let folder = Folder::new("paint");
    let output = Command::new(env!("CARGO_BIN_EXE_gildframe"))
        .args(["paint", "json"])
        .output()
        .expect("gildframe runs");
    assert_eq!(status(&output), 0);
    let painted = String::from_utf8(output.stdout).expect("UTF-8");
    let file = folder.file("palette.json", &painted);
    let output = Command::new(env!("CARGO_BIN_EXE_gildframe"))
        .args(["paint", "json", "--check"])
        .arg(&file)
        .output()
        .expect("gildframe runs");
    assert_eq!(
        status(&output),
        0,
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let drifted = folder.file("drifted.json", &painted.replace("#262b2a", "#000000"));
    let output = Command::new(env!("CARGO_BIN_EXE_gildframe"))
        .args(["paint", "json", "--check"])
        .arg(&drifted)
        .output()
        .expect("gildframe runs");
    assert_eq!(status(&output), 1);
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("bg is #000000, the palette says #262b2a")
    );
}

#[test]
fn paint_css_round_trips_through_check() {
    let folder = Folder::new("paint-css");
    let output = Command::new(env!("CARGO_BIN_EXE_gildframe"))
        .args(["paint", "css"])
        .output()
        .expect("gildframe runs");
    assert_eq!(status(&output), 0);
    let painted = String::from_utf8(output.stdout).expect("UTF-8");
    let file = folder.file("estate.css", &painted);
    let output = Command::new(env!("CARGO_BIN_EXE_gildframe"))
        .args(["paint", "css", "--check"])
        .arg(&file)
        .output()
        .expect("gildframe runs");
    assert_eq!(
        status(&output),
        0,
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let drifted = folder.file("drifted.css", &painted.replace("#262b2a", "#000000"));
    let output = Command::new(env!("CARGO_BIN_EXE_gildframe"))
        .args(["paint", "css", "--check"])
        .arg(&drifted)
        .output()
        .expect("gildframe runs");
    assert_eq!(status(&output), 1);
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("bg is #000000, the palette says #262b2a")
    );
}

#[test]
fn paint_kitty_starship_and_noctalia_round_trip_through_check() {
    let folder = Folder::new("paint-kitty-starship");
    for target in ["kitty", "starship", "noctalia"] {
        let output = Command::new(env!("CARGO_BIN_EXE_gildframe"))
            .args(["paint", target])
            .output()
            .expect("gildframe runs");
        assert_eq!(status(&output), 0, "{target}");
        let painted = String::from_utf8(output.stdout).expect("UTF-8");
        let file = folder.file(&format!("estate.{target}"), &painted);
        let output = Command::new(env!("CARGO_BIN_EXE_gildframe"))
            .args(["paint", target, "--check"])
            .arg(&file)
            .output()
            .expect("gildframe runs");
        assert_eq!(
            status(&output),
            0,
            "{target}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let drifted = folder.file(
            &format!("drifted.{target}"),
            &painted.replace("#262b2a", "#000000"),
        );
        let output = Command::new(env!("CARGO_BIN_EXE_gildframe"))
            .args(["paint", target, "--check"])
            .arg(&drifted)
            .output()
            .expect("gildframe runs");
        assert_eq!(status(&output), 1, "{target}");
        assert!(
            String::from_utf8_lossy(&output.stderr)
                .contains("is #000000, the palette says #262b2a"),
            "{target}"
        );
    }
}
