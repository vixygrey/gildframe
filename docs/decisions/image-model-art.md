---
status: accepted
date: 2026-12-15
area: art
scope: repo
---

# Image-model art

Each room's motif art is made once with an image model, and everything made repeatedly stays code-drawn, over code-drawn or image-model art for everything.
Rooms get art as rich as a model paints, while themes and placeholders stay free, offline, and repeatable.
The cost is money per image, art that can't be reproduced, and a SynthID watermark.

## Decision

- `gildframe brief` is the default way in: an offline prompt asking for art only, with the text area empty.
- `frame --engine gemini` is opt-in, with its key only from `GEMINI_API_KEY`, never printed; without it, nothing contacts the network.
- Gildframe sets the text afterwards in the bundled Liberation faces.
- Rooms commit the art-only image as `.assets/<room>-art.png`, so a text change is a re-render.
- `check` judges raster art's colours; petals stay a person's review.

## Options considered

- **Split by how often art is made (chosen):** rich art once, free art repeatedly.
- **Code-drawn everything:** can't reach painterly detail.
- **Image-model everything:** every banner costs money and a key.

## Consequences

Room alt text and READMEs say the art was made with an image model.

## History

- 2026-12-15: decided as ADR-0005; [its last text](https://github.com/vixygrey/gildframe/blob/d159d967ef89a7b0ccbdd8e25794cea30ff10f5c/docs/decisions/0005-image-model-art.md).
- 2026-12-19: moved from ADR-0005 to this topic file, with its reference detail in [commands.md](../commands.md) and [palette.md](../palette.md).
