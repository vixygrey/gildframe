# Gildframe brand guide

Gildframe is a room in **the estate**, the shared visual theme across [vixygrey](https://github.com/vixygrey)'s repositories.
Each project has its own glyph, room, and motif.
All of them share one palette, one type system, and one voice, set in the estate's [master guide](https://github.com/vixygrey/vixygrey/blob/main/.assets/BRAND.md).

## Identity

| | |
| --- | --- |
| **Name** | Gildframe |
| **Room** | *the gallery* |
| **Glyph** | 🖼️ |
| **Hook** | One palette, hung in every room. |

**Motif.** An ornate, empty portrait frame in Bone line-work, with a petal caught on its lower edge.

**Why.** *To be decided: why this room and motif fit what Gildframe does.*

## Assets

The artwork lives in `.assets/`.
Today it is a placeholder Gildframe draws itself with `gildframe frame`: the sky, moon, ground and petals, with no motif ([ADR-0006](../docs/decisions/0006-placeholder-masthead.md)).
The motif above arrives with Gildframe's image-model self-portrait ([#11](https://github.com/vixygrey/gildframe/issues/11), after [#24](https://github.com/vixygrey/gildframe/issues/24) and [#25](https://github.com/vixygrey/gildframe/issues/25)).

| File | Size | Use |
| --- | --- | --- |
| `gildframe-masthead.png` | 2400×600 (4:1, 2× density) | Top of the README |
| `gildframe-social-preview.png` | 1280×640 (2:1) | Repository settings, social preview |
| `gildframe-masthead.svg`, `gildframe-social-preview.svg` | Sources | What `frame` draws; tests fail if `frame` would draw them differently |

Redraw them, from the repository's root, with:

```sh
gildframe frame --name Gildframe --room "the gallery" --tagline "One palette, hung in every room." > .assets/gildframe-masthead.svg
gildframe frame --name Gildframe --room "the gallery" --tagline "One palette, hung in every room." --png > .assets/gildframe-masthead.png
gildframe frame --size social --name Gildframe --room "the gallery" --tagline "One palette, hung in every room." > .assets/gildframe-social-preview.svg
gildframe frame --size social --name Gildframe --room "the gallery" --tagline "One palette, hung in every room." --png > .assets/gildframe-social-preview.png
```

The palette, typography, and layout rules live only in the master guide.
Don't copy them here, so they can't drift.

## Voice

- The GitHub description starts with the glyph above, then the hook, a short gothic line, then a plain sentence saying what Gildframe actually is.
- Keep it dry and witty rather than edgy.
- Never let the theme hide technical facts, and follow the master guide's [Theme rules](https://github.com/vixygrey/vixygrey/blob/main/.assets/BRAND.md#theme-rules).
