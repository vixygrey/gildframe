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
