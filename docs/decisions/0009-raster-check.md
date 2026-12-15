# ADR-0009: `check` judges raster art's colours against the art roles, with blends allowed

**Status:** Accepted
**Date:** 2026-12-15, in UTC
**Refs:** [#26](https://github.com/vixygrey/gildframe/issues/26), supersedes [ADR-0004](0004-check.md)'s refusal of raster art, [ADR-0005](0005-image-model-art.md)

## Context

[ADR-0004](0004-check.md) has `check` refuse a file that isn't UTF-8 text, such as PNG art, until raster art could be judged.
[ADR-0005](0005-image-model-art.md) makes a room's art an image-model painting, so most finished art is PNG or JPEG, and `check` must judge it before #25 sets text over it.

A painting's pixels are rarely exactly a palette colour.
Glows, mist, antialiased edges and fades blend one colour into the next, and an image model adds its own grain.
A painting that uses only the palette is still full of in-between colours; one that drifts has a new hue that no blend of palette colours makes.
Only colour can be judged: a raster image doesn't say which shapes are petals or where the saturated colour is used.

## Decision

- **`check` reads `.png`, `.jpg` and `.jpeg` files as raster art**, by extension, decoded with `png` and `zune-jpeg`. Every other file is judged as before (ADR-0004). An image over 50 million pixels is refused, so a crafted file can't exhaust memory.
- **The palette for raster art is its art roles**: `sky-top`, `sky-bottom`, `silhouette`, `ground`, `moon`, `accent` and `petal`, the colours `brief` asks a model for (ADR-0008). Interface colours, such as cyan or mint, aren't art colours. A palette with none of those roles can't judge raster art, and says so.
- **A pixel is on-palette** when it is within ΔE 8 (CIEDE2000) of an art colour, or of any blend between two art colours mixed in sRGB, as painting and alpha compositing mix them. Pixels at least half transparent aren't judged.
- **Off-palette pixels are grouped** by colour, each group gathering colours within ΔE 8 of its most common one. A group covering at least 1% of the judged pixels is a finding, giving its most common colour, its share of the image, the nearest art colour and how far it is from it, at the first pixel of that colour.
- **What raster can't show is a note on every raster file**: the petal count and where the saturated colour is used are for a person to review.
- **Findings carry a position of either kind**: `line` and `column` in text files, `x` and `y` (pixels from the top left, counting from 0) in raster art. `docs/check.schema.json` describes both, and the text output prints `FILE (x, y):` for raster findings.
- ADR-0004's other decisions stand.

## Consequences

- Image-model art can be checked in CI and by Hedgewitch, like SVG and themes.
- A new hue covering 1% of a painting is caught; smaller touches, and colours within ΔE 8 of a palette colour or blend, pass. ΔE 8 is clearly visible side by side, so drift smaller than that isn't flagged.
- Allowing blends means a painting can use any mix of two art colours, including ones the palette doesn't name; that is how gradients and glows work, and the guide's "no new colours" means new hues, not fades.
- Judging is per colour, not per shape, so a small off-palette shape below 1% passes, and an on-palette colour in the wrong place (Crimson as a large fill) isn't caught in raster art; the note says a person reviews that.
- Decoding untrusted images is a new surface; the pixel limit bounds memory, and both decoders are pure Rust.
- The JSON shape of a finding changes: text findings are unchanged, and raster findings carry `x` and `y` instead. Nothing reads `--json` yet besides the tests, which validate both shapes.

## Alternatives considered

- **Near a palette colour only, no blends:** stricter, but every gradient and fade in a painting would be flagged.
- **ΔE 4:** catches smaller drift, but painterly grain and compression noise would be flagged on busy art.
- **All 27 palette colours:** the same set SVG `check` uses, but with blends between 27 colours almost any colour passes, so drift would rarely be caught.
- **Count every off-palette pixel:** no grouping, but noise and antialiasing on any painting would produce findings.
- **0.25% coverage:** catches smaller patches, with more noise findings on busy art.
