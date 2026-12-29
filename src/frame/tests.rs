use super::*;
use crate::palette::Palette;

fn gildframe() -> Masthead<'static> {
    Masthead {
        name: "Gildframe",
        room: "the gallery",
        tagline: "One palette, hung in every room.",
        seed: None,
        size: Size::Masthead,
        motif: None,
    }
}

fn draw(text: &Masthead) -> String {
    masthead(&Palette::estate(), text).unwrap_or_else(|error| panic!("{error}"))
}

#[test]
fn the_same_input_draws_the_same_svg() {
    assert_eq!(draw(&gildframe()), draw(&gildframe()));
}

#[test]
fn the_seed_comes_from_the_name_unless_given() {
    let derived = draw(&gildframe());
    let explicit = draw(&Masthead {
        seed: Some(seed_for("Gildframe")),
        ..gildframe()
    });
    assert_eq!(derived, explicit);
    assert!(derived.contains(&format!("seed {}", seed_for("Gildframe"))));

    let other = draw(&Masthead {
        seed: Some(7),
        ..gildframe()
    });
    assert_ne!(derived, other, "another seed moves the petals");
}

#[test]
fn the_seed_derivation_is_fixed() {
    // FNV-1a's published test vectors; a change here moves every room's petals (the frame decision).
    assert_eq!(seed_for(""), 0xcbf2_9ce4_8422_2325);
    assert_eq!(seed_for("a"), 0xaf63_dc4c_8601_ec8c);
}

#[test]
fn the_generator_is_fixed() {
    // SplitMix64's first outputs from seed 0, as its reference implementation gives them.
    let mut random = SplitMix64(0);
    assert_eq!(random.next(), 0xe220_a839_7b1d_cdaf);
    assert_eq!(random.next(), 0x6e78_9e6a_a1b9_65f4);
}

#[test]
fn estate_mastheads_pass_check() {
    for seed in 0..50 {
        let svg = draw(&Masthead {
            seed: Some(seed),
            ..gildframe()
        });
        let (findings, notes) =
            check_svg(&Palette::estate(), &svg).unwrap_or_else(|(m, _)| panic!("{m}"));
        assert_eq!(findings, [], "seed {seed}:\n{svg}");
        assert_eq!(notes, Vec::<String>::new(), "seed {seed}");
    }
}

#[test]
fn petals_follow_the_rule_and_stay_in_open_sky() {
    for seed in 0..200 {
        let mut random = SplitMix64(seed);
        let count = 5 + random.below(2);
        let text_end = 70.0 + SERIF.width("Gildframe", 76.0, 2.0);
        let petals = place_petals(&MASTHEAD, &mut random, count, text_end);
        assert!((5..=6).contains(&petals.len()));
        for p in petals {
            assert!(
                p.x >= MARGIN && p.x <= MASTHEAD.moon_x - MASTHEAD.moon_r,
                "seed {seed}: {p:?}"
            );
            assert!(
                p.y >= MARGIN && p.y <= MASTHEAD.ground_top,
                "seed {seed}: {p:?}"
            );
            let in_text_block = p.x < text_end + 20.0 && p.y > 80.0;
            assert!(!in_text_block, "seed {seed}: a petal over the text: {p:?}");
        }
    }
}

