use super::*;

const ORIGIN: &str = "test.kdl";

fn problems(source: &str) -> Vec<Problem> {
    match Palette::parse(source, ORIGIN) {
        Ok(palette) => panic!("expected problems, got {palette:?}"),
        Err(Error::Invalid { problems, .. }) => problems,
        Err(other) => panic!("expected Error::Invalid, got {other:?}"),
    }
}

/// The only problem in `source`, with its line and column.
fn only_problem(source: &str) -> (usize, usize, ProblemKind) {
    let mut found = problems(source);
    assert_eq!(found.len(), 1, "expected one problem, got {found:#?}");
    let problem = found.remove(0);
    (problem.line, problem.column, problem.kind)
}

/// A palette with one valid colour, with `extra` inserted after it, inside `palette`.
fn with(extra: &str) -> String {
    format!("palette \"p\" {{\n    colour \"wine\" \"#3D0716\" role=\"sky-bottom\"\n{extra}\n}}\n")
}

/// Every ```kdl block in a Markdown file.
fn kdl_blocks(markdown: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut current: Option<String> = None;
    for line in markdown.lines() {
        let fence = line.trim_start();
        match &mut current {
            None if fence == "```kdl" => current = Some(String::new()),
            Some(block) if fence == "```" => {
                blocks.push(std::mem::take(block));
                current = None;
            }
            Some(block) => {
                block.push_str(line);
                block.push('\n');
            }
            None => {}
        }
    }
    blocks
}

#[test]
fn a_full_palette_parses() {
    let palette = Palette::parse(
        r##"
palette "estate" {
    colour "nightshade" "#14060B" role="sky-top background"
    colour "wine"       "#3d0716" role="sky-bottom"
    colour "crimson"    "#C2185B" role="accent"
    colour "blossom"    "#F4B6C2" role="petal room-title blush"

    rules {
        background "gradient" from="nightshade" to="wine" direction="vertical"
        saturated only="crimson" use="small-accents"
        petals min=5 max=6
    }
}
"##,
        ORIGIN,
    )
    .expect("a valid palette");

    assert_eq!(palette.name().as_str(), "estate");
    let names: Vec<&str> = palette
        .colours()
        .iter()
        .map(|c| c.name().as_str())
        .collect();
    assert_eq!(names, ["nightshade", "wine", "crimson", "blossom"]);
    let wine = palette.colour("wine").expect("wine");
    assert_eq!(wine.value().to_string(), "#3D0716");
    assert_eq!(wine.value().rgb(), [0x3D, 0x07, 0x16]);
    let roles: Vec<&str> = palette
        .colour("blossom")
        .expect("blossom")
        .roles()
        .iter()
        .map(Name::as_str)
        .collect();
    assert_eq!(roles, ["petal", "room-title", "blush"]);
    let backgrounds: Vec<&str> = palette
        .with_role("background")
        .map(|c| c.name().as_str())
        .collect();
    assert_eq!(backgrounds, ["nightshade"]);

    let rules = palette.rules();
    assert_eq!(
        rules.background,
        Some(Background {
            from: Name::new("nightshade").expect("name"),
            to: Name::new("wine").expect("name"),
            direction: Direction::Vertical,
        })
    );
    assert_eq!(
        rules.saturated,
        Some(Saturated {
            only: Name::new("crimson").expect("name"),
            use_: SaturatedUse::SmallAccents,
        })
    );
    assert_eq!(rules.petals, Some(Petals { min: 5, max: 6 }));
}

#[test]
fn rules_are_optional() {
    let palette = Palette::parse(&with(""), ORIGIN).expect("a valid palette");
    assert_eq!(palette.rules(), &Rules::default());
}

#[test]
fn names_follow_lowercase_kebab_case() {
    for good in ["a", "sky-top", "tint-2", "x9"] {
        assert!(Name::new(good).is_some(), "{good} should be valid");
    }
    for bad in [
        "", "Sky", "sky_top", "-sky", "sky-", "sky--top", "2sky", "sky top", "café",
    ] {
        assert!(Name::new(bad).is_none(), "{bad:?} should be invalid");
    }
}

