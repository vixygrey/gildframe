# ADR-0006: `gildframe frame` draws a placeholder masthead: sky, moon, ground, petals and text, and nothing borrowed

**Status:** Accepted
**Date:** 2026-12-15, in UTC
**Refs:** [#8](https://github.com/vixygrey/gildframe/issues/8), [ADR-0004](0004-check.md), [ADR-0005](0005-image-model-art.md)

## Context

[ADR-0005](0005-image-model-art.md) gives code-drawn art the placeholder masthead: what a room shows until its image-model art exists.
The master guide's Layout section sets the shape: the text block on the left in the lower half, the motif on the right with the moon behind it, a flat Ink ground band, loose petals in the sky between, and nothing in the outer 40 px.
It also says one motif per repo, never borrowed: the manor, the blossom branch and the vixen belong to the profile.

Three more things need deciding: whether the room's glyph appears, where the petals' randomness comes from, and how the command takes input and writes output.
And the Crimson rule must run "the full width of the tagline", which needs the tagline's width without rendering it.

## Decision

- **`gildframe frame --name NAME --room ROOM --tagline TAGLINE [--seed N] [--palette FILE]`** prints a 1200 by 300 SVG (the master guide's 4:1 masthead) to standard output.
  It never writes a file itself, so it can't overwrite one; people redirect it, for example to `.assets/<room>-masthead.svg`.
  The social preview size and PNG export are #9's.
- **The placeholder borrows nothing.** It draws the palette's sky gradient, a Bone moon with its halo on the right, the Ink ground band, five or six drifting petals in the sky between the text and the moon, and the text with its Crimson rule. There is no silhouette; a room's motif is its image-model art.
- **No glyph in the art.** The guide's typography lists the name, room title and tagline; an emoji renders in full colour, off the palette, and differently on every system. The glyph stays in the README title and the GitHub description.
- **Colours come from roles**, so any palette with these roles can frame: `sky-top`, `sky-bottom`, `ground`, `moon`, `title`, `room-title`, `tagline`, `petal` and `accent`. A palette missing one is an error naming it. The petal count follows the palette's `petals` rule, or five without one.
- **The seed comes from the name** unless `--seed N` gives one: each room gets its own stable arrangement, the same input always gives the same SVG, and the SVG records the seed it used. The random numbers come from a small generator in Gildframe, so a dependency update can never move a room's petals.
- **Text widths come from the fonts' published metrics.** Liberation Sans and Liberation Serif are metric-compatible with Arial and Times, so their advance widths for printable ASCII are known exactly; any other character counts as the widest. The Crimson rule takes the tagline's width, and text that would reach the moon or the outer 40 px is an error that says how far over it is.
- The output carries a `<title>` naming the room.
- **`frame` checks its own drawing** with `gildframe check` against the palette it drew with, and refuses to print art that fails, listing the findings. Estate's colours pass; another palette's might not, for example a tagline colour too dark to read on its sky.

Exit status: 0 when the SVG is written; 2 for a usage error, an invalid palette, a palette missing a role, text that doesn't fit, or art that would fail `check`.

## Consequences

- Every room can have an on-palette masthead today, from three flags, and every one is checked.
- A placeholder is plainer than the rooms' image-model art by design: it holds the room's place without claiming a motif.
- Text widths are exact for ASCII in the two faces; a name with other characters is measured as if each were the widest, so it may be refused when it would fit. A tagline in another script needs the bundled fonts (#25) to measure.
- The SVG names Liberation Serif and Liberation Sans, so a viewer without them substitutes; the PNG export (#9) renders with the bundled faces, and READMEs use the PNG, as the brand guides already say.
- Changing the generator or the seed derivation would move every room's petals, so either change needs a new record.

## Alternatives considered

- **A room motif from an SVG file (`--motif`):** closer to the finished art, but every room would draw its own silhouette, which is the image-model art's job.
- **The glyph beside the name:** matches the README title, but puts off-palette colour in the art.
- **Always require `--seed`:** nothing implicit, but every call needs a number, and forgetting it is an error.
- **`--output FILE` with an overwrite guard:** a little safer against a forgotten redirect, but more surface than standard output, which every shell already handles.
- **Estimate text widths from an average character:** no tables, but the rule under the room title would visibly miss the tagline's end.
