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
    // Hallow's four keys by job, renamed by the palette's `paint "json"` block, and the
    // Sakura Grove values behind them.
    for (key, value) in [
        ("bg", "#262b2a"),
        ("fg", "#f8f8f2"),
        ("muted", "#d5ecdc"),
        ("blush", "#ffc2ec"),
        ("shade", "#1f2423"),
        ("moss", "#41504a"),
        ("leaf", "#a8e88f"),
        ("panel", "#2f3633"),
        ("panel_soft", "#2b312f"),
        ("selection", "#56705f"),
        ("dim", "#9db8a6"),
        ("comment", "#7f9c8b"),
        ("cyan", "#9be7ff"),
        ("peach", "#ffcf93"),
        ("rose", "#ff9fe3"),
        ("lilac", "#b9b2ff"),
        ("red", "#ff7aa8"),
        ("yellow", "#fff0a8"),
    ] {
        assert_eq!(colours.get(key).map(String::as_str), Some(value), "{key}");
    }
    assert_eq!(colours.len(), 26, "every palette colour");
    assert!(
        json.starts_with(
            "{\n  \"name\": \"estate\",\n  \"colors\": {\n    \"shade\": \"#1f2423\",\n"
        )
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
        .replace("\"bg\": \"#262b2a\"", "\"bg\": \"#000000\"")
        .replace("    \"moss\": \"#41504a\",\n", "")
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
    assert_eq!(added, ["moss"]);
    assert_eq!(removed, ["extra"]);
    assert_eq!(
        changed,
        [("bg".to_owned(), "#000000".to_owned(), "#262b2a".to_owned())]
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
