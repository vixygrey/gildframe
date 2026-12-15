# ADR-0007: `frame` draws the social banner too, and `render` turns SVG into PNG with the bundled faces only

**Status:** Accepted
**Date:** 2026-12-15, in UTC
**Refs:** [#9](https://github.com/vixygrey/gildframe/issues/9), [ADR-0005](0005-image-model-art.md), [ADR-0006](0006-placeholder-masthead.md)

## Context

Rooms need two pieces of art: the masthead at the top of the README, and the social preview GitHub shows when a link is shared.
The master guide gives their sizes: the masthead 2400 × 600 (2× density), the social preview 1280 × 640.
GitHub's social preview and most READMEs need PNG, and SVG text depends on the viewer's installed fonts, so the brand guides already say to use PNG.

Two more needs meet here.
vixentec-site's masthead is hand-drawn SVG that needs re-rendering for its new room name (vixygrey/vixentec-site#54), and nothing in the estate renders SVG.
And [ADR-0005](0005-image-model-art.md) bundles Liberation Serif and Liberation Sans, so every machine sets the same text.

A renderer that quietly substitutes another font for one it lacks, drops text it can't set, or reads image files an SVG links to, would break that promise, or read files nobody asked it to.
`resvg` 0.51 lets the caller choose every font face through its `FontResolver`, so Gildframe can refuse instead.

## Decision

- **`gildframe frame --size masthead|social`.** `masthead` (1200 × 300) stays the default, so existing commands and committed mastheads don't change; `social` draws the same layout at 1280 × 640, with the text, moon and petals scaled to it.
- **`--png`** prints PNG instead of SVG, to standard output like the SVG, at the guide's sizes: the masthead at 2400 × 600, the social banner at 1280 × 640. The SVG is checked first, as always (ADR-0006).
- **`gildframe render FILE.svg [--scale N]`** renders any SVG to PNG on standard output, `N` times its own size (1 by default).
- **PNG is never written to a terminal.** With standard output on a terminal, `--png` and `render` refuse, saying to redirect to a file.
- **Only the bundled faces.** Liberation Serif (regular and italic) and Liberation Sans (regular), from the same 2.1.5 release `frame`'s metrics were measured from, are compiled into the binary from `fonts/`, with their SIL Open Font Licence beside them.
  Text whose `font-family` list names none of them, nor `serif` or `sans-serif`, asks for a weight of 600 or more, asks for an italic sans face, or uses a character the faces don't have is refused, naming each problem.
  Text with no `font-family` is set in Liberation Serif.
- **No linked images.** An SVG with an `<image>` element is refused, so rendering never reads another file.
- A test holds `frame`'s width tables equal to the bundled faces' own widths.

Exit status: 0 when the PNG is printed; 2 for a usage error, a file that can't be read, SVG that doesn't parse, text the bundled faces can't set, an `<image>` element, standard output on a terminal, or, for `frame`, any of ADR-0006's errors.

## Consequences

- A room's masthead and banner come out identical on every machine, and in CI, because no installed font is ever consulted.
- vixentec-site's hand-drawn masthead can be re-rendered with its new room name now (vixygrey/vixentec-site#54): its text is already set in Liberation Serif and Sans.
- Art with other fonts, bold text, an italic sans, or characters outside Liberation's coverage can't be rendered until a later record bundles more faces; the error says which.
- The binary grows by the three faces, about 1.2 MB, and `resvg`, `usvg` and `tiny-skia` (Apache-2.0 or MIT, and BSD-3-Clause) come in; their notices ship with the release binaries (#23).
- Art that embeds raster images can't be rendered; a room's image-model art is set with text by #25, not through `render`.

## Alternatives considered

- **A separate `banner` command:** two commands with the same flags to keep in step.
- **`--output FILE`, by extension:** writes files itself and needs an overwrite guard; standard output with a terminal guard does the same job.
- **Render only `frame`'s own art:** smaller, but vixentec-site's masthead would wait for another issue.
- **Fall back to system fonts:** renders more SVGs, but the same file would render differently on each machine, which is the problem bundling solves.
- **Always render at 2×:** sharper banners, but the social preview's asked-for size is 1280 × 640.
