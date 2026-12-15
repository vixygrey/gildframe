use std::path::PathBuf;

use super::*;

/// A palette with the art rules, a dark background, and a few text colours.
const PALETTE: &str = r##"
palette "test" {
    colour "night"   "#14060B" role="sky-top background"
    colour "wine"    "#3D0716" role="sky-bottom"
    colour "crimson" "#C2185B" role="accent"
    colour "bone"    "#F6ECE4" role="title"
    colour "comment" "#8F6B78" role="comment"
    colour "petal"   "#F4B6C2" role="petal"
    rules {
        background "gradient" from="night" to="wine" direction="vertical"
        saturated only="crimson" use="small-accents"
        petals min=2 max=3
    }
}
"##;

const NORMAL: f64 = 4.5;

fn palette() -> Palette {
    Palette::parse(PALETTE, "test.kdl").unwrap_or_else(|error| panic!("{error}"))
}

/// An SVG 100 by 100 with two marked petals, wrapping `body` on line 4.
fn art(body: &str) -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 100 100">
<defs><circle id="petal" r="1" fill="#F4B6C2"/></defs>
<use href="#petal" x="10" y="10"/><use xlink:href="#petal" x="20" y="20"/>
{body}
</svg>
"##
    )
}

fn svg(text: &str) -> (Vec<Finding>, Vec<String>) {
    svg::check(&palette(), text).unwrap_or_else(|(message, _)| panic!("uncheckable: {message}"))
}

fn kinds(findings: &[Finding]) -> Vec<&FindingKind> {
    findings.iter().map(|f| &f.kind).collect()
}

#[test]
fn clean_art_passes() {
    let (findings, notes) = svg(&art(
        r##"<rect width="100" height="100" fill="#14060B"/><text font-size="12" fill="#F6ECE4">Hello</text>"##,
    ));
    assert_eq!(findings, []);
    assert_eq!(notes, Vec::<String>::new());
}

