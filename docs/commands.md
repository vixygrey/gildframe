# The brushes

The reference for each brush (command): its options, the rules it applies, and its exit status.
The [README](../README.md) introduces each one, and the [decision records](decisions/README.md) say why it works this way.
Exit statuses are summarised in the README's [Exit status](../README.md#exit-status) table.

## `gildframe check`

`gildframe check [--palette FILE] [--json] FILE...`

- **The palette** is Estate, compiled into the binary from `palettes/estate.kdl`, unless `--palette FILE` names another. The report names the palette it used.
- **Each file is judged by its kind.** A `.svg` file is art; a `.png`, `.jpg` or `.jpeg` file is [raster art](#raster-art); any other UTF-8 text file is a theme. Any other file is refused.
- **Exit status:** 0 when every file passes; 1 when there are findings; 2 for a usage error, a file that can't be read or checked, or an invalid palette.
- **Output** is plain text by default: each finding as `FILE:LINE:COLUMN: what`, then what to do next, as palette errors read ([palette-format](decisions/palette-format.md)). `--json` prints one JSON report instead, described by `docs/check.schema.json`, which the tests validate against.

### Themes

Every `#RRGGBB` or `#RRGGBBAA` in a theme file must be a palette colour; alpha is ignored when comparing.
Colours written any other way (`rgb()`, named colours, bare hex) aren't seen, and contrast isn't judged: a theme file doesn't say which colour sits on which.
Theme contrast comes with the paint targets, which know their pairs.

### SVG art

SVG is read with `roxmltree` and `svgtypes`, and Gildframe resolves paint itself: presentation attributes, the `style` attribute, inheritance from ancestors, and `<use>` references (`href` or `xlink:href`), with their transforms.
An SVG with a CSS `<style>` element is refused as uncheckable, so nothing is half-checked.
Everything inside `<defs>` counts only where a `<use>` draws it.

- **Colours.** Every colour in `fill`, `stroke`, `stop-color`, `flood-color`, `lighting-color` and `color`, in any form SVG allows, must be a palette colour. `none`, `currentColor`, `inherit` and `url(...)` references are skipped; the gradients they reference are checked through their stops.
- **Petals.** A petal is an element whose `id` is `petal` or starts with `petal-`, or whose `class` includes `petal`, drawn outside `<defs>`, or a `<use>` of one. With the palette's `petals` rule, the count must be between its `min` and `max`.
- **The saturated colour.** With the palette's `saturated` rule, its colour is a break as the fill of text, or as the fill of a shape whose bounding box, after transforms, covers more than 1% of the canvas (the `viewBox`, or `width` by `height`). As a stroke, and as the fill of smaller shapes, it is fine.
  A path's box is taken from its points, including curve control points, so it can be larger than the drawn curve: a check that errs toward flagging.
- **Contrast.** With the palette's `background` rule, every `<text>`'s fill is measured against both of the gradient's colours, and the lower ratio must meet WCAG AA: 4.5:1, or 3:1 for large text (at least 24 px, or 18.66 px at weight 700 or bolder). A size in units other than `px` counts as normal text, the stricter case. Without a `background` rule, contrast isn't judged, and the report says so.

Every SVG given to `check` is judged as art under these rules; icons such as favicons aren't art, and aren't passed to it.

### Raster art

- **`check` reads `.png`, `.jpg` and `.jpeg` files as raster art**, by extension, decoded with `png` and `zune-jpeg`. Every other file is judged as above. An image over 50 million pixels is refused, so a crafted file can't exhaust memory.
- **The palette for raster art is its art roles**: `sky-top`, `sky-bottom`, `silhouette`, `ground`, `moon`, `accent` and `petal`, the colours art is drawn in ([art](decisions/art.md)). Interface colours, such as cyan or mint, aren't art colours. A palette with none of those roles can't judge raster art, and says so.
- **A pixel is on-palette** when it is within ΔE 8 (CIEDE2000) of an art colour, or of any blend between two art colours mixed in sRGB, as painting and alpha compositing mix them. Pixels at least half transparent aren't judged.
- **Off-palette pixels are grouped** by colour, each group gathering colours within ΔE 8 of its most common one. A group covering at least 1% of the judged pixels is a finding, giving its most common colour, its share of the image, the nearest art colour and how far it is from it, at the first pixel of that colour.
- **What raster can't show is a note on every raster file**: the petal count and where the saturated colour is used are for a person to review.
- **Findings carry a position of either kind**: `line` and `column` in text files, `x` and `y` (pixels from the top left, counting from 0) in raster art. `docs/check.schema.json` describes both, and the text output prints `FILE (x, y):` for raster findings.

### Limits

- Estate changes reach `check` through a Gildframe release; a room pinned to an old release checks against the old palette.
- Text colour and contrast don't depend on installed fonts, because text is never rendered.
- The saturated-colour box is approximate for curves, and only errs toward flagging; a false flag is fixed by making the shape smaller or by not using Leaf there.
- Other saturated colours in art, and the background gradient itself, aren't judged.
- Petals must be marked to be counted; `frame` marks them.
- In raster art, ΔE 8 is clearly visible side by side, so drift smaller than that isn't flagged, and any blend of two art colours passes, including ones the palette doesn't name.
- Raster art is judged per colour, not per shape: a small off-palette shape below 1% passes, and an on-palette colour in the wrong place, such as Leaf as a large fill, isn't caught; the note says a person reviews that.

## `gildframe frame`

### The placeholder masthead

- **`gildframe frame --name NAME --room ROOM --tagline TAGLINE [--seed N] [--palette FILE]`** prints a 1200 by 300 SVG (the master guide's 4:1 masthead) to standard output.
  It never writes a file itself, so it can't overwrite one; people redirect it, for example to `.assets/<room>-masthead.svg`.
  `--size social` and `--png` are [below](#sizes-and-png).
- **The placeholder borrows nothing.** It draws the palette's sky gradient, a Bone moon with its halo on the right, the Ink ground band, five or six drifting petals in the sky between the text and the moon, and the text with its Leaf rule. There is no silhouette; `--motif`, [below](#motifs), draws a room's motif.
- **The art is drawn in layers**, back to front, as the master guide describes ([art](decisions/art.md)): the sky and the moon; two lines of distant hills, Ink at 28% and 55% opacity, fading into the sky; the ground band; the motif, if any; a low haze of mist; the drifting petals; a fine grain; then the text.
  The mist is fractal noise in the `tagline` role's colour (Mist), at most 35% opaque, in a band 90 px tall above the ground band, fading in from its top and its left edge. It starts 30 px past the text's end, so it never lies behind the text. The hills only darken the sky behind the text, so its contrast is never lower than against the sky, as `check` judges it.
  The grain is fine fractal noise in the `moon` role's colour (Bone), at most 8% opaque, over the whole art and under the text.
  Its specks take three steps of opacity, none, half and full, so noise that barely compresses keeps every masthead and social preview PNG under 1 MB, for rooms whose hooks refuse larger files (#112).
  Each takes its colour from a `flood-color` or `fill`, which `check` reads; `resvg` renders the blur and noise. Distances are for the masthead, and scale by 1.5 for the social preview.
- **No glyph in the art.** The guide's typography lists the name, room title and tagline; an emoji renders in full colour, off the palette, and differently on every system. The glyph stays in the README title and the GitHub description.
- **Colours come from roles**, so any palette with these roles can frame: `sky-top`, `sky-bottom`, `ground`, `moon`, `title`, `room-title`, `tagline`, `petal` and `accent`. A palette missing one is an error naming it. The petal count follows the palette's `petals` rule, or five without one.
- **The seed comes from the name** unless `--seed N` gives one, and places the petals, then the hills' shapes and the mist's and grain's noise, so the layers moved no room's petals: each room gets its own stable arrangement, the same input always gives the same SVG, and the SVG records the seed it used. The random numbers come from a small generator in Gildframe, so a dependency update can never move a room's petals.
- **Text widths come from the fonts' published metrics.** Liberation Sans and Liberation Serif are metric-compatible with Arial and Times, so their advance widths for printable ASCII are known exactly; any other character counts as the widest. The Leaf rule takes the tagline's width, and text that would reach the moon or the outer 40 px is an error that says how far over it is.
- The output carries a `<title>` naming the room.
- **`frame` checks its own drawing** with `gildframe check` against the palette it drew with, and refuses to print art that fails, listing the findings. Estate's colours pass; another palette's might not, for example a tagline colour too dark to read on its sky.

### Motifs

- **`gildframe frame --motif NAME`** draws a room's motif from the catalogue built into Gildframe, with the same text, sizes and `--png` as the placeholder ([motifs](decisions/motifs.md)). `NAME` is the room's repository name; `--help` lists the catalogue, and any other name is a usage error.
- **Where it stands.** In the moon's slot, as wide as the moon, standing on the ground band on the right, clear of the outer 40 px. The placeholder's moon isn't drawn; a motif whose room has a moon draws its own. Text is measured against the same slot, so text that would reach the motif is refused, as it is for the moon.
- **Colours come from roles**, the placeholder's and no others. Bone line-work uses the `moon` role, Ink silhouettes the `ground` role, small glows such as lit windows the `accent` role, each glow a copy blurred by the `glow` filter under the shape, and blossoms on a branch the `petal` role. A blossom is drawn, not a marked petal, so it isn't one of the piece's petals.
- **Motifs are drawn in local units**, 210 to the slot's width with the origin on the ground at the slot's middle, and scaled to the size, so a motif keeps its proportions at both sizes.
- **A petal the motif draws is one of the piece's petals**, so the palette's `petals` rule still holds for the whole piece.
- **The SVG says which motif it drew**, in its comment, and draws it in a `<g id="motif-NAME">`.

The catalogue:

- **`vixygrey`**, the front gate: a gothic manor in Ink against a full moon, with a spired central tower, two side towers, iron cresting on its ridges, eight lit windows, a porch, and ferns at its foot. A blossoming branch reaches across the moon from the top right, with five blossoms.

- **`wychhollow`**, the manor: a gabled manor in Ink with two spired towers, standing under a full moon, with a round lit window in its gable, three lit arched windows below, and one in each tower.

- **`briarcrypt`**, the strongroom: an arched iron door in Ink and Bone line-work, with planks, two riveted straps, and a keyhole glowing Leaf at its heart. Thorned briars with leaves climb both sides and over the arch.

- **`hexward-mcp`**, the scrying room: a unicursal hexagram glowing Leaf, drawn in one line, inside a hexagon in Ink edged with Bone that stands on its lower point, with a Bone crescent at its heart.

- **`malefica-mcp`**, the inquest: a set of scales in Ink before a full moon, its beam tipped so the pan holding a petal sinks and the pan holding a Leaf gem rides high. The petal is one of the piece's petals.

- **`hallow`**, the threshold: an arched doorway in Ink edged with Bone, on two stone steps, under a crescent moon. Seven Bone candles of different heights stand on the steps, each with a Leaf flame and its glow.

- **`vixentec-site`**, the parlour: a large full moon behind a blossoming branch in Ink, which grows from a trunk rising off the ground at the slot's left, flared at its foot, and reaches up across the moon to the top right, with three twigs and seven blossoms, after the hero art on vixentec.com.

- **`hedgewitch`**, the grounds: a rounded briar hedge in Ink with thorns along its crown, under a crescent moon, with a pair of shears in Bone resting open on top and one pressed blossom on its face.

- **`gildframe`**, the gallery: an ornate empty portrait frame in Bone line-work, 0.72 of the slot wide and 1.3 times as tall as it is wide, standing on the ground. It has three borders, a rosette in each corner, a lozenge on each side, a leaf curling from each top corner, a shell crest with five ribs and a finial, and a petal caught on its lower edge.

- **`wyrdleaf`**, the library: an open book in Ink edged with Bone, its pages ruled with faint lines, its lower edge rooting in Bone down into the ground band, and a Leaf thread arcing from one page to the other.

- **`quickening`**, the nursery: an arched window in Bone line-work with a crescent moon in its upper pane, over a sill in Ink. A clay pot on the sill holds a seedling with two Leaf leaves, and a petal rests on the sill beside it; the petal is one of the piece's petals.

- **`muniment`**, the muniment room: a charter in Ink edged with Bone, ruled with nine faint lines, hanging partly unrolled from a Bone rod on a slender stand of two posts on splayed feet. A wax seal in Leaf, glowing, hangs from its foot on a Blossom ribbon, and a petal is caught on its rolled top; the petal is one of the piece's petals.

### Sizes and PNG

- **`gildframe frame --size masthead|social`.** `masthead` (1200 × 300) stays the default, so existing commands and committed mastheads don't change; `social` draws the same layout at 1280 × 640, with the text, moon and petals scaled to it.
- **`--png`** prints PNG instead of SVG, to standard output like the SVG, at the guide's sizes: the masthead at 2400 × 600, the social banner at 1280 × 640. The SVG is checked first, as always ([frame](decisions/frame.md)).
- **PNG is never written to a terminal.** With standard output on a terminal, `--png` and `render` refuse, saying to redirect to a file.

### Exit status

0 when the SVG is written; 2 for a usage error, an invalid palette, a palette missing a role, text that doesn't fit, or art that would fail `check`.
With `--png`, also standard output on a terminal.

### Limits

- Text widths are exact for ASCII in the two faces; a name with other characters is measured as if each were the widest, so it may be refused when it would fit.
- The SVG names Liberation Serif and Liberation Sans, so a viewer without them substitutes; READMEs use the PNG.
- Changing the generator or the seed derivation would move every room's petals, so either change needs its decision record changed.
- Changing a motif's drawing changes its room's committed art, which the room draws again to pick it up.

## `gildframe render`

- **`gildframe render FILE.svg [--scale N]`** renders any SVG to PNG on standard output, `N` times its own size (1 by default).
- **PNG is never written to a terminal.** With standard output on a terminal, `--png` and `render` refuse, saying to redirect to a file.
- **Only the bundled faces.** Liberation Serif (regular and italic) and Liberation Sans (regular), from the same 2.1.5 release `frame`'s metrics were measured from, are compiled into the binary from `fonts/`, with their SIL Open Font Licence beside them.
  Text whose `font-family` list names none of them, nor `serif` or `sans-serif`, asks for a weight of 600 or more, asks for an italic sans face, or uses a character the faces don't have is refused, naming each problem.
  Text with no `font-family` is set in Liberation Serif.
- **No linked images.** An SVG with an `<image>` element is refused, so rendering never reads another file.
- A test holds `frame`'s width tables equal to the bundled faces' own widths.

### Exit status

0 when the PNG is printed; 2 for a usage error, a file that can't be read, SVG that doesn't parse, text the bundled faces can't set, an `<image>` element, or standard output on a terminal.

## `gildframe paint`

- **`gildframe paint TARGET [--palette FILE]`** prints the target's file for the palette (Estate by default) to standard output. Every later target takes the same shape.

- **`--check FILE`** compares a committed file with what `paint` would print, byte for byte. It exits 0 when they match, and 1 when they differ, saying which keys were added, removed or changed where it can read the file (a `json` file's `colors`, a `css` file's `:root` properties, a `kitty` file's settings, a `starship` file's `[palettes.…]` table, or a `noctalia` file's dark variant), or that it differs where it can't.

- **The `json` target** prints `{"name": PALETTE, "colors": {KEY: "#rrggbb", ...}}` with every palette colour, in palette order, values in lowercase hex, two-space indented, ending in a newline.

- **The `css` target** prints a stylesheet of its own: a comment saying it was generated from the palette and mustn't be edited, then one `:root` block with a custom property for every palette colour, `--KEY: #rrggbb;`, in palette order, values in lowercase hex, two-space indented, ending in a newline. A room loads it beside its own stylesheet.

- **The `starship` target** prints a comment saying it was generated, then a `[palettes.PALETTE]` table with `KEY = "#rrggbb"` for every palette colour, in palette order, values in lowercase hex, ending in a newline. Starship can't include another file, so a room adds the table to its own layout, as its build or install puts the layout in place, and selects it with `palette = "PALETTE"`.

- **The `kitty` target** prints a colours file for kitty's `include`: a comment saying it was generated, then one `SETTING #rrggbb` line for each setting the palette's `paint "kitty"` block maps, in the block's order, values in lowercase hex, ending in a newline. The block must map `color0` to `color15`; without them, `paint kitty` exits 2 naming the ones it lacks. A room's other kitty settings stay in its own config, which includes this file.

- **The `noctalia` target** prints a palette in Noctalia's format 2, as its `~/.config/noctalia/palettes/` folder holds: `"version": 2` and a `dark` variant, which Noctalia uses in light mode too, ending in a newline. The variant holds the roles and the `terminal` object in the format's order, whatever the block's, values in lowercase hex. The palette's `paint "noctalia"` block must map every one; without them, `paint noctalia` exits 2 naming the ones it lacks. A room selects the palette with `[theme] source = "custom"` and `custom_palette` set to the file's name.

- **Noctalia's keys** a `paint "noctalia"` block maps are its 15 roles, `primary`, `on_primary`, `secondary`, `on_secondary`, `tertiary`, `on_tertiary`, `error`, `on_error`, `surface`, `on_surface`, `on_surface_variant`, `surface_container`, `outline_variant`, `hover` and `on_hover`; and its terminal colours by their path, `terminal.background`, `terminal.foreground`, `terminal.cursor`, `terminal.cursor_text`, `terminal.selection_bg`, `terminal.selection_fg`, and `terminal.normal.COLOUR` and `terminal.bright.COLOUR` for each of `black`, `red`, `green`, `yellow`, `blue`, `magenta`, `cyan` and `white`.

- **kitty's colour settings** a `paint "kitty"` block may map are `color0` to `color255`, `foreground`, `background`, `selection_foreground`, `selection_background`, `cursor`, `cursor_text_color`, `cursor_trail_color`, `url_color`, `active_border_color`, `inactive_border_color`, `bell_border_color`, `visual_bell_color`, `active_tab_foreground`, `active_tab_background`, `inactive_tab_foreground`, `inactive_tab_background`, `tab_bar_background`, `tab_bar_margin_color`, and `mark1_foreground` to `mark3_background`.

- **A key is the colour's name**, in snake_case for `json` and `starship` (`panel-soft` becomes `panel_soft`) and as it is for `css` (`--panel-soft`), unless the palette renames it. `kitty` and `noctalia` write only the settings their blocks map.

- **The palette's `paint` blocks** rename keys for a target, at most one block per target; [palette.md](palette.md#paint) is its reference.

- **`estate.kdl` renames four in each keyed target:** `bg` for grove, `fg` for bone, `muted` for mist and `blush` for blossom, the keys Hallow's files and vixentec-site's stylesheet use for those jobs. Its `paint "kitty"` block maps kitty's settings as Hallow's kitty config did, with Leaf in the terminal's green slots, `color2` and `color10`, since Sakura Grove has no mint. Its `paint "noctalia"` block makes Leaf the desktop's `primary`, with Grove on it, and gives the terminal the kitty block's colours.

Exit status: 0 when the file is printed or matches; 1 when `--check` finds drift; 2 for a usage error, an invalid palette, two colours with the same key, a `kitty` block missing any of `color0` to `color15`, a `noctalia` block missing a role or terminal colour, or a file `--check` can't read.
