---
status: accepted
area: frame
scope: repo
---

# Room motifs

`gildframe frame --motif NAME` draws a room's motif from a catalogue built into Gildframe, over a motif SVG each room supplies.
Every room's art then comes from one hand, on-palette and checked as it is drawn.
The cost is that a new room's motif waits for a Gildframe release.

## Decision

- `NAME` is the room's repository name, such as `gildframe`; `--help` lists the catalogue, and an unknown name is a usage error.
- The motif stands on the ground band at the right, in place of the placeholder's moon, clear of the outer 40 px and the text block.
- It is drawn from the palette's roles only, and draws its own moon when the master guide's motif has one.
- Without `--motif`, `frame` draws the placeholder, which borrows no room's motif.
- Each motif joins in a pull request of its own, drawn from the master guide's description; [commands.md](../commands.md#gildframe-frame) says how.

## Options considered

- **A catalogue built into Gildframe (chosen):** one hand, checked as it is drawn.
- **A motif SVG each room supplies:** each room draws in its own style, and `frame` must vet outside SVG.
- **The motif chosen from `--name`:** implicit, and a renamed room silently loses its motif.

## Consequences

A changed motif reaches its room only when the room draws its art again.

## History

- 2026-12-28: first recorded (#73).