#[test]
fn the_rule_runs_the_full_width_of_the_tagline() {
    let svg = draw(&gildframe());
    let width = SANS.width("One palette, hung in every room.", 19.0, 0.0);
    assert!(
        svg.contains(&format!(r#"x2="{}""#, num(74.0 + width))),
        "{svg}"
    );
}

#[test]
fn text_is_escaped_and_titled() {
    let svg = draw(&Masthead {
        name: "A&B",
        room: "the <hall>",
        tagline: "\"Quoted\" & 'single'",
        seed: Some(1),
        size: Size::Masthead,
        motif: None,
    });
    assert!(svg.contains("<title id=\"title\">A&amp;B, the &lt;hall&gt;</title>"));
    assert!(svg.contains("&quot;Quoted&quot; &amp; &apos;single&apos;"));
    roxmltree::Document::parse(&svg).expect("well-formed XML");
}

#[test]
fn text_that_reaches_the_moon_is_refused() {
    let error = masthead(
        &Palette::estate(),
        &Masthead {
            // About 1,000 px at 19 px Liberation Sans; 781 px fit before the moon.
            tagline: "A tagline far, far too long to fit between the start of the text block and the moon that rises on the right of the masthead",
            ..gildframe()
        },
    )
    .expect_err("too long");
    let Error::TooLong { over } = &error else {
        panic!("expected TooLong, got {error:?}");
    };
    assert_eq!(over.len(), 1);
    assert_eq!(over[0].0, "tagline");
    assert!(over[0].1 > 0.0);
    assert!(error.to_string().contains("shorten it"));
}

#[test]
fn empty_text_is_refused() {
    let error = masthead(
        &Palette::estate(),
        &Masthead {
            room: "  ",
            ..gildframe()
        },
    )
    .expect_err("empty room");
    assert_eq!(error, Error::Empty { what: "room" });
}

#[test]
fn a_palette_without_the_roles_is_refused_naming_them() {
    let palette = Palette::parse(
        "palette \"bare\" {\n    colour \"ink\" \"#000000\" role=\"ground title\"\n}\n",
        "bare.kdl",
    )
    .unwrap_or_else(|error| panic!("{error}"));
    let error = masthead(&palette, &gildframe()).expect_err("missing roles");
    assert_eq!(
        error,
        Error::MissingRoles {
            roles: vec![
                "sky-top",
                "sky-bottom",
                "moon",
                "room-title",
                "tagline",
                "petal",
                "accent"
            ]
        }
    );
}

#[test]
fn a_palette_whose_art_fails_check_is_refused() {
    // Every role present, but the tagline colour is too dark to read on the sky.
    let palette = Palette::parse(
        r##"palette "dim" {
    colour "night"  "#14060B" role="sky-top"
    colour "wine"   "#3D0716" role="sky-bottom"
    colour "ink"    "#0B0306" role="ground"
    colour "bone"   "#F6ECE4" role="moon title"
    colour "blush"  "#F4B6C2" role="room-title petal"
    colour "murk"   "#2A1018" role="tagline"
    colour "red"    "#C2185B" role="accent"
    rules {
        background "gradient" from="night" to="wine" direction="vertical"
        saturated only="red" use="small-accents"
        petals min=5 max=6
    }
}
"##,
        "dim.kdl",
    )
    .unwrap_or_else(|error| panic!("{error}"));
    let error = masthead(&palette, &gildframe()).expect_err("unreadable tagline");
    assert!(matches!(error, Error::FailsCheck { .. }), "{error:?}");
}

fn with_motif(motif: Motif, size: Size, seed: u64) -> Masthead<'static> {
    Masthead {
        seed: Some(seed),
        size,
        motif: Some(motif),
        ..gildframe()
    }
}

#[test]
fn every_motif_draws_the_same_svg_and_passes_check() {
    for motif in Motif::ALL {
        for size in [Size::Masthead, Size::Social] {
            assert_eq!(
                draw(&with_motif(motif, size, 3)),
                draw(&with_motif(motif, size, 3))
            );
            for seed in 0..50 {
                let svg = draw(&with_motif(motif, size, seed));
                let (findings, notes) =
                    check_svg(&Palette::estate(), &svg).unwrap_or_else(|(m, _)| panic!("{m}"));
                assert_eq!(findings, [], "{motif:?} {size:?} seed {seed}:\n{svg}");
                assert_eq!(
                    notes,
                    Vec::<String>::new(),
                    "{motif:?} {size:?} seed {seed}"
                );
            }
        }
    }
}

#[test]
fn every_motif_in_the_catalogue_can_be_named_on_the_command_line() {
    use clap::ValueEnum;
    let named: Vec<String> = crate::cli::MotifArg::value_variants()
        .iter()
        .filter_map(|arg| arg.to_possible_value())
        .map(|value| value.get_name().to_owned())
        .collect();
    let catalogue: Vec<&str> = Motif::ALL.iter().map(|motif| motif.name()).collect();
    assert_eq!(named, catalogue);
}

