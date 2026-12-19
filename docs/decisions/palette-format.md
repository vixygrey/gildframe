---
status: accepted
date: 2026-12-15
area: palette
scope: repo
---

# The palette format

A palette is a strict KDL v2 file, read with `kdl`, of named colours with roles and fixed rules, over TOML, JSON, or a tolerant reader.
Palettes are written by hand, so a typo must fail loudly, with its position, before any brush writes anything.
The cost is that an older Gildframe refuses a palette using a newer node.

## Decision

[palette.md](../palette.md) is the format's reference, and its examples are parsed by the tests.
Every error is reported, each as `FILE:LINE:COLUMN: what` with what to do next, in plain text a CI log can be searched for.
Adding to the format, as the `paint` block did, changes this record.

## Options considered

- **Strict KDL v2 with `kdl` (chosen):** kdl-org's reference parser, keeping every node's position.
- **Roles as a child node:** every colour grows a block.
- **Warn on unknown nodes:** lets typos through.

## Consequences

`kdl` brings `miette`, `winnow` and `num-traits`, and its Apache-2.0 notice ships with release binaries.

## History

- 2026-12-15: decided as ADR-0003; [its last text](https://github.com/vixygrey/gildframe/blob/d159d967ef89a7b0ccbdd8e25794cea30ff10f5c/docs/decisions/0003-palette-format.md).
- 2026-12-19: moved from ADR-0003 to this topic file, with its reference detail in [commands.md](../commands.md) and [palette.md](../palette.md).
