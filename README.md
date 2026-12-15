<!-- markdownlint-disable MD033 MD041 -->
<!-- MD033 and MD041 are off: the masthead and title are centered with HTML, which Markdown can't do, so the file starts with a <div>, not a heading. -->
<div align="center">

<!-- masthead: Gildframe's first self-portrait, once it can paint one -->
<!-- <img src=".assets/masthead.svg" alt="Gildframe — the gallery" width="100%" /> -->

# 🖼️ Gildframe

**One palette, hung in every room.**

*The gallery of the estate.*

</div>

---

The estate's gallery is lined with portraits, all in the same gilt frames, all painted in the same hand. You can tell at a glance they belong to one house.

Gildframe keeps that likeness across everything you make. You describe your palette **once**, in a single KDL file, with names, roles and rules. Gildframe paints it into every room: your terminal, your shell, your window manager, your TUIs, your game's theme and every repository's masthead. When something drifts, it notices.

> **Status: seedling.**
> Only `gildframe --help` and `gildframe --version` run so far; each brush (command) joins as it is built, in the order tracked in [#29](https://github.com/vixygrey/gildframe/issues/29).
> This README is the sketch; the issues are the canvases.

## The palette

A palette is colours **with jobs**, plus the rules for using them.
This is the art half of the Estate palette, which Gildframe was built for; the full palette, with the interface colours themes need, is [`palettes/estate.kdl`](palettes/estate.kdl) ([ADR-0002](docs/decisions/0002-one-estate-palette.md)):

```kdl
palette "estate" {
    colour "nightshade" "#14060B" role="sky-top background"
    colour "wine"       "#3D0716" role="sky-bottom"
    colour "ink"        "#0B0306" role="silhouette ground"
    colour "crimson"    "#C2185B" role="accent"
    colour "blossom"    "#F4B6C2" role="petal room-title blush"
    colour "bone"       "#F6ECE4" role="title moon foreground"
    colour "mist"       "#D9C3C8" role="tagline muted"

    rules {
        background "gradient" from="nightshade" to="wine" direction="vertical"
        saturated only="crimson" use="small-accents"
        petals min=5 max=6
    }
}
```

Bring your own: the file format is open and nothing about Estate is hard-coded.
[docs/palette.md](docs/palette.md) is the format's reference.

## The three brushes

### `gildframe paint` — themes

Generates theme files for each target you enable:

- **Terminal:** kitty
- **Shell:** zsh prompt colours
- **Desktop:** Hyprland
- **Browser:** Zen
- **Code:** a `ratatui` theme crate, so every Rust TUI on the estate wears the same colours
- **Game:** a Godot theme resource
- **Diagrams:** Mermaid and Excalidraw palettes, so Wyrdleaf's diagrams match the rest of the house

### `gildframe frame` — portraits

Paints a repository's masthead and social banner as SVG (and PNG for sites that need one), from a few lines of input:

```sh
gildframe frame --name Hedgewitch --room "the grounds" \
  --glyph 🌿 --tagline "Tend what grows. Prune what's dead. Press what mattered."
```

The palette's rules are followed automatically: the night-sky gradient, crimson only in small accents, five or six drifting petals. Never a flurry.

### `gildframe check` — likeness

Inspects existing art and themes against the palette: off-palette colours, too many petals, crimson used as a fill, text that fails contrast. Built to run in CI, and called by [Hedgewitch](https://github.com/vixygrey/hedgewitch) when it walks the grounds.

## Exit status

| Status | Meaning |
| :--- | :--- |
| 0 | The command did what was asked. |
| 2 | A usage error, such as an unknown option, or no arguments at all, which prints the help. |

Each brush documents any other status it uses as it joins.

## Principles

- **One source of truth.** Nothing downstream holds its own copy of a hex code.
- **Output is plain files** you can commit, read and diff.
- **Rules, not just colours.** A palette without rules drifts.
- **Readable first.** Contrast is checked against WCAG, and `check` fails art that can't be read.

## Planting

Not yet published. When it is: macOS (Apple silicon) and static Linux (x86-64, arm64) binaries, Homebrew, and `cargo install gildframe`. No curl-pipe-to-shell installer.

## Contributing

Start with [CONTRIBUTING.md](CONTRIBUTING.md).
[AGENTS.md](AGENTS.md) has the full rules and the checks, and the decision records in [docs/decisions/](docs/decisions/) say why Gildframe works the way it does.

## Part of the estate

Gildframe keeps the gallery. Elsewhere on the estate: [Hedgewitch](https://github.com/vixygrey/hedgewitch) 🌿 tends the grounds, and [Wyrdleaf](https://github.com/vixygrey/wyrdleaf) 📖 keeps the library.

## Licence

[MIT](LICENSE).
