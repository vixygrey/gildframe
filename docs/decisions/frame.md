---
status: accepted
date: 2026-12-15
area: frame
scope: repo
---

# Framing mastheads and banners

`gildframe frame` draws a room's masthead or banner: a code-drawn placeholder borrowing no motif, or the room's text over its image-model art, over a per-room motif file.
Every room gets on-palette, checked art from three flags, with the same text in every room.
The cost is plainer placeholders and strict refusals of art with the wrong shape or unreadable text.

## Decision

[commands.md](../commands.md#gildframe-frame) holds the layout, roles, seed, text metrics, sizes, and contrast rules.
Output goes to standard output, PNG never to a terminal, and nothing that fails `check` is printed.

## Options considered

- **One command for placeholder, banner, and art (chosen):** one layout to keep in step.
- **A `--motif` SVG:** every room would draw its own silhouette.
- **The glyph beside the name:** off-palette colour.

## Consequences

Changing the seed's generator or derivation moves every room's petals, so it changes this record.

## History

- 2026-12-15: decided as ADR-0006; [its last text](https://github.com/vixygrey/gildframe/blob/d159d967ef89a7b0ccbdd8e25794cea30ff10f5c/docs/decisions/0006-placeholder-masthead.md).
- 2026-12-15: decided as ADR-0007 (`--size` and `--png`); [its last text](https://github.com/vixygrey/gildframe/blob/d159d967ef89a7b0ccbdd8e25794cea30ff10f5c/docs/decisions/0007-banner-and-png.md).
- 2026-12-15: decided as ADR-0010; [its last text](https://github.com/vixygrey/gildframe/blob/d159d967ef89a7b0ccbdd8e25794cea30ff10f5c/docs/decisions/0010-text-over-art.md).
- 2026-12-19: moved from ADR-0006, ADR-0007 and ADR-0010 to this topic file, with its reference detail in [commands.md](../commands.md) and [palette.md](../palette.md).