#[test]
fn hex_is_six_digits_in_either_case() {
    assert_eq!(
        Hex::parse("#c2185b").map(|h| h.to_string()),
        Some("#C2185B".into())
    );
    for bad in [
        "C2185B",
        "#C2185",
        "#C2185BFF",
        "#FFF",
        "#GG185B",
        "#C2185B ",
    ] {
        assert!(Hex::parse(bad).is_none(), "{bad:?} should be invalid");
    }
}

#[test]
fn an_error_prints_position_what_expected_and_next_step() {
    let error = Palette::parse(
        &with("    colur \"ink\" \"#0B0306\" role=\"silhouette\""),
        "palettes/estate.kdl",
    )
    .expect_err("colur is unknown");
    assert_eq!(
        error.to_string(),
        "palettes/estate.kdl:3:5: unknown node `colur` in `palette`\n  \
         expected one of: colour, rules, paint\n  \
         fix the spelling, or remove the node"
    );
}

#[test]
fn every_problem_is_reported_in_file_order() {
    let found = problems(
        r##"palette "p" {
    colour "Wine" "#3D0716" role="sky-bottom"
    colour "ink" "#0B030" role="silhouette"
    colour "mist" "#D9C3C8"
}
"##,
    );
    let kinds: Vec<(usize, &ProblemKind)> = found.iter().map(|p| (p.line, &p.kind)).collect();
    assert!(matches!(
        kinds[0],
        (
            2,
            ProblemKind::InvalidName {
                what: "colour name",
                ..
            }
        )
    ));
    assert!(matches!(kinds[1], (3, ProblemKind::InvalidHex { .. })));
    assert!(matches!(
        kinds[2],
        (
            4,
            ProblemKind::MissingProperty {
                node: "colour",
                name: "role"
            }
        )
    ));
    assert_eq!(found.len(), 3);
}

#[test]
fn kdl_syntax_errors_have_positions() {
    let (line, _, kind) = only_problem("palette \"p\" {\n    colour \"wine\" \"#3D0716\n}\n");
    assert!(line >= 2, "the error points into the file, at line {line}");
    assert!(matches!(kind, ProblemKind::Syntax { .. }));
}

#[test]
fn a_file_without_a_palette_node_is_reported() {
    assert_eq!(
        only_problem("// nothing here\n"),
        (1, 1, ProblemKind::NoPalette)
    );
}

#[test]
fn unknown_top_level_nodes_are_reported() {
    let found = problems("pallete \"p\" {}\n");
    assert!(matches!(
        &found[0].kind,
        ProblemKind::UnknownNode { name, within: "the file", .. } if name == "pallete"
    ));
    assert_eq!(found[1].kind, ProblemKind::NoPalette);
}

#[test]
fn a_second_palette_node_is_a_duplicate() {
    let source = format!("{}palette \"q\" {{}}\n", with(""));
    let (line, column, kind) = only_problem(&source);
    assert_eq!((line, column), (5, 1));
    assert_eq!(
        kind,
        ProblemKind::Duplicate {
            what: "the `palette` node".into(),
            first_line: 1
        }
    );
}

#[test]
fn a_palette_needs_a_name_and_colours() {
    assert!(matches!(
        only_problem("palette {\n    colour \"wine\" \"#3D0716\" role=\"r\"\n}\n").2,
        ProblemKind::WrongArguments {
            node: "palette",
            found: 0,
            ..
        }
    ));
    assert_eq!(
        only_problem("palette \"p\"\n"),
        (1, 1, ProblemKind::NoColours)
    );
    assert!(matches!(
        only_problem("palette \"Estate\" {\n    colour \"wine\" \"#3D0716\" role=\"r\"\n}\n").2,
        ProblemKind::InvalidName {
            what: "palette name",
            ..
        }
    ));
}