#[test]
fn off_palette_colours_are_found_in_every_form_and_place() {
    let (findings, _) = svg(&art(
        r##"<rect fill="#123456"/><rect style="stroke: rgb(255, 0, 0)"/>
<linearGradient><stop stop-color="white"/></linearGradient><rect fill="url(#g) #ABCDEF"/>"##,
    ));
    let colours: Vec<&str> = findings
        .iter()
        .filter_map(|f| match &f.kind {
            FindingKind::OffPalette { colour, .. } => Some(colour.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(colours, ["#123456", "#FF0000", "#FFFFFF", "#ABCDEF"]);
    let first = &findings[0];
    assert_eq!(
        first.at,
        Position::Text {
            line: 4,
            column: 13
        }
    );
    assert!(first.fix.contains("the closest is"), "{}", first.fix);
}

#[test]
fn a_colour_in_a_style_declaration_points_at_its_value() {
    let (findings, _) = svg(&art(r##"<rect style="opacity: 1; fill: #123456"/>"##));
    assert_eq!(
        findings[0].at,
        Position::Text {
            line: 4,
            column: 32
        }
    );
}

#[test]
fn petals_are_counted_through_use_symbol_and_class() {
    // Two petals from `art`, and a third drawn from a symbol: within 2 to 3.
    let (findings, _) = svg(&art(
        r##"<symbol id="petal-b"><circle r="1" fill="#F4B6C2"/></symbol><use href="#petal-b"/>"##,
    ));
    assert_eq!(findings, []);

    // Two from `art`, one by class and one by id: four is over the limit.
    let (findings, _) = svg(&art(
        r##"<circle class="leaf petal" r="1" fill="#F4B6C2"/><circle id="petal-c" r="1" fill="#F4B6C2"/>"##,
    ));
    assert_eq!(
        kinds(&findings),
        [&FindingKind::PetalCount {
            found: 4,
            min: 2,
            max: 3
        }]
    );
    assert_eq!(findings[0].at, Position::Text { line: 1, column: 1 });
}

#[test]
fn petals_inside_defs_count_only_where_drawn() {
    let text = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><defs><circle id="petal" r="1" fill="#F4B6C2"/></defs></svg>"##;
    let (findings, _) = svg(text);
    assert_eq!(
        kinds(&findings),
        [&FindingKind::PetalCount {
            found: 0,
            min: 2,
            max: 3
        }]
    );
}

#[test]
fn the_saturated_colour_may_fill_small_shapes_and_strokes() {
    // 1% of a 100 by 100 canvas is 100: a 10 by 10 square is exactly at the limit.
    let (findings, _) = svg(&art(
        r##"<rect width="10" height="10" fill="#C2185B"/><rect width="90" height="90" fill="none" stroke="#C2185B"/>"##,
    ));
    assert_eq!(findings, []);
}

#[test]
fn the_saturated_colour_may_not_fill_large_shapes_after_transforms() {
    let (findings, _) = svg(&art(
        r##"<g transform="scale(3)"><rect width="10" height="10" fill="#C2185B"/></g>
<path d="M0 0 L50 0 L50 50 Z" fill="#C2185B"/>
<g fill="#C2185B"><circle cx="50" cy="50" r="20"/></g>"##,
    ));
    let shares: Vec<f64> = findings
        .iter()
        .filter_map(|f| match f.kind {
            FindingKind::SaturatedLargeFill {
                percent_of_canvas, ..
            } => Some(percent_of_canvas),
            _ => None,
        })
        .collect();
    assert_eq!(shares, [9.0, 25.0, 16.0]);
}

#[test]
fn current_color_resolves_through_inheritance() {
    let (findings, _) = svg(&art(
        r##"<g color="#C2185B"><rect width="50" height="50" fill="currentColor"/></g>"##,
    ));
    assert!(matches!(
        kinds(&findings)[..],
        [FindingKind::SaturatedLargeFill { .. }]
    ));
}

#[test]
fn the_saturated_colour_never_fills_text() {
    let (findings, _) = svg(&art(r##"<text font-size="40" fill="#C2185B">Name</text>"##));
    assert!(
        kinds(&findings)
            .iter()
            .any(|k| matches!(k, FindingKind::SaturatedTextFill { .. }))
    );
}

#[test]
fn text_contrast_is_judged_against_the_worse_background() {
    // comment (#8F6B78) is 4.28:1 on night and 3.66:1 on wine: wine is the worse, and both
    // are under the 4.5:1 normal text needs.
    let (findings, _) = svg(&art(
        r##"<text font-size="12" fill="#8F6B78">tagline</text>"##,
    ));
    let [
        FindingKind::Contrast {
            text,
            background,
            ratio,
            required,
        },
    ] = &kinds(&findings)[..]
    else {
        panic!("expected one contrast finding, got {findings:#?}");
    };
    assert_eq!((text.as_str(), background.as_str()), ("#8F6B78", "#3D0716"));
    assert!((ratio - 3.66).abs() < 0.01, "ratio {ratio}");
    assert!((required - NORMAL).abs() < 1e-9);
}

#[test]
fn large_text_needs_less_contrast() {
    // #8F6B78 is 3.66:1 on wine: enough for large text (3:1), not for normal text (4.5:1).
    let mid = r##"
palette "mid" {
    colour "night" "#14060B" role="background"
    colour "wine"  "#3D0716" role="sky-bottom"
    colour "grey"  "#8F6B78" role="text"
    rules { background "gradient" from="night" to="wine" direction="vertical"; }
}
"##;
    let palette = Palette::parse(mid, "mid.kdl").unwrap_or_else(|error| panic!("{error}"));
    let page = |text: &str| {
        format!(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10">{text}</svg>"##)
    };
    let run = |text: &str| {
        svg::check(&palette, &page(text))
            .map(|(findings, _)| findings.len())
            .map_err(|(message, _)| message)
    };
    assert_eq!(
        run(r##"<text font-size="16" fill="#8F6B78">a</text>"##),
        Ok(1)
    );
    assert_eq!(
        run(r##"<text font-size="24" fill="#8F6B78">a</text>"##),
        Ok(0)
    );
    assert_eq!(
        run(r##"<text style="font-size: 19px; font-weight: bold" fill="#8F6B78">a</text>"##),
        Ok(0)
    );
    assert_eq!(
        run(r##"<text font-size="2em" fill="#8F6B78">a</text>"##),
        Ok(1)
    );
}

#[test]
fn text_filled_with_a_gradient_is_noted_not_judged() {
    let (findings, notes) = svg(&art(r##"<text fill="url(#g)">a</text>"##));
    assert_eq!(findings, []);
    assert!(
        notes.iter().any(|n| n.contains("contrast wasn't judged")),
        "{notes:?}"
    );
}

#[test]
fn a_css_stylesheet_is_refused() {
    let error = svg::check(&palette(), &art("<style>rect { fill: red }</style>"))
        .expect_err("CSS isn't supported");
    assert!(
        error.0.contains("CSS `<style>` stylesheet at line 4"),
        "{}",
        error.0
    );
}

#[test]
fn a_use_loop_is_refused() {
    let error = svg::check(
        &palette(),
        &art(r##"<g id="loop"><use href="#loop"/></g>"##),
    )
    .expect_err("a loop");
    assert!(error.0.contains("form a loop"), "{}", error.0);
}

#[test]
fn malformed_xml_is_refused() {
    let error = svg::check(&palette(), "<svg><rect></svg>").expect_err("not XML");
    assert!(
        error.0.starts_with("it isn't well-formed XML"),
        "{}",
        error.0
    );
}

#[test]
fn themes_find_six_and_eight_digit_hex_only() {
    let text = "bg = #14060b\nfg = #F6ECE4cc\nbad = #123456\nalso = #ABCDEF80\nissue #123 and #1234567 and #C2185Bx\n";
    let findings = theme::check(&palette(), text);
    let found: Vec<(usize, usize, &str)> = findings
        .iter()
        .filter_map(|f| match &f.kind {
            FindingKind::OffPalette { written, .. } => match f.at {
                Position::Text { line, column } => Some((line, column, written.as_str())),
                Position::Pixel { .. } => None,
            },
            _ => None,
        })
        .collect();
    assert_eq!(found, [(3, 7, "#123456"), (4, 8, "#ABCDEF80")]);
}

#[test]
fn check_judges_by_extension_and_refuses_what_it_cannot_read() {
    let dir = std::env::temp_dir().join(format!("gildframe-check-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a temporary folder");
    let art_path = dir.join("art.SVG");
    let theme_path = dir.join("theme.conf");
    let raster_path = dir.join("art.png");
    let missing = dir.join("missing.svg");
    std::fs::write(&art_path, art("")).expect("write");
    std::fs::write(&theme_path, "fg = #F6ECE4\n").expect("write");
    std::fs::write(&raster_path, [0x89, b'P', b'N', b'G', 0xff, 0xfe]).expect("write");

    let report = check(
        &palette(),
        &[&art_path, &theme_path, &raster_path, &missing],
    );
    std::fs::remove_dir_all(&dir).expect("remove the temporary folder");

    let kinds: Vec<FileKind> = report.files.iter().map(|f| f.kind).collect();
    assert_eq!(kinds, [FileKind::Svg, FileKind::Theme]);
    assert_eq!(report.finding_count(), 0);
    let errors: Vec<PathBuf> = report
        .errors
        .iter()
        .map(|e| PathBuf::from(&e.path))
        .collect();
    assert_eq!(errors, [raster_path, missing]);
    assert!(
        report.errors[0]
            .message
            .starts_with("it isn't a PNG check can read"),
        "{}",
        report.errors[0].message
    );
    assert_eq!(report.exit_status(), 2);
}

#[test]
fn exit_status_is_0_1_or_2() {
    let mut report = Report {
        palette: "test".into(),
        files: Vec::new(),
        errors: Vec::new(),
    };
    assert_eq!(report.exit_status(), 0);
    report.files.push(FileReport {
        path: "a.conf".into(),
        kind: FileKind::Theme,
        findings: theme::check(&palette(), "#123456"),
        notes: Vec::new(),
    });
    assert_eq!(report.exit_status(), 1);
    report.errors.push(FileError {
        path: "b.png".into(),
        message: "m".into(),
        fix: "f".into(),
    });
    assert_eq!(report.exit_status(), 2);
}

#[test]
fn the_text_report_names_file_line_and_column() {
    let report = Report {
        palette: "test".into(),
        files: vec![FileReport {
            path: "a.conf".into(),
            kind: FileKind::Theme,
            findings: theme::check(&palette(), "x = #123456\n"),
            notes: vec!["a note".into()],
        }],
        errors: Vec::new(),
    };
    assert_eq!(
        report.to_string(),
        "a.conf:1:5: `#123456` isn't a colour in the `test` palette\n  \
         use one of the palette's colours; the closest is `night` (#14060B)\n\
         a.conf: note: a note\n\
         check: 1 finding(s) in 1 of 1 file(s), against the `test` palette\n"
    );
}
