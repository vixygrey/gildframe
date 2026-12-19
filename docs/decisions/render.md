---
status: accepted
date: 2026-12-15
area: render
scope: repo
---

# Rendering SVG to PNG

`gildframe render` turns any SVG into PNG with `resvg` and only the bundled Liberation faces, refusing text it can't set and `<image>` elements, over installed fonts.
The same SVG renders the same on every machine and in CI, and never reads another file.
The cost is about 1.2 MB of fonts and refusing bold, italic sans, and characters outside Liberation.

## Decision

[commands.md](../commands.md#gildframe-render) holds the faces, the refusals, and `--scale`.
A test holds `frame`'s width tables equal to the bundled faces.

## Options considered

- **Bundled faces only (chosen):** identical output everywhere.
- **System fonts as a fallback:** the same file renders differently per machine.
- **Render only `frame`'s own art:** other mastheads, such as vixentec-site's, would wait.

## Consequences

`resvg`, `usvg` and `tiny-skia` come in, and their notices and the fonts' licence ship with release binaries.

## History

- 2026-12-15: decided as ADR-0007 (`render` and the bundled faces); [its last text](https://github.com/vixygrey/gildframe/blob/d159d967ef89a7b0ccbdd8e25794cea30ff10f5c/docs/decisions/0007-banner-and-png.md).
- 2026-12-19: moved from ADR-0007 to this topic file, with its reference detail in [commands.md](../commands.md) and [palette.md](../palette.md).
