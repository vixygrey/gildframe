---
status: accepted
area: frame
scope: repo
---

# Framing mastheads and banners

`gildframe frame` draws a room's masthead or banner in code, as SVG or PNG rendered from it, over a per-room motif file.
Every room gets on-palette, checked art from three flags, with the same text in every room.
The cost is plainer art than a painter's, and strict refusals of text that doesn't fit.

## Decision

[commands.md](../commands.md#gildframe-frame) holds the layout, roles, seed, text metrics, sizes, and contrast rules.
Output goes to standard output, PNG never to a terminal, and nothing that fails `check` is printed.

## Options considered

- **One command for placeholder and banner (chosen):** one layout to keep in step.
- **A `--motif` SVG:** every room would draw its own silhouette.
- **The glyph beside the name:** off-palette colour.

## Consequences

Changing the seed's generator or derivation moves every room's petals, hills and grain, so it changes this record.

## History

- 2026-12-15: first recorded, from [ADR-0006](https://github.com/vixygrey/gildframe/blob/d159d967ef89a7b0ccbdd8e25794cea30ff10f5c/docs/decisions/0006-placeholder-masthead.md) (#8).
- 2026-12-15: decided as ADR-0007 (`--size` and `--png`); [its last text](https://github.com/vixygrey/gildframe/blob/d159d967ef89a7b0ccbdd8e25794cea30ff10f5c/docs/decisions/0007-banner-and-png.md).
- 2026-12-15: decided as ADR-0010; [its last text](https://github.com/vixygrey/gildframe/blob/d159d967ef89a7b0ccbdd8e25794cea30ff10f5c/docs/decisions/0010-text-over-art.md).
- 2026-12-19: moved from ADR-0006, ADR-0007 and ADR-0010 to this topic file, with its reference detail in [commands.md](../commands.md) and [palette.md](../palette.md).
- 2026-12-28: `--art` is removed, because every room's art is code-drawn, as [art](art.md) records (#74); [the old text](https://github.com/vixygrey/gildframe/blob/b8b738220405f998082e776ce9245f0f2e3a2dc9/docs/decisions/frame.md).
- 2026-12-28: the seed places the hills and grain too, drawn after the petals so no room's petals move (#28); [the old text](https://github.com/vixygrey/gildframe/blob/a0a39de1dfd74e8b2ef5647aed2d4577abf84b23/docs/decisions/frame.md).
