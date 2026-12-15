# ADR-0011: `gildframe paint` prints a target's file and checks a committed one; `json` is the first target, its keys renamed in the palette

**Status:** Accepted
**Date:** 2026-12-15, in UTC
**Refs:** [#31](https://github.com/vixygrey/gildframe/issues/31), [ADR-0002](0002-one-estate-palette.md), [ADR-0003](0003-palette-format.md), vixygrey/hallow#284

## Context

[ADR-0002](0002-one-estate-palette.md) has each room commit Gildframe's output for its colours, with a check that fails when the committed file drifts from `estate.kdl`.
Hallow's `theme/palette.json` is the first: `{"name": ..., "colors": {...}}`, keyed by short names its Nix modules use in about 30 places.
Four of those keys name a colour by its job (`bg`, `fg`, `muted`, `blush`) where `estate.kdl` names it by what it is (`nightshade`, `bone`, `mist`, `blossom`), and one (`panel_soft`) is snake_case where the palette is kebab-case.

[ADR-0003](0003-palette-format.md) fixes the palette format, and says an addition, such as a target's mapping, needs a new record and a new node.

## Decision

- **`gildframe paint TARGET [--palette FILE]`** prints the target's file for the palette (Estate by default) to standard output. Every later target takes the same shape.

- **`--check FILE`** compares a committed file with what `paint` would print, byte for byte. It exits 0 when they match, and 1 when they differ, saying which keys were added, removed or changed where it can read the file, or that it differs where it can't.

- **The `json` target** prints `{"name": PALETTE, "colors": {KEY: "#rrggbb", ...}}` with every palette colour, in palette order, values in lowercase hex, two-space indented, ending in a newline.

- **A key is the colour's name in snake_case** (`panel-soft` becomes `panel_soft`), unless the palette renames it.

- **The palette format gains a `paint` node** inside `palette`, at most one per target:

  ```kdl
  paint "json" {
      key "bg" colour="nightshade"
  }
  ```

  Its argument names a target Gildframe knows; each `key` gives a key and the colour it names. Keys are lowercase snake_case. A colour that isn't in the palette, a colour renamed twice, or a key that collides with another key is an error, as ADR-0003's strictness requires.

- **`estate.kdl` renames four:** `bg` for nightshade, `fg` for bone, `muted` for mist and `blush` for blossom, so Hallow's keys don't change.

Exit status: 0 when the file is printed or matches; 1 when `--check` finds drift; 2 for a usage error, an invalid palette, or a file `--check` can't read.

## Consequences

- Hallow can commit `gildframe paint json` as its `palette.json`, and its CI can fail on drift, once its flake builds Gildframe (vixygrey/hallow#284).
- Hallow's file gains the ten colours it lacks (`wine`, `ink` and `crimson` from the art, and `white`, `black` and the five tints that were its palette check's exceptions), so that check needs no exceptions; its keys for its existing 17 colours don't change.
- Key order changes to the palette's order, so the first generated file is a reordering in review, not a change of values.
- The rename block is per target, so a later target (CSS custom properties, #32) can name the same colours differently without touching the others.
- Byte-for-byte checking means formatting is part of the contract: a room mustn't reformat a generated file.

## Alternatives considered

- **`paint --output FILE`:** writes files itself, and needs an overwrite guard; standard output is what every other brush uses.
- **Keys from roles:** no format change, but Hallow would rename about 30 uses, and a colour's first role isn't always the name a target wants.
- **A Hallow-specific target with Hallow's keys built in:** no palette change, but a second copy of which colour is `bg`, in Gildframe's code, against ADR-0002.
- **Compare JSON values instead of bytes:** tolerant of formatting, but a room could hand-edit the file's layout and the check would never say.
