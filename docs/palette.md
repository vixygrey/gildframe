# The palette format

A palette file holds a palette's colours, the roles each one plays, and the rules for using them.
Every brush (command) reads one.
[ADR-0003](decisions/0003-palette-format.md) records why the format is the way it is; this page is the reference.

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

## Strictness

Gildframe refuses a palette with anything it doesn't know, so a typo never silently drops a colour or a rule.
That covers an unknown node or property, a missing or extra argument, a value of the wrong type, a KDL type annotation such as `(rgb)"#14060B"`, anything given twice, and a rule naming a colour the palette doesn't have.

A palette written for a newer Gildframe can use nodes an older one refuses; the error names the node, and upgrading fixes it.

## Errors

Gildframe lists every problem in the file, in order, each as plain text:

```text
palettes/estate.kdl:12:5: unknown node `colur` in `palette`
  expected one of: colour, rules
  fix the spelling, or remove the node
```

The first line gives the file, the line and the column, both counting from 1, and what is wrong.
The indented lines say what was expected, when there is a fixed form, and what to do next.
