---
status: accepted
area: palette
scope: repo
---

# The Estate palette

`palettes/estate.kdl` is the single Estate palette, for art and interface alike, over a separate art palette and interface palette.
One source means every room's colour files are generated from it and can't drift apart.
The cost is that rooms depend on Gildframe for their colour files, and seven colours never designed as part of the palette join it.

## Decision

- Every colour any estate room uses is in `estate.kdl`, and a colour changes there first.
- Each colour has one name and any number of roles: a name says what it is, a role what job it does. The colours both old palettes shared take their art names.
- Colours used outside the designed palette, such as OMP's tints, are in it too, with roles saying where.
- Rooms commit Gildframe's output, with a check that fails on drift.
- The master guide keeps its table of the seven art colours, naming `estate.kdl` as the source.
- The palette is Sakura Grove: the Dracula-Sakura hues on sage neutrals, with Leaf as its one saturated accent.

## Options considered

- **One palette (chosen):** one place to change a colour.
- **Seven art colours only:** too few for any theme, and leaves `palette.json` a second source.
- **Interface names for the shared colours:** the art names are what the guide and artwork use.

## Consequences

Until a room's paint target exists, its current file and `estate.kdl` are kept equal by hand.

## History

- 2026-12-15: first recorded, from [ADR-0002](https://github.com/vixygrey/gildframe/blob/d159d967ef89a7b0ccbdd8e25794cea30ff10f5c/docs/decisions/0002-one-estate-palette.md) (#22).
- 2026-12-19: moved from ADR-0002 to this topic file, with its reference detail in [commands.md](../commands.md) and [palette.md](../palette.md).
- 2026-12-28: the palette becomes Sakura Grove, Dracula-Sakura with a Leaf highlight, because the estate returns to the palette it began with, in green (#87, vixygrey/muniment#66); [the old text](https://github.com/vixygrey/gildframe/blob/98694df3f46e98e7e220b84ae60b56aac2f7b238/docs/decisions/estate-palette.md).
