<!-- markdownlint-disable MD033 MD041 -->
<!-- MD033 and MD041 are off: the masthead and title are centered with HTML, which Markdown can't do, so the file starts with a <div>, not a heading. -->
<div align="center">

<img src=".assets/gildframe-masthead.png" alt="Gildframe, the gallery: a masthead Gildframe drew itself, with an ornate empty portrait frame in pale line-work standing on dark ground in a deep sage-green night sky, a petal caught on its lower edge, more petals drifting, and the tagline: One palette, hung in every room." width="100%" />

# 🖼️ Gildframe

**One palette, hung in every room.**

*The gallery of the estate.*

</div>

---

The estate's gallery is lined with portraits, all in the same gilt frames, all painted in the same hand. You can tell at a glance they belong to one house.

Gildframe keeps that likeness across everything you make. You describe your palette **once**, in a single KDL file, with names, roles and rules. Gildframe paints it into every room: your terminal, your shell, your window manager, your TUIs, your game's theme and every repository's masthead. When something drifts, it notices.

> **Status: released.** `gildframe check`, `frame`, `render`, and `paint` for `json`, `css`, `kitty`, `starship` and `noctalia` work; more paint targets join as they are built, in the order tracked in [#29](https://github.com/vixygrey/gildframe/issues/29).
> Releases carry static Linux binaries; macOS binaries, Homebrew, and `cargo install gildframe` aren't published yet: see [Planting](#planting).
> This README is the sketch; the issues are the canvases.

## The palette

A palette is colours **with jobs**, plus the rules for using them.
This is the art half of the Estate palette, Sakura Grove, which Gildframe was built for; the full palette, with the interface colours themes need, is [`palettes/estate.kdl`](palettes/estate.kdl) ([estate-palette](docs/decisions/estate-palette.md)):

```kdl
palette "estate" {
    colour "shade"      "#1F2423" role="sky-top"
    colour "moss"       "#41504A" role="sky-bottom current-line"
    colour "ink"        "#161A19" role="silhouette ground"
    colour "leaf"       "#A8E88F" role="accent"
    colour "blossom"    "#FFC2EC" role="petal room-title blush"
    colour "bone"       "#F8F8F2" role="title moon foreground"
    colour "mist"       "#D5ECDC" role="tagline muted"

    rules {
        background "gradient" from="shade" to="moss" direction="vertical"
        saturated only="leaf" use="small-accents"
        petals min=5 max=6
    }
}
```

Bring your own: the file format is open and nothing about Estate is hard-coded.
[docs/palette.md](docs/palette.md) is the format's reference.

## The brushes

Each brush's options, rules and exit statuses are in [docs/commands.md](docs/commands.md); this section introduces them.

### `gildframe paint` — themes

Prints a target's file for the palette, and checks that a committed one hasn't drifted ([paint](docs/decisions/paint.md)):

```sh
gildframe paint json > theme/palette.json            # Hallow's palette
gildframe paint json --check theme/palette.json      # exit 1, saying what differs, if it has drifted
gildframe paint css > site/css/estate.css           # vixentec-site's tokens
gildframe paint kitty > kitty/estate.conf           # Hallow's kitty colours, for its include
gildframe paint starship                            # Hallow's Starship palette table
gildframe paint noctalia > Estate.json              # Hallow's desktop palette, for Noctalia
```

- **`json`** prints `{"name": ..., "colors": {key: "#rrggbb"}}` with every palette colour. Keys are colour names in snake_case, unless the palette's `paint "json"` block renames them; Estate's keeps Hallow's `bg`, `fg`, `muted` and `blush`.
- `--check` compares byte for byte, so a generated file is never hand-edited or reformatted: regenerate it instead.

More targets are planned, each in its own issue:

- **Web:** CSS custom properties, for vixentec-site
- **Terminal:** kitty
- **Shell:** zsh prompt colours
- **Desktop:** Hyprland
- **Browser:** Zen
- **Code:** a `ratatui` theme crate, so every Rust TUI on the estate wears the same colours
- **Game:** a Godot theme resource
- **Diagrams:** Mermaid and Excalidraw palettes, so Wyrdleaf's diagrams match the rest of the house

### `gildframe frame` — portraits

Paints a repository's placeholder masthead as SVG, from a few lines of input, to standard output:

```sh
gildframe frame --name Hedgewitch --room "the grounds" \
  --tagline "Tend what grows. Prune what's dead. Press what mattered." > .assets/hedgewitch-masthead.svg
```

The palette's rules are followed automatically: the night-sky gradient, leaf green only in small accents, five or six drifting petals. Never a flurry.
A placeholder draws the sky, a moon with its halo, the ground band, the petals and the text, and borrows no room's motif ([art](docs/decisions/art.md), [frame](docs/decisions/frame.md)).

- **The same input draws the same SVG.** The petals' seed comes from the name; `--seed N` tries another arrangement.
- **Every masthead passes `gildframe check`** against its palette, or isn't printed.
- **Text that would reach the moon or the outer 40 px is refused**, saying by how much; widths come from Liberation's metrics.
- The glyph isn't drawn: emoji are full-colour, off the palette, and look different on every system.
- **`--motif NAME`** draws a room's motif, named for its repository, standing on the ground on the right in place of the moon. Gildframe's own, `gildframe`, is the empty portrait frame in this README's masthead; each other room's joins in a pull request of its own ([motifs](docs/decisions/motifs.md)).
- **`--size social`** draws the social preview at 1280 × 640; the masthead, 1200 × 300, is the default.
- **`--png`** prints PNG instead, at the master guide's sizes (the masthead at 2400 × 600, the social banner at 1280 × 640), rendered with the bundled fonts. PNG is never written to a terminal.

```sh
gildframe frame --size social --png --name Hedgewitch --room "the grounds" \
  --tagline "Tend what grows. Prune what's dead. Press what mattered." > .assets/hedgewitch-social-preview.png
```

### `gildframe render` — any SVG to PNG

Renders an SVG to PNG on standard output, `--scale` times its own size, with the bundled Liberation fonts only, so the same SVG renders the same everywhere:

```sh
gildframe render --scale 2 .assets/masthead.svg > .assets/masthead.png
```

Text set in anything but Liberation Serif (regular or italic), Liberation Sans (regular), `serif` or `sans-serif`, bold text, and characters the faces don't have are refused, naming each problem, rather than quietly set in another font.
An SVG with `<image>` elements is refused too, so rendering never reads another file ([render](docs/decisions/render.md)).
The fonts and their licence are in [fonts/](fonts/).

### `gildframe check` — likeness

Inspects existing art and themes against the palette: off-palette colours, too many petals, the accent colour used as a fill, text that fails contrast.
Built to run in CI, and called by [Hedgewitch](https://github.com/vixygrey/hedgewitch) when it walks the grounds.

```sh
gildframe check .assets/masthead.svg ~/.config/kitty/theme.conf
gildframe check --palette my-palette.kdl --json art.svg
```

- **The palette** is Estate, built in, unless `--palette FILE` names another.
- **A `.svg` file is art**: every colour must be in the palette; petals marked with `id="petal"`, an id starting `petal-`, or `class="petal"` are counted against the `petals` rule; the saturated colour may fill only small accents, up to 1% of the canvas, and never text; and text must reach WCAG AA contrast on both ends of the background gradient.
- **A `.png`, `.jpg` or `.jpeg` file is raster art**, such as a rendered masthead, judged for colour only ([check](docs/decisions/check.md)): a colour within ΔE 8 of an art colour, or of a blend of two, is on-palette, so glows and fades pass; a new hue covering 1% of the image or more is a finding, at the pixel `(x, y)` where it first appears. Its petals, and where its saturated colour is used, are for a person to review.
- **Any other text file is a theme**: every `#RRGGBB` or `#RRGGBBAA` in it must be in the palette. Contrast isn't judged in themes, because a theme file doesn't say which colour sits on which.
- **Each finding** prints as `FILE:LINE:COLUMN: what`, then what to do. Notes say what couldn't be judged, and why.
- **`--json`** prints one report instead, described by [docs/check.schema.json](docs/check.schema.json).

Its limits are in [docs/commands.md](docs/commands.md#limits) and the [check](docs/decisions/check.md) decision: SVGs with CSS `<style>` sheets are refused, a path's size counts its curves' control points, and raster art is judged for colour, not shapes.

## Exit status

| Status | Meaning |
| :--- | :--- |
| 0 | The command did what was asked; for `check`, every file passes. |
| 1 | `check` found something: a finding in at least one file; or `paint --check` found the committed file has drifted. |
| 2 | A usage error, such as an unknown option, or no arguments at all, which prints the help; for `check`, also a file it couldn't check, or an invalid palette; for `frame`, also an invalid palette, a palette missing a role it needs, text that doesn't fit, or art that would fail `check`; for `render`, also SVG it can't read or render; for `frame --png` and `render`, standard output on a terminal; and for `paint`, two colours with the same key, or a file `--check` can't read. |

Each brush documents any other status it uses as it joins.

## Principles

- **One source of truth.** Nothing downstream holds its own copy of a hex code.
- **Output is plain files** you can commit, read and diff.
- **Rules, not just colours.** A palette without rules drifts.
- **Readable first.** Contrast is checked against WCAG, and `check` fails art that can't be read.

## Planting

Download the archive for your machine from the [latest release](https://github.com/vixygrey/gildframe/releases/latest): `gildframe-vX.Y.Z-x86_64-unknown-linux-musl.tar.gz` or `gildframe-vX.Y.Z-aarch64-unknown-linux-musl.tar.gz`, each a static binary that runs on any Linux.
Check it against the release's `SHA256SUMS` with `sha256sum --check --ignore-missing SHA256SUMS`, and its provenance with `gh attestation verify ARCHIVE --repo vixygrey/gildframe`, then put `gildframe` on your `PATH`.

macOS binaries, Homebrew, and `cargo install gildframe` aren't published yet. No curl-pipe-to-shell installer.

## Contributing

Start with [CONTRIBUTING.md](CONTRIBUTING.md).
[AGENTS.md](AGENTS.md) has the full rules and the checks, and the decision records in [docs/decisions/](docs/decisions/) say why Gildframe works the way it does.

## Part of the estate

Gildframe keeps the gallery. Elsewhere on the estate: [Hedgewitch](https://github.com/vixygrey/hedgewitch) 🌿 tends the grounds, and [Wyrdleaf](https://github.com/vixygrey/wyrdleaf) 📖 keeps the library.

## Licence

[MIT](LICENSE).