#[test]
fn colours_are_checked() {
    let (line, column, kind) = only_problem(&with("    colour \"wine\" \"#000000\" role=\"r\""));
    assert_eq!((line, column), (3, 5));
    assert_eq!(
        kind,
        ProblemKind::Duplicate {
            what: "colour `wine`".into(),
            first_line: 2
        }
    );
    assert!(matches!(
        only_problem(&with("    colour \"ink\" role=\"r\"")).2,
        ProblemKind::WrongArguments {
            node: "colour",
            found: 1,
            ..
        }
    ));
    assert!(matches!(
        only_problem(&with("    colour \"ink\" \"#0B0306\" role=\"r\" hue=\"x\"")).2,
        ProblemKind::UnknownProperty { node: "colour", .. }
    ));
    assert!(matches!(
        only_problem(&with(
            "    colour \"ink\" \"#0B0306\" role=\"a\" role=\"b\""
        ))
        .2,
        ProblemKind::Duplicate { .. }
    ));
    assert!(matches!(
        only_problem(&with("    colour \"ink\" 11 role=\"r\"")).2,
        ProblemKind::WrongType {
            expected: "a string, in quotes",
            ..
        }
    ));
    assert!(matches!(
        only_problem(&with("    colour \"ink\" \"#0B0306\" role=\"r\" { x }")).2,
        ProblemKind::UnexpectedChildren { node: "colour" }
    ));
    assert!(matches!(
        only_problem(&with("    colour \"ink\" (rgb)\"#0B0306\" role=\"r\"")).2,
        ProblemKind::TypeAnnotation
    ));
}

#[test]
fn roles_are_checked() {
    assert!(matches!(
        only_problem(&with("    colour \"ink\" \"#0B0306\" role=\"  \"")).2,
        ProblemKind::NoRoles { .. }
    ));
    assert!(matches!(
        only_problem(&with("    colour \"ink\" \"#0B0306\" role=\"ground ground\"")).2,
        ProblemKind::DuplicateRole { ref role, .. } if role == "ground"
    ));
    assert!(matches!(
        only_problem(&with("    colour \"ink\" \"#0B0306\" role=\"Ground\"")).2,
        ProblemKind::InvalidName { what: "role", .. }
    ));
}

#[test]
fn rules_are_checked() {
    let rules = |body: &str| with(&format!("    rules {{\n{body}\n    }}"));
    assert!(matches!(
        only_problem(&rules("        petals min=5 max=6\n        petals min=1 max=1")).2,
        ProblemKind::Duplicate { ref what, first_line: 4 } if what == "the `petals` rule"
    ));
    assert!(matches!(
        only_problem(&rules("        petals min=6 max=5")).2,
        ProblemKind::PetalRange { min: 6, max: 5 }
    ));
    assert!(matches!(
        only_problem(&rules("        petals min=0 max=5")).2,
        ProblemKind::PetalRange { min: 0, max: 5 }
    ));
    assert!(matches!(
        only_problem(&rules("        petals min=\"5\" max=6")).2,
        ProblemKind::WrongType {
            expected: "a whole number",
            ..
        }
    ));
    assert!(matches!(
        only_problem(&rules("        petals max=6")).2,
        ProblemKind::MissingProperty {
            node: "petals",
            name: "min"
        }
    ));
    assert!(matches!(
        only_problem(&rules("        glow min=1")).2,
        ProblemKind::UnknownNode {
            within: "`rules`",
            ..
        }
    ));
    assert!(matches!(
        only_problem(&rules(
            "        background \"stripes\" from=\"wine\" to=\"wine\" direction=\"vertical\""
        ))
        .2,
        ProblemKind::NotAllowed { ref value, .. } if value == "stripes"
    ));
    assert!(matches!(
        only_problem(&rules(
            "        background \"gradient\" from=\"wine\" to=\"wine\" direction=\"diagonal\""
        ))
        .2,
        ProblemKind::NotAllowed { ref value, .. } if value == "diagonal"
    ));
    assert!(matches!(
        only_problem(&rules("        saturated only=\"wine\" use=\"fills\"")).2,
        ProblemKind::NotAllowed { ref value, .. } if value == "fills"
    ));
}

