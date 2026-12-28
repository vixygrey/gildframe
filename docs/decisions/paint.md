---
status: accepted
area: paint
scope: repo
---

# Painting theme files

`gildframe paint TARGET` prints a target's file for the palette, and `--check` compares a committed one byte for byte.
Rooms commit generated files their CI holds to `estate.kdl`, and Hallow's keys don't change.
The cost is that formatting is part of the contract.

## Decision

- [commands.md](../commands.md#gildframe-paint) holds each target's output, and [palette.md](../palette.md#paint) the `paint` block.
- `json`, `css` and `starship` write every colour, keyed by its rename in the palette or else its name: in snake_case for `json` and `starship`, as it is for `css`.
- `css` prints a stylesheet of its own, and `starship` a `[palettes.NAME]` table, which a room adds to its own layout.
- `kitty` prints a colours file a room includes, and `noctalia` a palette in Noctalia's format 2, its dark variant only.
- Each writes the settings its `paint` block maps, one colour filling as many as it needs: `kitty` needs `color0` to `color15`, and `noctalia` every role and terminal colour the format sets.
- `estate.kdl` renames `bg`, `fg`, `muted` and `blush` in each keyed target, and maps kitty's and Noctalia's.

## Options considered

- **Every target to standard output, with `--check` (chosen):** the shape every brush uses, and one command for every room.
- **Only the colours a room picks:** each room's command carries a list it must keep up.
- **A room's whole file, settings and all:** the palette would carry each room's preferences.

## Consequences

A room mustn't reformat a generated file; regenerate it instead.
A room keeps its own settings in its own file, beside the generated one.

## History

- 2026-12-15: first recorded, from [ADR-0011](https://github.com/vixygrey/gildframe/blob/d159d967ef89a7b0ccbdd8e25794cea30ff10f5c/docs/decisions/0011-paint-and-json.md) (#31).
- 2026-12-19: moved from ADR-0011 to this topic file, with its reference detail in [commands.md](../commands.md) and [palette.md](../palette.md).
- 2026-12-28: adds the `css` target, every colour in a stylesheet of its own, because vixentec-site's tokens are a hand-kept copy (#32); [the old text](https://github.com/vixygrey/gildframe/blob/ef896af98899089fcc06e6bdcfe0ad7015f6e005/docs/decisions/paint.md).
- 2026-12-28: adds the `kitty` and `starship` targets, a colours file and a palette table that Hallow joins to its own settings, because Hallow's copies are kept by hand (#4); [the old text](https://github.com/vixygrey/gildframe/blob/da8820ca2e72e67ce3a74151e9b3cb2a858cebca/docs/decisions/paint.md).
- 2026-12-28: adds the `noctalia` target, a palette for the desktop Hallow moves to, because Hallow's install converts `palette.json` by hand (#6); [the old text](https://github.com/vixygrey/gildframe/blob/df20920eeec342bd5b809829478fa47aeb6e96d2/docs/decisions/paint.md).
