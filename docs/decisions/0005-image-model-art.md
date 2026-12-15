# ADR-0005: Each room's motif art comes from an image model once, and everything repeated stays code-drawn

**Status:** Accepted
**Date:** 2026-12-15, in UTC
**Refs:** [#12](https://github.com/vixygrey/gildframe/issues/12), [#24](https://github.com/vixygrey/gildframe/issues/24), [#25](https://github.com/vixygrey/gildframe/issues/25), [#26](https://github.com/vixygrey/gildframe/issues/26), [#27](https://github.com/vixygrey/gildframe/issues/27), [#28](https://github.com/vixygrey/gildframe/issues/28), [ADR-0004](0004-check.md)

## Context

Mastheads and social previews made with an image model look far richer than code-drawn SVG: painterly light, mist and texture that code-drawn art can't match.
Code-drawn art has its own strengths: it is free, works offline, comes out the same every time, and is on-palette by construction.

How often each kind of art is made decides between them.
A room's motif art is made once, when the room joins the estate, and kept.
Themes, quick banners and placeholder mastheads are made again and again.

An image model also brings costs a code-drawn brush doesn't have:

- Each image costs money, and the same prompt gives a different image each run.
- Images from Google's image models carry an invisible SynthID watermark.
- Image models misspell text, and can't match the estate's typefaces from room to room.
- It is an outside service, reached over the network with a secret key.

## Decision

- **Split by how often art is made.**
  A room's motif art (its masthead and social preview) is made once with an image model, and Gildframe prepares the prompt and finishes the result.
  Everything made repeatedly stays code-drawn: themes, quick banners, and placeholder mastheads for rooms whose art doesn't exist yet (#8, #28).
- **`gildframe brief` is the default way in** (#24).
  It prints a ready-to-paste prompt built from the palette file and the room's identity, and asks for **art only, with the text area left empty**.
  It needs no key and works offline.
- **`gildframe frame --engine gemini` is opt-in** (#27).
  It sends the same prompt to the Gemini API, with the profile masthead attached as a style reference.
  - Its default model is the one Google publishes as Nano Banana 3, and `--model` names another Gemini image model; #27 takes the exact model ID from Google's documentation when it is built.
  - The API key comes only from the `GEMINI_API_KEY` environment variable, the name Google's own tools read; never from a file or an argument, and it is never printed or logged.
  - Without `--engine gemini`, nothing Gildframe does contacts a network service.
- **Gildframe sets the text afterwards** (#25): the name, the room title, the Crimson rule and the tagline, over the art, following the master guide's Typography and Layout sections.
  It uses Liberation Serif and Liberation Sans, the faces the estate's mastheads already use, bundled into the binary under their SIL Open Font Licence, so every machine sets the same text.
- **Rooms keep the art-only image** beside the finished art, as `.assets/<room>-art.png`.
  Changing a room's name, title or tagline re-sets the text over it, with no new image to generate or pay for.
- **`check` reads raster art too** (#26): an image's dominant colours are compared with the palette.
  Petal count can't be checked reliably in a raster image, so it stays a human review item, and the report says so.

## Consequences

- Each room's art can be as rich as an image model makes it, while themes and placeholders stay free, offline and repeatable.
- Text is never misspelled, and looks the same from room to room.
- A text change, such as vixentec-site's room name (vixygrey/vixentec-site#54), is a re-render, not a new image.
- Making a room's art with `--engine gemini` costs money per image, and needs a Gemini account and key; `brief` with any image tool avoids both.
- The art isn't reproducible: running the same prompt again gives different art, so the art-only image in the room is the source, and is committed like any other source.
- Every image-model image carries SynthID; a room's alt text and the README say the art was made with an image model.
- The bundled fonts add about 1 MB to the binary, and their licence notice ships with the release binaries (#23).
- Raster art can be checked only for colour, not for petals or Crimson fills; those stay with the person reviewing it.
- An outside service and a secret enter Gildframe for the first time, both opt-in; `SECURITY.md`'s scope already covers the key and unrequested network calls.

## Alternatives considered

- **Code-drawn art for everything:** free, offline and repeatable, but it can't reach the painterly detail the rooms' art deserves.
- **Image-model art for everything, placeholders included:** richer placeholders, but every new room and every banner would cost money and need a key.
- **Let the image model draw the text:** fewer steps, but misspelt text and typography that changes from room to room. Nano Banana 3's layered SVG output with editable text is worth evaluating as a later replacement for Gildframe's text step (#25).
- **A Gildframe-specific key variable (`GILDFRAME_GEMINI_API_KEY`):** avoids picking up a key meant for another tool, but makes people set up a second copy of the same key.
- **The machine's installed fonts:** a smaller binary, but text shapes and widths would differ between machines and CI.
- **Commit only the finished masthead:** fewer files, but every text change would mean new art, at a cost and with a different look.