#[test]
fn rules_must_name_colours_in_the_palette() {
    let source = with(
        "    rules {\n        background \"gradient\" from=\"nightshade\" to=\"wine\" direction=\"vertical\"\n    }",
    );
    let (line, column, kind) = only_problem(&source);
    assert_eq!((line, column), (4, 31));
    assert_eq!(
        kind,
        ProblemKind::UnknownColour {
            rule: "`background`'s `from`".into(),
            name: "nightshade".into()
        }
    );
}

#[test]
fn columns_count_characters_not_bytes() {
    let (line, column, _) =
        only_problem("palette \"p\" {\n    // é\n    colour \"é\" \"#000000\" role=\"r\"\n}\n");
    assert_eq!((line, column), (3, 12));
}

#[test]
fn load_reports_a_missing_file() {
    let error = Palette::load(Path::new("/nonexistent/estate.kdl")).expect_err("no such file");
    assert!(matches!(error, Error::Read { .. }));
    assert!(
        error
            .to_string()
            .starts_with("/nonexistent/estate.kdl: can't read the palette:")
    );
}

#[test]
fn every_kdl_example_in_the_readme_and_format_docs_parses() {
    for (file, markdown) in [
        ("README.md", include_str!("../../README.md")),
        ("docs/palette.md", include_str!("../../docs/palette.md")),
    ] {
        let blocks = kdl_blocks(markdown);
        assert!(!blocks.is_empty(), "{file} has KDL examples");
        for (index, block) in blocks.iter().enumerate() {
            if let Err(error) = Palette::parse(block, &format!("{file} example {}", index + 1)) {
                panic!("{error}");
            }
        }
    }
}

