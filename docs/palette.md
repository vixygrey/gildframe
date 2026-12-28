# The palette format

A palette file holds a palette's colours, the roles each one plays, and the rules for using them.
Every brush (command) reads one.
[palette- Each key may appear once in a block, and so may each colour, except in `kitty` and `noctalia`, where one colour may fill several settings; a rename may not clash with another colour's key.format](decisions/palette-format.md) records why the format is the way it is; this page is the reference.

A palette file is a [KDL v2](https://kdl.dev) document:

```kdl
palette "estate" {
    colour "shade"   "#1F2423" role="sky-top"
    colour "moss"    "#41504A" role="sky-bottom current-line"
    colour "leaf"    "#A8E88F" role="accent"
    colour "blossom" "#FFC2EC" role="petal room-title blush"

    rules {
        background "gradient" from="shade" to="moss" direction="vertical"
        saturated only="leaf" use="small-accents"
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
    key "bg" colour="grove"
}
```

- The argument is a target Gildframe knows: `json`, `css`, `kitty`, `starship` or `noctalia`.
- Each `key` names a key and the colour it stands for. A `json` or `starship` key is lowercase snake_case; a `css` key, a custom property's name without its `--`, is lowercase kebab-case, as colour names are; a `kitty` key is one of the kitty colour settings, and a `noctalia` key one of Noctalia's roles or terminal colours (`primary`, `terminal.normal.red`), that [commands.md](commands.md#gildframe-paint) lists.
- A colour without a `key` is written under its name, in snake_case for `json` and `starship`, so `panel-soft` becomes `panel_soft`, and as it is for `css`. `kitty` writes only the settings its block maps, and needs `color0` to `color15`; `noctalia` too, and needs every role and terminal colour.
- Each key and each colour may appear once in a block, and a rename may not clash with another colour's key.

## The Estate palette

[`palettes/estate.kdl`](../palettes/estate.kdl) is the Estate palette ([estate-palette](decisions/estate-palette.md)).
It holds these 26 colours, and a test holds the file equal to this table, so a colour changes in both in the same change:

| Name | Hex | Roles |
| :--- | :--- | :--- |
| shade | `#1F2423` | sky-top |
| moss | `#41504A` | sky-bottom, current-line |
| ink | `#161A19` | silhouette, ground |
| leaf | `#A8E88F` | accent: lit windows, rules, sigils, glows; never text |
| blossom | `#FFC2EC` | petal, room-title, blush |
| bone | `#F8F8F2` | title, moon, foreground |
| mist | `#D5ECDC` | tagline, muted |
| grove | `#262B2A` | background |
| panel | `#2F3633` | panel |
| panel-soft | `#2B312F` | panel-soft |
| selection | `#56705F` | selection |
| dim | `#9DB8A6` | dim |
| comment | `#7F9C8B` | comment |
| cyan | `#9BE7FF` | hue |
| peach | `#FFCF93` | hue |
| rose | `#FF9FE3` | hue |
| lilac | `#B9B2FF` | hue |
| red | `#FF7AA8` | hue |
| yellow | `#FFF0A8` | hue |
| white | `#FFFFFF` | bright-white (kitty's colour 15) |
| black | `#000000` | shadow (Ryoku's `mShadow`) |
| tint-pending | `#323A35` | tool-pending-background (OMP) |
| tint-success | `#25382B` | tool-success-background (OMP) |
| tint-error | `#3E2631` | tool-error-background (OMP) |
| tint-page | `#222725` | page-background (OMP) |
| tint-info | `#263540` | info-background (OMP) |

The palette is Sakura Grove: the Dracula-Sakura hues the estate began with, on sage neutrals, with Leaf as its one saturated accent.
Art colours that also do an interface job carry its role too, such as `moss` for the current line; the interface colours keep their names from Hallow's `palette.json`, in kebab-case.
The six `hue` colours carry no fixed meaning in the palette itself: each paint target maps roles and hues to its own slots, such as a terminal's 16 colours, and documents that mapping.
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
