use super::*;
use crate::check::RasterFormat;
use crate::palette::Palette;

fn gildframe() -> Masthead<'static> {
    Masthead {
        name: "Gildframe",
        room: "the gallery",
        tagline: "One palette, hung in every room.",
        seed: None,
        size: Size::Masthead,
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

/// Gildframe's placeholder masthead with its text taken out: art with an empty text area.
fn art_only_png(scale: f32) -> Vec<u8> {
    let svg = draw(&gildframe());
    let art: String = svg
        .lines()
        .filter(|line| !line.starts_with("<text ") && !line.starts_with("<line "))
        .map(|line| format!("{line}\n"))
        .collect();
    crate::render::png(&art, scale).unwrap_or_else(|e| panic!("{e}"))
}

fn pixels(png: &[u8]) -> resvg::tiny_skia::Pixmap {
    resvg::tiny_skia::Pixmap::decode_png(png).expect("a PNG")
}

#[test]
fn text_over_the_placeholders_own_art_is_the_placeholder() {
    let over = over_art(
        &Palette::estate(),
        &gildframe(),
        &art_only_png(2.0),
        RasterFormat::Png,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let placeholder = png(&Palette::estate(), &gildframe()).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(pixels(&over).data(), pixels(&placeholder).data());
}

#[test]
fn art_of_the_right_shape_is_scaled_to_the_size() {
    // 1200 by 300 art, the size's shape at half the pixels.
    let over = over_art(
        &Palette::estate(),
        &gildframe(),
        &art_only_png(1.0),
        RasterFormat::Png,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let image = pixels(&over);
    assert_eq!((image.width(), image.height()), (2400, 600));
}

#[test]
fn jpeg_art_is_read() {
    let art = include_bytes!("../../tests/fixtures/art-night-4x1.jpg");
    let over = over_art(&Palette::estate(), &gildframe(), art, RasterFormat::Jpeg)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!((pixels(&over).width(), pixels(&over).height()), (2400, 600));
}

#[test]
fn art_of_another_shape_is_refused() {
    let social = Masthead {
        size: Size::Social,
        ..gildframe()
    };
    let error = over_art(
        &Palette::estate(),
        &social,
        &art_only_png(1.0),
        RasterFormat::Png,
    )
    .expect_err("4:1 art for a 2:1 banner");
    assert_eq!(
        error,
        Error::ArtShape {
            width: 1200,
            height: 300,
            needed: (1280, 640)
        }
    );
    assert!(
        error
            .to_string()
            .contains("4.00:1 shape, and this size needs 2.00:1")
    );
}

/// A PNG of one colour, `width` by `height`, with `alpha`.
fn flat(width: u32, height: u32, [r, g, b]: [u8; 3], alpha: u8) -> Vec<u8> {
    let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height).expect("a pixmap");
    pixmap.fill(resvg::tiny_skia::Color::from_rgba8(r, g, b, alpha));
    pixmap.encode_png().expect("a PNG")
}

#[test]
fn text_that_cant_be_read_on_the_art_is_refused_naming_each_line() {
    // Bone art: Bone, Blossom and Mist text all vanish into it.
    let error = over_art(
        &Palette::estate(),
        &gildframe(),
        &flat(400, 100, [0xF6, 0xEC, 0xE4], 255),
        RasterFormat::Png,
    )
    .expect_err("unreadable");
    let Error::Unreadable { lines } = &error else {
        panic!("expected Unreadable, got {error:?}");
    };
    let named: Vec<&str> = lines.iter().map(|(what, _, _)| *what).collect();
    assert_eq!(named, ["name", "room", "tagline"]);
    let (_, name_ratio, name_needs) = lines[0];
    assert!((name_ratio - 1.0).abs() < 1e-9, "Bone on Bone is 1:1");
    assert!((name_needs - 3.0).abs() < 1e-9, "the name is large text");
    assert!(
        (lines[2].2 - 4.5).abs() < 1e-9,
        "the masthead tagline is normal text"
    );
}

#[test]
fn transparent_art_is_refused() {
    let error = over_art(
        &Palette::estate(),
        &gildframe(),
        &flat(400, 100, [0x14, 0x06, 0x0B], 200),
        RasterFormat::Png,
    )
    .expect_err("transparent");
    assert_eq!(error, Error::ArtTransparent);
}

#[test]
fn text_over_art_needs_only_the_text_roles() {
    let palette = Palette::parse(
        "palette \"bare\" {\n    colour \"bone\" \"#F6ECE4\" role=\"title\"\n}\n",
        "bare.kdl",
    )
    .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        over_art(
            &palette,
            &gildframe(),
            &art_only_png(1.0),
            RasterFormat::Png
        ),
        Err(Error::MissingRoles {
            roles: vec!["room-title", "tagline", "accent"]
        })
    );
}
