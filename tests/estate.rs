//! `palettes/estate.kdl` is the Estate palette (docs/decisions/estate-palette.md): it parses,
//! it holds exactly the colours docs/palette.md's table lists, and the README's example is its
//! art half, unchanged.

use std::collections::BTreeMap;

use gildframe::palette::{Direction, Palette, Petals, SaturatedUse};

const ESTATE: &str = include_str!("../palettes/estate.kdl");

fn estate() -> Palette {
    Palette::parse(ESTATE, "palettes/estate.kdl").unwrap_or_else(|error| panic!("{error}"))
}

/// Name to `#RRGGBB` for every colour row of docs/palette.md's Estate table:
/// `| name | `#RRGGBB` | roles |`.
fn listed_colours() -> BTreeMap<String, String> {
    include_str!("../docs/palette.md")
        .lines()
        .filter_map(|line| {
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            let hex = cells.get(2)?.strip_prefix("`#")?.strip_suffix('`')?;
            Some((cells[1].to_owned(), format!("#{hex}")))
        })
        .collect()
}

#[test]
fn estate_parses() {
    assert_eq!(estate().name().as_str(), "estate");
}

#[test]
fn estate_holds_exactly_the_colours_the_reference_lists() {
    let file: BTreeMap<String, String> = estate()
        .colours()
        .iter()
        .map(|colour| (colour.name().to_string(), colour.value().to_string()))
        .collect();
    let listed = listed_colours();
    assert_eq!(listed.len(), 27, "docs/palette.md lists 27 colours");
    assert_eq!(file, listed);
}

#[test]
fn estate_carries_the_master_guide_rules() {
    let palette = estate();
    let rules = palette.rules();
    let background = rules.background.as_ref().expect("a background rule");
    assert_eq!(
        (
            background.from.as_str(),
            background.to.as_str(),
            background.direction
        ),
        ("nightshade", "wine", Direction::Vertical)
    );
    let saturated = rules.saturated.as_ref().expect("a saturated rule");
    assert_eq!(
        (saturated.only.as_str(), saturated.use_),
        ("crimson", SaturatedUse::SmallAccents)
    );
    assert_eq!(rules.petals, Some(Petals { min: 5, max: 6 }));
}

#[test]
fn the_readme_example_is_the_art_half_of_estate_unchanged() {
    let readme = include_str!("../README.md");
    let start = readme
        .find("```kdl\n")
        .expect("the README has a KDL example")
        + "```kdl\n".len();
    let end = start + readme[start..].find("```").expect("the example ends");
    let example =
        Palette::parse(&readme[start..end], "README.md").unwrap_or_else(|error| panic!("{error}"));
    let estate = estate();

    assert_eq!(example.colours().len(), 7, "the art half has seven colours");
    for colour in example.colours() {
        let full = estate
            .colour(colour.name().as_str())
            .unwrap_or_else(|| panic!("estate.kdl has no `{}`", colour.name()));
        assert_eq!(
            colour,
            full,
            "the README's `{}` differs from estate.kdl's",
            colour.name()
        );
    }
    assert_eq!(example.rules(), estate.rules());
}
