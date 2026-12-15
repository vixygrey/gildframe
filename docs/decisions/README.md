# Decision records

Each record captures one design decision: its context, the decision, and its consequences.
Documents cite records by their id, for example "ADR-0001".
An accepted record changes only through a new one that supersedes it.
To add one, copy [0000-template.md](0000-template.md) to the next number and add a row below.

| ADR | Decision | Status |
| :--- | :--- | :--- |
| [0001](0001-record-decisions.md) | Gildframe records its design decisions as numbered ADRs | Accepted |
| [0002](0002-one-estate-palette.md) | `estate.kdl` is the single Estate palette, for art and interface alike | Accepted |
| [0003](0003-palette-format.md) | A palette is a strict KDL v2 file of named colours, their roles, and a fixed set of rules | Accepted |
| [0004](0004-check.md) | `gildframe check` judges SVG art and theme files against a palette, Estate by default | Accepted; raster refusal superseded by [0009](0009-raster-check.md) |
| [0005](0005-image-model-art.md) | Each room's motif art comes from an image model once, and everything repeated stays code-drawn | Accepted |
| [0006](0006-placeholder-masthead.md) | `gildframe frame` draws a placeholder masthead: sky, moon, ground, petals and text, and nothing borrowed | Accepted |
| [0007](0007-banner-and-png.md) | `frame` draws the social banner too, and `render` turns SVG into PNG with the bundled faces only | Accepted |
| [0008](0008-brief.md) | `gildframe brief` builds a room's image-model prompt from its brand guide, the master guide and the palette | Accepted |
| [0009](0009-raster-check.md) | `check` judges raster art's colours against the art roles, with blends allowed | Accepted |
| [0010](0010-text-over-art.md) | `frame --art` sets the text over a room's art, refusing art of the wrong shape or text it can't make readable | Accepted |
| [0011](0011-paint-and-json.md) | `gildframe paint` prints a target's file and checks a committed one; `json` is the first target, its keys renamed in the palette | Accepted |
