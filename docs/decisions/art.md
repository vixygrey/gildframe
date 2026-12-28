---
status: accepted
area: art
scope: repo
---

# Code-drawn art

Gildframe draws every room's art as SVG in code, over asking an image model to paint it, and renders PNG from that SVG with the bundled fonts.
All art is then free, offline, repeatable, and checked before it is printed.
The cost is that art reaches only the detail code can draw.

## Decision

- Every masthead and banner is SVG that `gildframe frame` draws; `--png` or `gildframe render` turns it into PNG.
- It is drawn back to front as the master guide describes: the sky, distant hills fading into it, the motif with its Leaf glows, low mist, a fine grain, then the text.
- Glows, haze, mist and grain are SVG filters over palette colours, which `resvg` renders the same for the same seed.
- Gildframe has no image-model engine, prompt, or API key, and contacts no network service.
- A room's motif is drawn in code, as [motifs](motifs.md) records.
- `check` still judges raster art by colour, such as PNG rendered from that SVG, or art made elsewhere.

## Options considered

- **Code-drawn everything, in layers (chosen):** free, offline, and repeatable, with depth.
- **Flat code-drawn shapes:** simpler SVG, but placeholders look unfinished beside a painted room.
- **Image-model art once per room, code-drawn for the rest:** richer art, at a cost per image, with a SynthID watermark, and art that can't be reproduced.

## Consequences

Rooms commit the SVG beside its PNG, so a text change is the same command again.
Every room's art changes the next time it runs `frame`.

## History

- 2026-12-15: first recorded, from [ADR-0005](https://github.com/vixygrey/gildframe/blob/d159d967ef89a7b0ccbdd8e25794cea30ff10f5c/docs/decisions/0005-image-model-art.md) (#12).
- 2026-12-19: moved from ADR-0005 to this topic file, with its reference detail in [commands.md](../commands.md) and [palette.md](../palette.md).
- 2026-12-28: renamed from image-model-art, and every room's art is code-drawn, removing `brief` and `frame --art`, because SVG art drawn in code needs no outside service or key and draws the same every time (#74); [the old text](https://github.com/vixygrey/gildframe/blob/b8b738220405f998082e776ce9245f0f2e3a2dc9/docs/decisions/image-model-art.md).
- 2026-12-28: art is drawn in layers, with Leaf glows, distant hills, low mist and grain, because flat placeholders look unfinished beside a room's real art (#28); [the old text](https://github.com/vixygrey/gildframe/blob/a0a39de1dfd74e8b2ef5647aed2d4577abf84b23/docs/decisions/art.md).
