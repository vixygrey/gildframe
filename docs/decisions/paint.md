---
status: accepted
date: 2026-12-15
area: paint
scope: repo
---

# Painting theme files

`gildframe paint TARGET` prints a target's file for the palette and `--check` compares a committed one byte for byte; `json` comes first, its keys renamed in the palette, over keys from roles.
Rooms commit generated files their CI holds to `estate.kdl`, and Hallow's keys don't change.
The cost is that formatting is part of the contract.

## Decision

[commands.md](../commands.md#gildframe-paint) holds the `json` output, and [palette.md](../palette.md#paint) the `paint` block.
`estate.kdl` renames four keys: `bg`, `fg`, `muted` and `blush`.

## Options considered

- **Standard output with `--check` (chosen):** the shape every brush uses.
- **`--output FILE`:** needs an overwrite guard.
- **Keys from roles:** Hallow would rename about 30 uses.

## Consequences

A room mustn't reformat a generated file; regenerate it instead.

## History

- 2026-12-15: decided as ADR-0011; [its last text](https://github.com/vixygrey/gildframe/blob/d159d967ef89a7b0ccbdd8e25794cea30ff10f5c/docs/decisions/0011-paint-and-json.md).
- 2026-12-19: moved from ADR-0011 to this topic file, with its reference detail in [commands.md](../commands.md) and [palette.md](../palette.md).
