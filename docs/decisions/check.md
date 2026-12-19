---
status: accepted
date: 2026-12-15
area: check
scope: repo
---

# Checking art and themes

`gildframe check` judges SVG, raster art, and themes against a palette, reading SVG itself and raster art by colour, over rendering with `usvg`.
It works anywhere with no setup, as CI and Hedgewitch need, and never depends on installed fonts.
The cost is that SVG with CSS `<style>` is refused, and raster art's shapes go to a person.

## Decision

[commands.md](../commands.md#gildframe-check) holds the rules: petals marked by `id` or `class`, the 1% saturated-colour box, WCAG AA text contrast, and raster pixels within ΔE 8 of an art colour or a blend of two.

## Options considered

- **Estate built in, SVG read by Gildframe (chosen):** no palette file needed in rooms, and no fonts.
- **Always require `--palette`:** rooms keep no palette file.
- **`usvg`:** text depends on installed fonts, and many more dependencies.

## Consequences

New dependencies: `roxmltree`, `svgtypes`, `serde`, `serde_json`, `png` and `zune-jpeg`.
Decoding untrusted images is bounded at 50 million pixels.

## History

- 2026-12-15: decided as ADR-0004; [its last text](https://github.com/vixygrey/gildframe/blob/d159d967ef89a7b0ccbdd8e25794cea30ff10f5c/docs/decisions/0004-check.md).
- 2026-12-15: decided as ADR-0009, replacing ADR-0004's refusal of raster art; [its last text](https://github.com/vixygrey/gildframe/blob/d159d967ef89a7b0ccbdd8e25794cea30ff10f5c/docs/decisions/0009-raster-check.md).
- 2026-12-19: moved from ADR-0004 and ADR-0009 to this topic file, with its reference detail in [commands.md](../commands.md) and [palette.md](../palette.md).
