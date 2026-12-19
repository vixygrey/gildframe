---
status: accepted
date: 2026-12-15
area: brief
scope: repo
---

# The image-model brief

`gildframe brief` builds a room's image-model prompt from its brand guide, the master guide quoted as written, and the palette, over flags or a copy of the rules; its style reference is the profile's art, or `--reference`.
The prompt matches all three as they are that day.
The cost is that `brief` depends on both guides keeping their section names.

## Decision

[commands.md](../commands.md#gildframe-brief) holds what is read from each source, the bridging line, the sizes, and the style reference.
A missing section is an error naming it, never a thinner prompt.

## Options considered

- **Read the guides (chosen):** nothing retyped, nothing copied.
- **Flags for the room:** the motif drifts from the room's guide.
- **A compiled-in copy of the rules:** a second copy, against the estate's rule.

## Consequences

The bridging line stops the profile's manor and branch leaking into rooms; it goes if the guide's Layout becomes motif-neutral.

## History

- 2026-12-15: decided as ADR-0008; [its last text](https://github.com/vixygrey/gildframe/blob/d159d967ef89a7b0ccbdd8e25794cea30ff10f5c/docs/decisions/0008-brief.md).
- 2026-12-19: moved from ADR-0008 to this topic file, with its reference detail in [commands.md](../commands.md) and [palette.md](../palette.md).
- 2026-12-19: the style reference is the profile's art in vixygrey/vixygrey, or `--reference FILE`, since the master guide moved to Muniment without it (#54); [the last text](https://github.com/vixygrey/gildframe/blob/5a1043cd0b451b9854107e26a7b381058020c654/docs/decisions/brief.md).
