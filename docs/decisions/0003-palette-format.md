# ADR-0003: A palette is a strict KDL v2 file of named colours, their roles, and a fixed set of rules

**Status:** Accepted
**Date:** 2026-12-15, in UTC
**Refs:** [#2](https://github.com/vixygrey/gildframe/issues/2), [ADR-0002](0002-one-estate-palette.md)

## Context

Every brush reads a palette, so its file format is the contract between people who write palettes and everything Gildframe paints.
The README has shown a KDL sketch of it since the start: named colours with roles, and a `rules` block.
[ADR-0002](0002-one-estate-palette.md) decided what the Estate palette holds; this record decides how any palette is written and read.

Two things push on the format.
A palette is written by hand, so typos happen, and one that silently drops a colour or a rule would surface only as wrong output in some other room.
And errors are read in terminals and CI logs, so they must say where and what without a picture of the file.

KDL parsers, compared on crates.io on 2026-12-15: `kdl` 6.7.1 is kdl-org's reference implementation, reads KDL v2, keeps every node's position in the source, and was published 2026-05-31 (Apache-2.0).
`knus` 3.4.1 is a fork of the unmaintained `knuffel`, reads KDL v1 only, and has about a twentieth of `kdl`'s downloads.

## Decision

- **KDL v2, read with the `kdl` crate.** A palette file is one KDL v2 document.

- **One `palette` node** per file, whose one argument is the palette's name, holding the colours and the rules as children:

  ```kdl
  palette "estate" {
      colour "nightshade" "#14060B" role="sky-top background"
      colour "wine"       "#3D0716" role="sky-bottom"
      colour "crimson"    "#C2185B" role="accent"

      rules {
          background "gradient" from="nightshade" to="wine" direction="vertical"
          saturated only="crimson" use="small-accents"
          petals min=5 max=6
      }
  }
  ```

- **`colour NAME HEX role="ROLES"`.** Every colour has a name, a value and at least one role.
  - Names and roles are lowercase kebab-case: a letter, then letters, digits and single hyphens.
  - Colour names are unique in a palette; roles may be shared, as `hue` is by seven Estate colours.
  - `role` is one string of roles separated by spaces, so a colour stays on one line; a role can't contain a space, and the same role can't appear twice on one colour.
  - Values are `#RRGGBB`: six hex digits, in either case. Gildframe compares them without regard to case, and each brush writes them in the case its target expects.

- **`rules`** is optional, at most once, and holds only these rules, each at most once:
  - `background "gradient" from=COLOUR to=COLOUR direction="vertical"|"horizontal"`: the art's background.
  - `saturated only=COLOUR use="small-accents"`: the one saturated colour, and where it may go.
  - `petals min=N max=N`: how many petals art may carry, with `1 <= min <= max`.
  - Every colour a rule names must be a colour in the palette.

- **Strict.** Anything else is an error: an unknown node, property or argument, a missing or extra argument, a value of the wrong type, a duplicate, or a reference to a colour that doesn't exist.
  A typo never silently drops a colour or a rule.

- **Every error is reported, not just the first**, each as plain text:

  ```text
  palettes/estate.kdl:12:5: unknown node `colur`
    expected one of: colour, rules
    fix the spelling, or remove the line
  ```

  The first line is the file, the 1-based line and column, and what is wrong; the indented lines say what was expected and what to do.
  KDL syntax errors use the same shape, from the positions `kdl` reports.

- **`docs/palette.md`** is the format's reference, and every example in it is parsed by the tests.

## Consequences

- A palette file reads the same as the README's sketch, and each colour fits on one line.
- Typos fail loudly, with a position, before any brush writes anything.
- Strictness means an older Gildframe refuses a palette that uses a newer node; the error names the node, so the fix is to upgrade.
- Adding to the format, such as the per-target mappings #4 needs, means a new record and a new node; the rules above stay fixed until a record changes them.
- `#RRGGBB` has no alpha. A target that needs transparency needs a new record, which also settles how contrast is checked against what a colour sits on.
- `kdl` brings `miette`, `winnow` and `num-traits`. Gildframe formats its own errors and doesn't enable `miette`'s `fancy` feature, so no further dependencies come with it.
- `kdl` is Apache-2.0, which an MIT project may use; release binaries carry its licence notice (#23).

## Alternatives considered

- **Roles as a child node with one argument each** (`colour "blossom" "#F4B6C2" { roles "petal" "blush" }`): no splitting rule, but every colour grows a block, and the README's one-line shape goes.
- **Warn on unknown nodes and continue:** lets older Gildframe read newer files, but lets typos through.
- **Accept `#RGB` and `#RRGGBBAA`:** shorthand adds two spellings of one colour, and alpha makes contrast depend on the background; neither Estate palette uses them.
- **`miette` snippets with the source line and a caret:** easier to read in a terminal, but harder to read and search in CI logs, and it needs `miette`'s `fancy` feature and its dependencies.
- **`knus` with derived parsing:** less hand-written code, but KDL v1 only, and a fork of an unmaintained crate.
- **TOML or JSON:** no parser to choose, but a palette's nested colours and rules read worse, and KDL is what the README and issues already promise.