#[test]
fn a_motif_takes_the_moons_place_and_names_itself() {
    for motif in Motif::ALL {
        let svg = draw(&with_motif(motif, Size::Masthead, 1));
        let name = motif.name();
        assert!(
            !svg.contains(r#"<circle cx="1000" cy="150" r="105" fill="url(#moon)"/>"#),
            "{svg}"
        );
        assert!(svg.contains(&format!(r#"<g id="motif-{name}""#)), "{svg}");
        assert!(
            svg.contains(&format!(
                "with the `{name}` motif, the `estate` palette and seed 1"
            )),
            "{svg}"
        );
    }
}

#[test]
fn a_motifs_petals_are_among_the_rules_petals() {
    for motif in Motif::ALL {
        for seed in 0..100 {
            let svg = draw(&with_motif(motif, Size::Masthead, seed));
            let petals = svg.matches(r##"href="#petal""##).count();
            assert!(
                (5..=6).contains(&petals),
                "{motif:?} seed {seed}: {petals} petals"
            );
        }
    }
}

#[test]
fn a_motif_stays_in_the_moons_slot_on_the_ground() {
    for motif in Motif::ALL {
        for (size, layout) in [(Size::Masthead, &MASTHEAD), (Size::Social, &SOCIAL)] {
            let svg = draw(&with_motif(motif, size, 1));
            let tree = resvg::usvg::Tree::from_str(
                &svg,
                &resvg::usvg::Options::default(),
                &resvg::usvg::Resolvers::default(),
            )
            .unwrap_or_else(|error| panic!("{error}"));
            let id = format!("motif-{}", motif.name());
            let bounds = tree
                .node_by_id(&id)
                .unwrap_or_else(|| panic!("{motif:?} draws a {id} group"))
                .abs_stroke_bounding_box()
                .unwrap_or_else(|| panic!("{motif:?} draws something"));
            let (left, right) = (layout.moon_x - layout.moon_r, layout.moon_x + layout.moon_r);
            let at = format!("{motif:?} {size:?}: {bounds:?}");
            // Shapes are drawn to a tenth of a pixel, so allow that much.
            let slack = 0.5;
            assert!(f64::from(bounds.left()) >= left - slack, "{at}");
            assert!(f64::from(bounds.right()) <= right + slack, "{at}");
            assert!(f64::from(bounds.top()) >= MARGIN, "{at}");
            assert!(f64::from(bounds.bottom()) <= layout.height, "{at}");
            assert!(
                f64::from(bounds.bottom()) >= layout.ground_top - 1.0,
                "{at}: stands on the ground, within a pixel of it"
            );
        }
    }
}

#[test]
fn text_that_reaches_the_motif_is_refused() {
    let error = masthead(
        &Palette::estate(),
        &Masthead {
            tagline: "A tagline far, far too long to fit between the start of the text block and the motif that stands on the right of the masthead",
            ..with_motif(Motif::Gildframe, Size::Masthead, 1)
        },
    )
    .expect_err("too long");
    assert!(matches!(error, Error::TooLong { .. }), "{error:?}");
    assert!(error.to_string().contains("moon or motif"), "{error}");
}

fn gildframe_with_its_motif() -> Masthead<'static> {
    Masthead {
        motif: Some(Motif::Gildframe),
        ..gildframe()
    }
}

#[test]
fn the_art_is_drawn_in_layers_back_to_front() {
    let svg = draw(&gildframe_with_its_motif());
    let at = |needle: &str| {
        svg.find(needle)
            .unwrap_or_else(|| panic!("the SVG draws {needle}"))
    };
    let order = [
        at(r#"fill="url(#sky)""#),
        at(r#"opacity=".28""#),
        at(r#"opacity=".55""#),
        at(r#"<rect y="268""#),
        at(r#"<g id="motif-gildframe""#),
        at(r#"filter="url(#mist)""#),
        // The motif draws a petal of its own; the drifting ones come after the mist.
        svg.rfind(r##"<use href="#petal""##)
            .expect("drifting petals"),
        at(r#"filter="url(#grain)""#),
        at("<text"),
    ];
    assert!(order.is_sorted(), "{order:?}");
}

#[test]
fn the_layers_leave_every_rooms_petals_where_they_were() {
    // Gildframe's own petals before the layers were added (#28): hills and grain are drawn
    // after the petals, from the same generator.
    let before = [
        r##"<use href="#petal" transform="translate(1027.2 264) rotate(115) scale(1.2)"/>"##,
        r##"<use href="#petal" transform="translate(622 151.1) rotate(16.6) scale(1.2)" opacity="0.9"/>"##,
        r##"<use href="#petal" transform="translate(478 224.4) rotate(111.4) scale(1.6)"/>"##,
        r##"<use href="#petal" transform="translate(616.6 215.4) rotate(25.7) scale(1.2)"/>"##,
        r##"<use href="#petal" transform="translate(482.2 110.6) rotate(111.4) scale(1.4)"/>"##,
        r##"<use href="#petal" transform="translate(788 103.8) rotate(49.7) scale(1.5)" opacity="0.8"/>"##,
    ];
    let svg = draw(&gildframe_with_its_motif());
    let petals: Vec<&str> = svg
        .lines()
        .filter(|line| line.starts_with(r##"<use href="#petal""##))
        .collect();
    assert_eq!(petals, before);
}

#[test]
fn the_hills_mist_and_grain_follow_the_seed() {
    let layers = |seed| {
        let svg = draw(&Masthead {
            seed: Some(seed),
            ..gildframe()
        });
        svg.lines()
            .filter(|line| {
                line.contains(r#"opacity=".28""#)
                    || line.contains(r#"opacity=".55""#)
                    || line.contains("feTurbulence")
            })
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        layers(7).len(),
        4,
        "two hills, the mist's and the grain's noise"
    );
    assert_eq!(layers(7), layers(7));
    for (one, other) in layers(7).iter().zip(layers(8)) {
        assert_ne!(*one, other, "another seed moves each layer");
    }
}

#[test]
fn the_mist_stays_clear_of_the_text() {
    for size in [Size::Masthead, Size::Social] {
        let text = Masthead {
            size,
            ..gildframe()
        };
        let layout = size.layout();
        let measured = measure(layout, &text).unwrap_or_else(|error| panic!("{error}"));
        let svg = draw(&text);
        let mist = svg
            .lines()
            .find(|line| line.contains(r#"filter="url(#mist)""#))
            .expect("the mist is drawn");
        let x: f64 = mist
            .split(r#"<rect x=""#)
            .nth(1)
            .and_then(|rest| rest.split('"').next())
            .and_then(|x| x.parse().ok())
            .expect("the mist's x");
        assert!(
            x > measured.text_end(),
            "{size:?}: {x} at {}",
            measured.text_end()
        );
    }
}

#[test]
fn the_layers_take_their_colours_from_the_palettes_roles() {
    let svg = draw(&gildframe());
    let palette = Palette::estate();
    let role = |name: &str| colour(&palette, name).to_string();
    assert!(
        svg.contains(&format!(r#"<feFlood flood-color="{}"/>"#, role("tagline"))),
        "Mist"
    );
    assert!(
        svg.contains(&format!(r#"<feFlood flood-color="{}"/>"#, role("moon"))),
        "Bone grain"
    );
    assert!(
        svg.contains(&format!(r#"fill="{}" opacity=".28""#, role("ground"))),
        "Ink hills"
    );
}

#[test]
fn every_glow_is_blurred_in_the_accent_colour() {
    let accent = colour(&Palette::estate(), "accent").to_string();
    for motif in [
        Motif::Vixygrey,
        Motif::Wychhollow,
        Motif::Briarcrypt,
        Motif::HexwardMcp,
        Motif::Hallow,
        Motif::Muniment,
    ] {
        let svg = draw(&Masthead {
            motif: Some(motif),
            ..gildframe()
        });
        let glows: Vec<&str> = svg
            .lines()
            .filter(|line| line.contains(r#"filter="url(#glow)""#))
            .collect();
        assert!(!glows.is_empty(), "{motif:?} glows");
        assert!(
            glows.iter().all(|line| line.contains(&accent)),
            "{motif:?}: {glows:?}"
        );
        assert!(
            !svg.contains(r#"opacity=".18""#),
            "{motif:?} keeps a flat glow"
        );
    }
}

/// Rooms commit the PNG as `frame --png` draws it, and some refuse files over 1 MB in their
/// hooks (#112), so every motif's masthead and social preview stay under it.
#[test]
fn every_motifs_png_is_under_a_megabyte() {
    const LIMIT: usize = 1024 * 1024;
    for motif in Motif::ALL {
        for size in [Size::Masthead, Size::Social] {
            let bytes = png(
                &Palette::estate(),
                &Masthead {
                    motif: Some(motif),
                    size,
                    ..gildframe()
                },
            )
            .unwrap_or_else(|error| panic!("{error}"));
            assert!(
                bytes.len() < LIMIT,
                "{motif:?} at {size:?}: {} bytes",
                bytes.len()
            );
        }
    }
}
