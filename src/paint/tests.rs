use super::*;
use crate::palette::PAINT_TARGETS;

#[test]
fn targets_match_the_palette_format() {
    let names: Vec<&str> = Target::ALL.iter().map(|t| t.name()).collect();
    assert_eq!(names, PAINT_TARGETS);
}

#[test]
fn estate_as_json_keeps_hallows_keys_and_values() {
    let json = paint(&Palette::estate(), Target::Json).unwrap_or_else(|e| panic!("{e}"));
    let colours = colours_in(&json).expect("a colors object");
    // Hallow's theme/palette.json on 2026-12-15: every key and value it had stays the same.
    for (key, value) in [
        ("bg", "#14060b"),
        ("panel", "#241018"),
        ("panel_soft", "#1d0a12"),
        ("current", "#361420"),
        ("selection", "#4a1a2c"),
        ("fg", "#f6ece4"),
        ("muted", "#d9c3c8"),
        ("dim", "#ab8e97"),
        ("comment", "#8f6b78"),
        ("cyan", "#7fc4c0"),
        ("mint", "#8fb573"),
        ("peach", "#e3b36a"),
        ("rose", "#e85d8f"),
        ("blush", "#f4b6c2"),
        ("lilac", "#a99bd8"),
        ("red", "#e0445e"),
        ("yellow", "#f2d49b"),
    ] {
        assert_eq!(colours.get(key).map(String::as_str), Some(value), "{key}");
    }
    assert_eq!(colours.len(), 27, "every palette colour");
    assert!(
        json.starts_with("{\n  \"name\": \"estate\",\n  \"colors\": {\n    \"bg\": \"#14060b\",\n")
    );
    assert!(json.ends_with("\n  }\n}\n"));
    serde_json::from_str::<serde_json::Value>(&json).expect("valid JSON");
}

#[test]
fn keys_default_to_snake_case_names() {
    let palette = Palette::parse(
        "palette \"p\" {\n    colour \"panel-soft\" \"#1D0A12\" role=\"panel\"\n}\n",
        "p.kdl",
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let json = paint(&palette, Target::Json).unwrap_or_else(|e| panic!("{e}"));
    assert!(json.contains("\"panel_soft\": \"#1d0a12\""), "{json}");
}

#[test]
fn a_rename_that_clashes_is_refused() {
    let palette = Palette::parse(
        "palette \"p\" {\n    colour \"bg\" \"#000000\" role=\"a\"\n    colour \"night\" \"#111111\" role=\"b\"\n    paint \"json\" {\n        key \"bg\" colour=\"night\"\n    }\n}\n",
        "p.kdl",
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let error = paint(&palette, Target::Json).expect_err("bg twice");
    assert_eq!(
        error,
        Error::KeyClash {
            target: "json",
            key: "bg".into(),
            colours: ("bg".into(), "night".into())
        }
    );
}

#[test]
fn check_passes_what_paint_prints_and_says_how_others_drift() {
    let palette = Palette::estate();
    let painted = paint(&palette, Target::Json).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(check(&palette, Target::Json, &painted), Ok(None));

    let drifted = painted
        .replace("\"bg\": \"#14060b\"", "\"bg\": \"#000000\"")
        .replace("    \"wine\": \"#3d0716\",\n", "")
        .replace(
            "\"colors\": {\n",
            "\"colors\": {\n    \"extra\": \"#123456\",\n",
        );
    let Ok(Some(Drift::Colours {
        added,
        removed,
        changed,
    })) = check(&palette, Target::Json, &drifted)
    else {
        panic!("expected colour drift");
    };
    assert_eq!(added, ["wine"]);
    assert_eq!(removed, ["extra"]);
    assert_eq!(
        changed,
        [("bg".to_owned(), "#000000".to_owned(), "#14060b".to_owned())]
    );

    let reformatted = painted.replace("  ", "\t");
    assert_eq!(
        check(&palette, Target::Json, &reformatted),
        Ok(Some(Drift::Layout))
    );
    assert_eq!(
        check(&palette, Target::Json, "not json"),
        Ok(Some(Drift::Layout))
    );
}
