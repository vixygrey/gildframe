use super::*;

const ROOM_GUIDE: &str = "\
# Gildframe brand guide

## Identity

| | |
| --- | --- |
| **Name** | Gildframe |
| **Room** | *the gallery* |
| **Glyph** | 🖼️ |

**Motif.** An ornate, empty portrait frame in Bone line-work,
with a petal caught on its lower edge.

**Why.** Because.
";

const MASTER_GUIDE: &str = "\
# Master

## Layout

### Masthead and social preview

- Text block on the left; motif on the right, with the moon behind the manor's tallest spire.
- Keep the name and motif clear of the outer 40 px.

### Avatar

- Square, centred.

### All pieces

- One motif per repo. Don't borrow another room's motif.

## Voice

- Dry.

## Don't

- Add new colors, gradients or drop shadows.
- Put emoji inside artwork text. Draw a petal instead.
";

fn room() -> Room {
    read_room(ROOM_GUIDE, "BRAND.md").unwrap_or_else(|e| panic!("{e}"))
}

fn guide() -> Guide {
    read_guide(MASTER_GUIDE, "master.md").unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn the_room_comes_from_its_brand_guide() {
    assert_eq!(
        room(),
        Room {
            name: "Gildframe".into(),
            room: "the gallery".into(),
            motif: "An ornate, empty portrait frame in Bone line-work, with a petal caught on its lower edge.".into(),
        }
    );
}

#[test]
fn the_guide_is_quoted_as_written_without_the_avatar() {
    let guide = guide();
    assert!(guide.layout.starts_with("- Text block on the left"));
    assert!(guide.layout.ends_with("outer 40 px."));
    assert!(
        !guide.layout.contains("Square"),
        "the avatar part isn't quoted"
    );
    assert_eq!(
        guide.all_pieces,
        "- One motif per repo. Don't borrow another room's motif."
    );
    assert!(guide.donts.contains("Draw a petal instead."));
    assert!(!guide.donts.contains("Dry."));
}

#[test]
fn a_brand_guide_missing_a_field_is_refused_naming_it() {
    let error = read_room(&ROOM_GUIDE.replace("**Motif.**", "**Theme.**"), "BRAND.md")
        .expect_err("no motif");
    assert_eq!(
        error,
        Error::Brand {
            origin: "BRAND.md".into(),
            missing: "**Motif.** paragraph"
        }
    );
    assert!(read_room(&ROOM_GUIDE.replace("**Room**", "**Rm**"), "BRAND.md").is_err());
}

#[test]
fn a_master_guide_missing_a_section_is_refused_naming_it() {
    for (from, to, missing) in [
        ("## Don't", "## Never", "`## Don't` section"),
        ("## Layout", "## Shape", "`## Layout` section"),
        (
            "### All pieces",
            "### Every piece",
            "`### All pieces` part in its Layout section",
        ),
        (
            "### Masthead and social preview",
            "### Banners",
            "`### Masthead and social preview` part in its Layout section",
        ),
    ] {
        let error = read_guide(&MASTER_GUIDE.replace(from, to), "master.md").expect_err(from);
        assert_eq!(
            error,
            Error::Guide {
                origin: "master.md".into(),
                missing
            }
        );
    }
}

#[test]
fn the_prompt_carries_the_room_the_palette_and_the_guide() {
    let text = prompt(
        &Palette::estate(),
        &room(),
        &guide(),
        Size::Masthead,
        &reference(None, Size::Masthead),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    for expected in [
        "Paint the masthead art for Gildframe, \"the gallery\"",
        "exactly 2400 x 600 px",
        "Leave the text area empty",
        "The motif, this room's own: An ornate, empty portrait frame",
        "Attach the profile's art, vixygrey/vixygrey's .assets/vixygrey-masthead.jpeg, as a style reference",
        "- nightshade #14060B: sky-top",
        "- crimson #C2185B: accent",
        "- blossom #F4B6C2: petal",
        "gradient from nightshade (#14060B) at the top to wine (#3D0716) at the bottom",
        "crimson (#C2185B) is the only saturated colour",
        "Draw 5 to 6 loose petals in blossom (#F4B6C2), never more.",
        "Where it names the manor or the blossom branch, those belong to the profile",
        "with the moon behind the manor's tallest spire",
        "Draw a petal instead.",
    ] {
        assert!(text.contains(expected), "missing {expected:?} in:\n{text}");
    }
    assert!(!text.contains("🖼"), "the glyph isn't in the prompt");
    assert!(
        !text.contains("#7FC4C0"),
        "interface colours aren't in the prompt"
    );
}

#[test]
fn the_social_prompt_is_at_the_social_size() {
    let text = prompt(
        &Palette::estate(),
        &room(),
        &guide(),
        Size::Social,
        "ref.png",
    )
    .unwrap_or_else(|e| panic!("{e}"));
    assert!(text.contains("Paint the social preview art"));
    assert!(text.contains("exactly 1280 x 640 px"));
}

#[test]
fn the_reference_is_the_given_file_or_the_profiles_art() {
    assert_eq!(
        reference(Some(Path::new("art/style.png")), Size::Masthead),
        "art/style.png"
    );
    assert_eq!(
        reference(None, Size::Masthead),
        "the profile's art, vixygrey/vixygrey's .assets/vixygrey-masthead.jpeg,"
    );
    assert_eq!(
        reference(None, Size::Social),
        "the profile's art, vixygrey/vixygrey's .assets/vixygrey-social-preview.png,"
    );
}

#[test]
fn a_palette_without_the_art_roles_is_refused_naming_them() {
    let palette = Palette::parse(
        "palette \"bare\" {\n    colour \"ink\" \"#000000\" role=\"ground silhouette moon\"\n}\n",
        "bare.kdl",
    )
    .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        prompt(&palette, &room(), &guide(), Size::Masthead, "r"),
        Err(Error::MissingRoles {
            roles: vec!["sky-top", "sky-bottom", "accent", "petal"]
        })
    );
}

#[test]
fn the_real_guides_parse() {
    let room = read_room(include_str!("../../.assets/BRAND.md"), ".assets/BRAND.md")
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        (room.name.as_str(), room.room.as_str()),
        ("Gildframe", "the gallery")
    );
}
