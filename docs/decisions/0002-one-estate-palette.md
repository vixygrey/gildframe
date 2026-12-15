# ADR-0002: estate.kdl is the single Estate palette, for art and interface alike

**Status:** Accepted
**Date:** 2026-12-15, in UTC
**Refs:** [#22](https://github.com/vixygrey/gildframe/issues/22), [#3](https://github.com/vixygrey/gildframe/issues/3), [#29](https://github.com/vixygrey/gildframe/issues/29)

## Context

The estate had two Estate palettes, and they only partly agreed.

- **The artwork palette**, in the master guide's [Palette section](https://github.com/vixygrey/vixygrey/blob/main/.assets/BRAND.md#palette) and in this README: seven colours for mastheads and social previews, with the rules for using them.
- **The interface palette**, in [Hallow's `theme/palette.json`](https://github.com/vixygrey/hallow/blob/main/theme/palette.json): 17 colours for themes. Hallow's AGENTS.md and vixentec-site's AGENTS.md name it as the source of every theme colour.

Only four colours were in both, under different names.
Hallow's `scripts/check-palette` also allowed seven colours in neither palette: pure white and black, and five dark tints for OMP's tool and page backgrounds.
vixentec-site's stylesheet used 13 interface colours plus Crimson from the art.

Counted on 2026-12-15 from each repository's `main`.

Gildframe's first principle is that nothing downstream holds its own copy of a hex code.
Two palettes, plus local exceptions, break that, and a seven-colour `estate.kdl`, as #3 first planned, couldn't fill a terminal's 16 colour slots (#4).

## Decision

- **`palettes/estate.kdl` in this repository is the single Estate palette.**
  Every colour any estate room uses is in it, and a colour changes there first.
- **Each colour has one name and any number of roles.**
  A name says what the colour is; a role says what job it does.
  The four colours both palettes shared take their art names, and carry their interface roles too.
  The interface-only colours keep their names from `palette.json`, written in kebab-case.
- **Colours used outside the designed palette are in it as well**, with roles that say where they are used, so no room keeps local exceptions.
- **Rooms commit Gildframe's output.**
  Hallow commits a generated `palette.json`, and vixentec-site its generated stylesheet tokens, each with a check that fails when the committed file drifts from `estate.kdl`.
  Until the paint target that generates a room's file exists, that room's current file stays its source, and any colour added to it is added to `estate.kdl` in the same change.
- **The master guide keeps its Palette table** of the seven art colours, for people to read, and names `estate.kdl` as the source that changes first.

The palette's contents:

| Name | Hex | Roles |
| :--- | :--- | :--- |
| nightshade | `#14060B` | sky-top, background |
| wine | `#3D0716` | sky-bottom |
| ink | `#0B0306` | silhouette, ground |
| crimson | `#C2185B` | accent: lit windows, rules, sigils, glows; never text |
| blossom | `#F4B6C2` | petal, room-title, blush |
| bone | `#F6ECE4` | title, moon, foreground |
| mist | `#D9C3C8` | tagline, muted |
| panel | `#241018` | panel |
| panel-soft | `#1D0A12` | panel-soft |
| current | `#361420` | current-line |
| selection | `#4A1A2C` | selection |
| dim | `#AB8E97` | dim |
| comment | `#8F6B78` | comment |
| cyan | `#7FC4C0` | hue |
| mint | `#8FB573` | hue |
| peach | `#E3B36A` | hue |
| rose | `#E85D8F` | hue |
| lilac | `#A99BD8` | hue |
| red | `#E0445E` | hue |
| yellow | `#F2D49B` | hue |
| white | `#FFFFFF` | bright-white (kitty's colour 15) |
| black | `#000000` | shadow (Ryoku's `mShadow`) |
| tint-pending | `#2C1420` | tool-pending-background (OMP) |
| tint-success | `#1E2A18` | tool-success-background (OMP) |
| tint-error | `#3D1424` | tool-error-background (OMP) |
| tint-page | `#1A0910` | page-background (OMP) |
| tint-info | `#2C1A33` | info-background (OMP) |

The seven `hue` colours carry no fixed meaning in the palette itself.
Each paint target maps roles and hues to its own slots, such as a terminal's 16 colours, and documents that mapping where the palette file can override it (#4).
The file's syntax is the palette format's decision (#2); this record decides only what the Estate palette holds.

## Consequences

- One place to change a colour, and every room's copy is generated from it, so the rooms can't drift apart.
- `check` (#10) and Hedgewitch can hold every room to one list of colours, with no per-room exceptions to keep in step.
- Rooms depend on Gildframe for their colour files, and each needs a check that its committed file matches; that check is built with the paint target that generates the file.
- Until those targets exist, two copies still exist: `estate.kdl` and each room's current file. Keeping them equal is a manual step, stated above, and the drift checks end it.
- The interface-only colours keep plain names, not themed ones, so the palette reads the same in a theme file as in the guide.
- The OMP tints and pure white and black widen the palette by seven colours that were never designed as part of it; their roles say so, so nobody mistakes them for general-purpose colours.

## Alternatives considered

- **Seven art colours only, as #3 first planned:** too few for any theme, and it leaves `palette.json` as a second source of truth.
- **Interface names for the shared colours (`bg`, `fg`, `muted`, `blush`):** reads well in themes, but the art names are what the master guide and the artwork use, and roles already carry the interface jobs.
- **Leave the seven extra colours as Hallow's local exceptions:** keeps the designed palette small, but every room would grow its own exception list, which is the drift this record ends.
- **Generate each room's file at build time:** Hallow could take Gildframe as a flake input, but vixentec-site has no build step, and committed files can be read and diffed in review.
- **Replace the master guide's table with a link:** removes a copy, but people read the guide, and the table is short and checkable.
