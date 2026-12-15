# ADR-0008: `gildframe brief` builds a room's image-model prompt from its brand guide, the master guide and the palette

**Status:** Accepted
**Date:** 2026-12-15, in UTC
**Refs:** [#24](https://github.com/vixygrey/gildframe/issues/24), [ADR-0005](0005-image-model-art.md), [ADR-0006](0006-placeholder-masthead.md), [ADR-0007](0007-banner-and-png.md)

## Context

[ADR-0005](0005-image-model-art.md) makes `gildframe brief` the default way to a room's image-model art: a ready-to-paste prompt, with no key and no network.
A prompt is only as good as what it says, and what it should say already lives in three places:

- **The room's brand guide**, `.assets/BRAND.md`, with its Identity table (name, room, glyph, hook) and its **Motif** paragraph. Gildframe's and vixentec-site's share this shape.
- **The estate's master guide**, vixygrey/vixygrey's `.assets/BRAND.md`, with its Layout section and its Don't list. The estate's rule is that such rules change only there, never in a copy.
- **The palette**, `estate.kdl`, with the colours, their roles and the art rules.

The master guide's Layout is written around the profile's own art: "the moon behind the manor's tallest spire", "the blossom branch enters from the top-right edge".
Its All pieces rule says those belong to the profile, and no room may borrow another's motif.

## Decision

- **`gildframe brief [--brand FILE] --guide FILE [--size masthead|social] [--palette FILE]`** prints a plain-text prompt to standard output, ready to paste into an image model.
- **The room** comes from `--brand`, `./.assets/BRAND.md` by default: the **Name** and **Room** rows of its Identity table, and its **Motif.** paragraph. A guide missing one is an error naming it.
- **The rules** come from `--guide`, a local copy of the master guide, quoted as written: its Layout section's **Masthead and social preview** and **All pieces** parts, and its Don't list. Without `--guide`, or with a guide missing one of those sections, `brief` stops and says what it needs. Nothing of the guide is copied into Gildframe.
- **One bridging line** precedes the quoted Layout: where it names the manor or the blossom branch, those are the profile's, and the room's own motif takes their place.
- **The colours** come from the palette's art roles (`sky-top`, `sky-bottom`, `silhouette`, `ground`, `moon`, `accent` and `petal`), with their names and hex values, and from its rules: the background gradient, the one saturated colour for small accents, and the petal count. A palette missing one of those roles is an error naming it.
- **The size** is the master guide's: 2400 × 600 for the masthead, 1280 × 640 for the social preview.
- **Art only:** the prompt asks for the text area left empty, with no letters, numbers or emoji anywhere, because Gildframe sets the text afterwards (#25). The room's glyph isn't in the prompt; the guide's Don't list rules out emoji in art.
- **The style reference** is the profile's own art beside the guide (`vixygrey-masthead.jpeg`, or `vixygrey-social-preview.png` for the social preview): the prompt names it to attach, for its painting style, light and mood, not its subject.

Exit status: 0 when the prompt is printed; 2 for a usage error, a file that can't be read, a brand guide or master guide missing what `brief` needs, or an invalid palette or one missing an art role.

## Consequences

- One command, run in a room's checkout with the master guide cloned beside it, gives a prompt that matches the room's guide, the master guide and the palette as they are that day.
- When the master guide changes, the next prompt changes with it; no Gildframe release is needed.
- `brief` depends on the two guides keeping their shapes: the Identity table's rows, the **Motif.** paragraph, and the master guide's section names. A renamed section is an error that names it, never a silently thinner prompt.
- The bridging line is Gildframe speaking for the guide. If the guide's Layout becomes motif-neutral, the line can go; until then it stops the profile's manor and branch leaking into other rooms' art.
- What an image model makes from the prompt still varies run to run, and still needs a person's review, especially the petal count.

## Alternatives considered

- **Flags for the room** (`--name`, `--room`, `--motif`): nothing to read, but the motif is retyped and drifts from the room's guide.
- **A copy of the master guide's rules compiled into Gildframe:** no file needed, but a second copy of the rules, against the estate's rule to change them only in the master guide.
- **Fetching the master guide over the network:** always current, but `brief` would need the network, which ADR-0005 rules out.
- **Quoting the whole Layout section unchanged:** simpler, but it would tell an image model to paint the profile's manor and branch into every room.