#[test]
fn a_paint_block_renames_keys_for_its_target() {
    let palette = Palette::parse(
        &with("    paint \"json\" {\n        key \"bg\" colour=\"wine\"\n    }"),
        ORIGIN,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let block = palette.paint_block("json").expect("a json block");
    assert_eq!(
        block.keys,
        [("bg".to_owned(), Name::new("wine").expect("name"))]
    );
    assert!(palette.paint_block("css").is_none());
}

#[test]
fn paint_blocks_are_checked() {
    let paint = |body: &str| with(&format!("    paint \"json\" {{\n{body}\n    }}"));
    assert!(matches!(
        only_problem(&with("    paint \"svg\" {}")).2,
        ProblemKind::NotAllowed { ref value, .. } if value == "svg"
    ));
    assert!(matches!(
        only_problem(&paint("        key \"Bg\" colour=\"wine\"")).2,
        ProblemKind::InvalidKey { ref key, ref target } if key == "Bg" && target == "json"
    ));
    assert!(matches!(
        only_problem(&paint("        key \"bg\" colour=\"ink\"")).2,
        ProblemKind::UnknownColour { ref rule, ref name } if name == "ink" && rule == "`paint \"json\"`'s `key`"
    ));
    assert!(matches!(
        only_problem(&paint("        key \"bg\" colour=\"wine\"\n        key \"bg2\" colour=\"wine\"")).2,
        ProblemKind::Duplicate { ref what, first_line: 4 } if what == "a rename of colour `wine`"
    ));
    assert!(matches!(
        only_problem(&paint("        key \"bg\" colour=\"wine\"\n        key \"bg\" colour=\"wine\"")).2,
        ProblemKind::Duplicate { ref what, .. } if what == "the key `bg`"
    ));
    assert!(matches!(
        only_problem(&paint("        name \"bg\" colour=\"wine\"")).2,
        ProblemKind::UnknownNode {
            within: "`paint`",
            ..
        }
    ));
    assert!(matches!(
        only_problem(&with("    paint \"json\" {}\n    paint \"json\" {}")).2,
        ProblemKind::Duplicate { ref what, .. } if what == "the `paint \"json\"` block"
    ));
}

#[test]
fn json_keys_are_lowercase_snake_case() {
    for good in ["bg", "panel_soft", "tint_2"] {
        assert!(is_key("json", good), "{good}");
    }
    for bad in ["", "Bg", "panel-soft", "_bg", "bg_", "bg__x", "2bg"] {
        assert!(!is_key("json", bad), "{bad:?}");
    }
}

#[test]
fn css_keys_are_lowercase_kebab_case() {
    for good in ["bg", "panel-soft", "tint-2"] {
        assert!(is_key("css", good), "{good}");
    }
    for bad in ["", "Bg", "panel_soft", "-bg", "bg-", "bg--x", "2bg"] {
        assert!(!is_key("css", bad), "{bad:?}");
    }
}

#[test]
fn a_key_is_held_to_its_targets_rule() {
    let css = |key: &str| {
        with(&format!(
            "    paint \"css\" {{\n        key \"{key}\" colour=\"wine\"\n    }}"
        ))
    };
    Palette::parse(&css("panel-bg"), ORIGIN).unwrap_or_else(|e| panic!("{e}"));
    let (_, _, kind) = only_problem(&css("panel_bg"));
    assert!(
        matches!(kind, ProblemKind::InvalidKey { ref key, ref target } if key == "panel_bg" && target == "css"),
        "{kind:?}"
    );
}

#[test]
fn kitty_keys_are_kittys_colour_settings() {
    for good in [
        "background",
        "cursor_text_color",
        "color0",
        "color15",
        "color255",
    ] {
        assert!(is_key("kitty", good), "{good}");
    }
    for bad in ["bg", "color256", "color01", "color", "colour0", "font_size"] {
        assert!(!is_key("kitty", bad), "{bad:?}");
    }
    assert!(is_key("starship", "panel_soft"));
    assert!(!is_key("starship", "panel-soft"));
}

#[test]
fn only_kitty_lets_one_colour_fill_several_keys() {
    let block = |target: &str| {
        with(&format!(
            "    paint \"{target}\" {{\n        key \"color1\" colour=\"wine\"\n        key \"color9\" colour=\"wine\"\n    }}"
        ))
    };
    let palette = Palette::parse(&block("kitty"), ORIGIN).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(palette.paint_block("kitty").map(|b| b.keys.len()), Some(2));
    assert!(matches!(
        only_problem(&block("json")).2,
        ProblemKind::Duplicate { ref what, .. } if what == "a rename of colour `wine`"
    ));
    let (_, _, kind) = only_problem(&with(
        "    paint \"kitty\" {\n        key \"bg\" colour=\"wine\"\n    }",
    ));
    assert!(
        matches!(kind, ProblemKind::InvalidKey { ref key, ref target } if key == "bg" && target == "kitty"),
        "{kind:?}"
    );
}

#[test]
fn noctalia_keys_are_its_roles_and_terminal_colours() {
    for good in [
        "primary",
        "on_surface_variant",
        "terminal.cursor_text",
        "terminal.bright.white",
    ] {
        assert!(is_key("noctalia", good), "{good}");
    }
    for bad in [
        "mPrimary",
        "terminal",
        "terminal.normal",
        "terminal.normal.orange",
        "surface_variant",
    ] {
        assert!(!is_key("noctalia", bad), "{bad:?}");
    }
    let palette = Palette::parse(
        &with("    paint \"noctalia\" {\n        key \"surface\" colour=\"wine\"\n        key \"terminal.background\" colour=\"wine\"\n    }"),
        ORIGIN,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        palette.paint_block("noctalia").map(|b| b.keys.len()),
        Some(2)
    );
}
