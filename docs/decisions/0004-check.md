# ADR-0004: `gildframe check` judges SVG art and theme files against a palette, Estate by default

**Status:** Accepted; its refusal of raster art is superseded by [ADR-0009](0009-raster-check.md)
**Date:** 2026-12-15, in UTC
**Refs:** [#10](https://github.com/vixygrey/gildframe/issues/10), [ADR-0002](0002-one-estate-palette.md), [ADR-0003](0003-palette-format.md)

## Context

`check` is the brush (command) that notices drift: an off-palette colour in a theme, a masthead with too many petals, Crimson poured over a large shape, text that can't be read.
It runs in CI, and [Hedgewitch](https://github.com/vixygrey/hedgewitch) calls it when it walks the estate.

Four forces shape it.

- **Where the palette comes from.** Under ADR-0002, rooms commit only Gildframe's generated files, not a copy of `estate.kdl`, so a room checked by Hedgewitch has no palette file of its own.
- **Reading SVG.** Full SVG means CSS, inheritance, `<use>` references and transforms. A complete renderer (`usvg`) handles all of it, but turns text into outlines only when fonts are installed, so text colour and contrast would depend on the machine.
- **Contrast needs a pair.** A theme file lists colours, not which one sits on which, so contrast can't be judged from it alone. Art says it directly: text sits on the background.
- **The art rules need conventions.** "Five or six petals" needs a way to tell a petal from any other shape, and "Crimson only in small accents" needs a size: the master guide's lit windows, sigil and eye are Crimson fills.

## Decision

### Command

`gildframe check [--palette FILE] [--json] FILE...`

- **The palette** is Estate, compiled into the binary from `palettes/estate.kdl`, unless `--palette FILE` names another. The report names the palette it used.
- **Each file is judged by its kind.** A `.svg` file is art; any other UTF-8 text file is a theme. A file that isn't UTF-8 text, such as PNG art, is refused; raster art is #26's.
- **Exit status:** 0 when every file passes; 1 when there are findings; 2 for a usage error, a file that can't be read or checked, or an invalid palette.
- **Output** is plain text by default: each finding as `FILE:LINE:COLUMN: what`, then what to do next, as palette errors read (ADR-0003). `--json` prints one JSON report instead, described by `docs/check.schema.json`, which the tests validate against.

### Themes

Every `#RRGGBB` or `#RRGGBBAA` in a theme file must be a palette colour; alpha is ignored when comparing.
Colours written any other way (`rgb()`, named colours, bare hex) aren't seen, and contrast isn't judged: a theme file doesn't say which colour sits on which.
Theme contrast comes with the paint targets, which know their pairs.

### Art

SVG is read with `roxmltree` and `svgtypes`, and Gildframe resolves paint itself: presentation attributes, the `style` attribute, inheritance from ancestors, and `<use>` references (`href` or `xlink:href`), with their transforms.
An SVG with a CSS `<style>` element is refused as uncheckable, so nothing is half-checked.
Everything inside `<defs>` counts only where a `<use>` draws it.

- **Colours.** Every colour in `fill`, `stroke`, `stop-color`, `flood-color`, `lighting-color` and `color`, in any form SVG allows, must be a palette colour. `none`, `currentColor`, `inherit` and `url(...)` references are skipped; the gradients they reference are checked through their stops.
- **Petals.** A petal is an element whose `id` is `petal` or starts with `petal-`, or whose `class` includes `petal`, drawn outside `<defs>`, or a `<use>` of one. With the palette's `petals` rule, the count must be between its `min` and `max`.
- **The saturated colour.** With the palette's `saturated` rule, its colour is a break as the fill of text, or as the fill of a shape whose bounding box, after transforms, covers more than 1% of the canvas (the `viewBox`, or `width` by `height`). As a stroke, and as the fill of smaller shapes, it is fine.
  A path's box is taken from its points, including curve control points, so it can be larger than the drawn curve: a check that errs toward flagging.
- **Contrast.** With the palette's `background` rule, every `<text>`'s fill is measured against both of the gradient's colours, and the lower ratio must meet WCAG AA: 4.5:1, or 3:1 for large text (at least 24 px, or 18.66 px at weight 700 or bolder). A size in units other than `px` counts as normal text, the stricter case. Without a `background` rule, contrast isn't judged, and the report says so.

Every SVG given to `check` is judged as art under these rules; icons such as favicons aren't art, and aren't passed to it.

## Consequences

- `check` works anywhere with no setup, which is what Hedgewitch and CI need, and any other palette is one flag away.
- Estate changes reach `check` through a Gildframe release; a room pinned to an old release checks against the old palette.
- Text colour and contrast don't depend on installed fonts, because text is never rendered.
- Art that uses CSS stylesheets can't be checked until a later record adds it; the refusal says why.
- The saturated-colour box is approximate for curves, and only errs toward flagging; a false flag is fixed by making the shape smaller or by not using Crimson there.
- Other saturated colours in art, and the background gradient itself, aren't judged yet; a later record can add them.
- Petals must be marked to be counted. Gildframe's own `frame` (#8) marks them, and vixentec-site's masthead already uses `<use href="#petal">`.
- New dependencies: `roxmltree` and `svgtypes` (both MIT or Apache-2.0), and `serde` and `serde_json` for `--json`. `jsonschema` is used only by the tests.

## Alternatives considered

- **Always require `--palette`:** nothing is special about Estate, but every caller, Hedgewitch included, would have to find a palette file that rooms don't keep.
- **`usvg` for reading SVG:** handles all of SVG, CSS included, and computes exact bounds, but its text handling depends on installed fonts, and it brings many more dependencies.
- **Contrast for every palette role pair:** flags pairs no theme uses, such as a comment colour on a selection colour.
- **No saturated-colour fills at all:** simpler, but the estate's own lit windows, sigil and eye would fail.
- **Count petals by shape or colour:** needs no marking, but can't tell a petal from any other Blossom shape.
