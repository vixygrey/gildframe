# The palette format

A palette file holds a palette's colours, the roles each one plays, and the rules for using them.
Every brush (command) reads one.
[palette-format](decisions/palette-format.md) records why the format is the way it is; this page is the reference.

A palette file is a [KDL v2](https://kdl.dev) document:

```kdl
palette "estate" {
    colour "nightshade" "#14060B" role="sky-top background"
    colour "wine"       "#3D0716" role="sky-bottom"
    colour "crimson"    "#C2185B" role="accent"
    colour "blossom"    "#F4B6C2" role="petal room-title blush"

    rules {
        background "gradient" from="nightshade" to="wine" direction="vertical"
        saturated only="crimson" use="small-accents"
        petals min=5 max=6
    }
}
```

## `palette`

The file has exactly one `palette` node.
Its one argument is the palette's name, and its block holds the colours and, optionally, the rules.
A palette has at least one colour.

## `colour`

```text
colour NAME "#RRGGBB" role="ROLE ROLE ..."
```

- **`NAME`** is the colour's name, unique in the palette.
- **`"#RRGGBB"`** is its value: `#` and six hex digits, in either case. There is no shorthand (`#RGB`) and no alpha (`#RRGGBBAA`).
- **`role`** lists the jobs the colour does, separated by spaces, at least one. Several colours can share a role, but a colour lists each role once.

Names and roles are lowercase kebab-case: a letter, then letters, digits and single hyphens, ending in a letter or digit.
`sky-top` and `tint-2` are names; `Sky`, `sky_top` and `sky-` aren't.

Brushes find colours by role, so roles are how a palette says what each colour is for.
Which roles a brush uses is documented with the brush.

## `rules`

The `rules` block is optional, appears at most once, and holds any of these rules, each at most once.
A rule that names a colour must name one in the palette.

| Rule | Means |
| :--- | :--- |
| `background "gradient" from=COLOUR to=COLOUR direction="vertical"` | The art's background is a gradient from one colour to another, top to bottom (`"vertical"`) or left to right (`"horizontal"`). |
| `saturated only=COLOUR use="small-accents"` | `COLOUR` is the only saturated colour, used only for small accents: rules, lit windows, sigils, glows; never fills or text. |
| `petals min=N max=N` | Art carries between `min` and `max` petals, with `1 <= min <= max`. |

## `paint`

A palette may hold one `paint` block per paint target, renaming the keys that target writes ([paint](decisions/paint.md)):

```text
paint "json" {
    key "bg" colour="nightshade"
}
```

- The argument is a target Gildframe knows: `json`.
- Each `key` names a key, in lowercase snake_case, and the colour it stands for.
- A colour without a `key` is written under its name in snake_case, so `panel-soft` becomes `panel_soft`.
- Each key and each colour may appear once in a block, and a rename may not clash with another colour's key.

## The Estate palette

[`palettes/estate.kdl`](../palettes/estate.kdl) is the Estate palette ([estate-palette](decisions/estate-palette.md)).
It holds these 27 colours, and a test holds the file equal to this table, so a colour changes in both in the same change:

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

The four colours the art and interface palettes shared take their art names and carry their interface roles too; the interface-only colours keep their names from Hallow's `palette.json`, in kebab-case.
The seven `hue` colours carry no fixed meaning in the palette itself: each paint target maps roles and hues to its own slots, such as a terminal's 16 colours, and documents that mapping.
The last seven colours were used outside the designed palette, and their roles say where, so nobody mistakes them for general-purpose colours.

## Strictness

Gildframe refuses a palette with anything it doesn't know, so a typo never silently drops a colour or a rule.
That covers an unknown node or property, a missing or extra argument, a value of the wrong type, a KDL type annotation such as `(rgb)"#14060B"`, anything given twice, and a rule naming a colour the palette doesn't have.

A palette written for a newer Gildframe can use nodes an older one refuses; the error names the node, and upgrading fixes it.

## Errors

Gildframe lists every problem in the file, in order, each as plain text:

```text
palettes/estate.kdl:12:5: unknown node `colur` in `palette`
  expected one of: colour, rules, paint
  fix the spelling, or remove the node
```

The first line gives the file, the line and the column, both counting from 1, and what is wrong.
The indented lines say what was expected, when there is a fixed form, and what to do next.
