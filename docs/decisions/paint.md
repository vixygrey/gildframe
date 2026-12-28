---
status: accepted
area: paint
scope: repo
---

# Painting theme files

`gildframe paint TARGET` prints a target's file for the palette and `--check` compares a committed one byte for byte; each target writes every colour, keyed by its rename in the palette or else its name.
Rooms commit generated files their CI holds to `estate.kdl`, and Hallow's keys don't change.
The cost is that formatting is part of the contract.

## Decision

- [commands.md](../commands.md#gildframe-paint) holds each target's output, and [palette.md](../palette.md#paint) the `paint` block.
- `json` keys default to the colour's name in snake_case, and `css` custom properties to its name.
- `css` prints a stylesheet of its own: a comment saying it is generated, and one `:root` block.
- `estate.kdl` renames four keys in each target: `bg`, `fg`, `muted` and `blush`.

## Options considered

- **Every colour to standard output, with `--check` (chosen):** the shape every brush uses, and one command for every room.
- **Only the colours a room picks:** each room's command carries a list it must keep up.
- **Keys from roles:** Hallow would rename about 30 uses.

## Consequences

A room mustn't reformat a generated file; regenerate it instead.
A room that uses `css` loads the generated stylesheet as it is, beside its own.

## History

- 2026-12-15: first recorded, from [ADR-0011](https://github.com/vixygrey/gildframe/blob/d159d967ef89a7b0ccbdd8e25794cea30ff10f5c/docs/decisions/0011-paint-and-json.md) (#31).
- 2026-12-19: moved from ADR-0011 to this topic file, with its reference detail in [commands.md](../commands.md) and [palette.md](../palette.md).
- 2026-12-28: adds the `css` target, every colour in a stylesheet of its own, because vixentec-site's tokens are a hand-kept copy (#32); [the old text](https://github.com/vixygrey/gildframe/blob/ef896af98899089fcc06e6bdcfe0ad7015f6e005/docs/decisions/paint.md).
