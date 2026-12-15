# ADR-0010: `frame --art` sets the text over a room's art, refusing art of the wrong shape or text it can't make readable

**Status:** Accepted
**Date:** 2026-12-15, in UTC
**Refs:** [#25](https://github.com/vixygrey/gildframe/issues/25), [ADR-0005](0005-image-model-art.md), [ADR-0006](0006-placeholder-masthead.md), [ADR-0007](0007-banner-and-png.md), [ADR-0009](0009-raster-check.md)

## Context

[ADR-0005](0005-image-model-art.md) has an image model paint a room's art with the text area left empty, and Gildframe set the name, room title, Crimson rule and tagline over it, so the text is never misspelt and matches from room to room.
Rooms commit that art-only image, so a text change is a re-render.

Two things differ from the placeholder ([ADR-0006](0006-placeholder-masthead.md)).
Image models make a few fixed aspect ratios, so the art may not be exactly 2400 × 600 or 1280 × 640.
And the text sits on the painting, not on the palette's sky, so whether it can be read depends on the art's pixels.

## Decision

- **`gildframe frame --art FILE`**, with `--name`, `--room` and `--tagline` and `--size` as before, prints PNG: the art, with the placeholder's text layout over it. No sky, moon, ground or petals are drawn; the art has its own. It never writes to a terminal.
- **The art's shape must match.** Art whose aspect ratio is within 1% of the size's (4:1 for the masthead, 2:1 for the social preview) is scaled to the exact size; art of another shape is refused, saying its ratio and the one needed. Nothing is stretched or cropped.
- **The art is drawn first, then a text-only layer over it**, rendered with the bundled faces as `render` does ([ADR-0007](0007-banner-and-png.md)), so no image is embedded in SVG and no image file is read by the renderer.
- **Each line of text is measured against the art beneath it.** The line's box runs from its baseline up by the face's ascent and down by its descent (from the bundled faces' `hhea` tables) across its measured width. The worst contrast between the text colour and any pixel in the box must meet WCAG AA: 4.5:1, or 3:1 for large text. Below that, nothing is printed, and the error names each line and its ratio.
- **The result passes `gildframe check`** as raster art against the palette (ADR-0009), or isn't printed.

Exit status: 0 when the PNG is printed; 2 for a usage error, art that can't be read or is the wrong shape, text that doesn't fit, text that can't be read on the art, a result that fails `check`, or standard output on a terminal.

## Consequences

- A room's finished art is one command from its art-only image, and changing its name, title or tagline is the same command again.
- Text is set in the same place and the same faces in every room, over art or over the placeholder.
- The worst-pixel rule is strict: one bright highlight behind a tagline fails it. The fix is in the art (a calmer text area, which `brief` already asks for) or a lighter text colour in the palette, never a shadow or outline, which the guide's Don't list rules out.
- Art of the wrong shape needs regenerating or cropping by a person, deliberately; Gildframe won't guess what to cut.
- The text layer and the contrast boxes come from the same layout and metrics, so what is measured is what is drawn.

## Alternatives considered

- **A separate `letter` command:** two commands sharing one layout to keep in step.
- **Crop to cover:** always produces output, but may cut the motif off at the edges.
- **Warn on low contrast and print anyway:** never blocks, but unreadable mastheads would reach READMEs.
- **Average contrast over the box:** forgiving of highlights, but a tagline can be unreadable over half its length and still pass.
- **Embed the art in SVG and render it whole:** one render, but it needs resvg's raster-image decoding, and the renderer refuses `<image>` elements on purpose.
