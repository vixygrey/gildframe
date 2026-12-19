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
- **The palette for raster art is its art roles**: `sky-top`, `sky-bottom`, `silhouette`, `ground`, `moon`, `accent` and `petal`, the colours `brief` asks a model for ([brief](decisions/brief.md)). Interface colours, such as cyan or mint, aren't art colours. A palette with none of those roles can't judge raster art, and says so.
- **A pixel is on-palette** when it is within ΔE 8 (CIEDE2000) of an art colour, or of any blend between two art colours mixed in sRGB, as painting and alpha compositing mix them. Pixels at least half transparent aren't judged.
- **Off-palette pixels are grouped** by colour, each group gathering colours within ΔE 8 of its most common one. A group covering at least 1% of the judged pixels is a finding, giving its most common colour, its share of the image, the nearest art colour and how far it is from it, at the first pixel of that colour.
- **What raster can't show is a note on every raster file**: the petal count and where the saturated colour is used are for a person to review.
- **Findings carry a position of either kind**: `line` and `column` in text files, `x` and `y` (pixels from the top left, counting from 0) in raster art. `docs/check.schema.json` describes both, and the text output prints `FILE (x, y):` for raster findings.

### Limits

- Estate changes reach `check` through a Gildframe release; a room pinned to an old release checks against the old palette.
- Text colour and contrast don't depend on installed fonts, because text is never rendered.
- The saturated-colour box is approximate for curves, and only errs toward flagging; a false flag is fixed by making the shape smaller or by not using Crimson there.
- Other saturated colours in art, and the background gradient itself, aren't judged.
- Petals must be marked to be counted; `frame` marks them.
- In raster art, ΔE 8 is clearly visible side by side, so drift smaller than that isn't flagged, and any blend of two art colours passes, including ones the palette doesn't name.
- Raster art is judged per colour, not per shape: a small off-palette shape below 1% passes, and an on-palette colour in the wrong place, such as Crimson as a large fill, isn't caught; the note says a person reviews that.

## `gildframe frame`

### The placeholder masthead

- **`gildframe frame --name NAME --room ROOM --tagline TAGLINE [--seed N] [--palette FILE]`** prints a 1200 by 300 SVG (the master guide's 4:1 masthead) to standard output.
  It never writes a file itself, so it can't overwrite one; people redirect it, for example to `.assets/<room>-masthead.svg`.
  `--size social` and `--png` are [below](#sizes-and-png).
- **The placeholder borrows nothing.** It draws the palette's sky gradient, a Bone moon with its halo on the right, the Ink ground band, five or six drifting petals in the sky between the text and the moon, and the text with its Crimson rule. There is no silhouette; a room's motif is its image-model art.
- **No glyph in the art.** The guide's typography lists the name, room title and tagline; an emoji renders in full colour, off the palette, and differently on every system. The glyph stays in the README title and the GitHub description.
- **Colours come from roles**, so any palette with these roles can frame: `sky-top`, `sky-bottom`, `ground`, `moon`, `title`, `room-title`, `tagline`, `petal` and `accent`. A palette missing one is an error naming it. The petal count follows the palette's `petals` rule, or five without one.
- **The seed comes from the name** unless `--seed N` gives one: each room gets its own stable arrangement, the same input always gives the same SVG, and the SVG records the seed it used. The random numbers come from a small generator in Gildframe, so a dependency update can never move a room's petals.
- **Text widths come from the fonts' published metrics.** Liberation Sans and Liberation Serif are metric-compatible with Arial and Times, so their advance widths for printable ASCII are known exactly; any other character counts as the widest. The Crimson rule takes the tagline's width, and text that would reach the moon or the outer 40 px is an error that says how far over it is.
- The output carries a `<title>` naming the room.
- **`frame` checks its own drawing** with `gildframe check` against the palette it drew with, and refuses to print art that fails, listing the findings. Estate's colours pass; another palette's might not, for example a tagline colour too dark to read on its sky.

### Sizes and PNG

- **`gildframe frame --size masthead|social`.** `masthead` (1200 × 300) stays the default, so existing commands and committed mastheads don't change; `social` draws the same layout at 1280 × 640, with the text, moon and petals scaled to it.
- **`--png`** prints PNG instead of SVG, to standard output like the SVG, at the guide's sizes: the masthead at 2400 × 600, the social banner at 1280 × 640. The SVG is checked first, as always ([frame](decisions/frame.md)).
- **PNG is never written to a terminal.** With standard output on a terminal, `--png` and `render` refuse, saying to redirect to a file.

### Over a room's art

- **`gildframe frame --art FILE`**, with `--name`, `--room` and `--tagline` and `--size` as before, prints PNG: the art, with the placeholder's text layout over it. No sky, moon, ground or petals are drawn; the art has its own. It never writes to a terminal.
- **The art's shape must match.** Art whose aspect ratio is within 1% of the size's (4:1 for the masthead, 2:1 for the social preview) is scaled to the exact size; art of another shape is refused, saying its ratio and the one needed. Nothing is stretched or cropped.
- **The art is drawn first, then a text-only layer over it**, rendered with the bundled faces as `render` does ([frame](decisions/frame.md)), so no image is embedded in SVG and no image file is read by the renderer.
- **Each line of text is measured against the art beneath it.** The line's box runs from its baseline up by the face's ascent and down by its descent (from the bundled faces' `hhea` tables) across its measured width. The worst contrast between the text colour and any pixel in the box must meet WCAG AA: 4.5:1, or 3:1 for large text. Below that, nothing is printed, and the error names each line and its ratio.
- **The result passes `gildframe check`** as raster art against the palette ([check](decisions/check.md)), or isn't printed.

### Exit status

0 when the SVG is written; 2 for a usage error, an invalid palette, a palette missing a role, text that doesn't fit, or art that would fail `check`.
With `--png`, also standard output on a terminal.
With `--art`, also art that can't be read or is the wrong shape, text that can't be read on the art, or a result that fails `check`.

### Limits

- Text widths are exact for ASCII in the two faces; a name with other characters is measured as if each were the widest, so it may be refused when it would fit.
- The SVG names Liberation Serif and Liberation Sans, so a viewer without them substitutes; READMEs use the PNG.
- Changing the generator or the seed derivation would move every room's petals, so either change needs its decision record changed.
- The worst-pixel rule over art is strict: one bright highlight behind a tagline fails it. The fix is in the art or a lighter text colour in the palette, never a shadow or outline, which the master guide's Don't list rules out.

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

## `gildframe brief`

- **`gildframe brief [--brand FILE] --guide FILE [--size masthead|social] [--reference FILE] [--palette FILE]`** prints a plain-text prompt to standard output, ready to paste into an image model.
- **The room** comes from `--brand`, `./.assets/BRAND.md` by default: the **Name** and **Room** rows of its Identity table, and its **Motif.** paragraph. A guide missing one is an error naming it.
- **The rules** come from `--guide`, a local copy of the master guide, quoted as written: its Layout section's `### Masthead and social preview` and `### All pieces` parts, and its Don't list. Without `--guide`, or with a guide missing one of those sections, `brief` stops and says what it needs. Nothing of the guide is copied into Gildframe.
- **One bridging line** precedes the quoted Layout: where it names the manor or the blossom branch, those are the profile's, and the room's own motif takes their place.
- **The colours** come from the palette's art roles (`sky-top`, `sky-bottom`, `silhouette`, `ground`, `moon`, `accent` and `petal`), with their names and hex values, and from its rules: the background gradient, the one saturated colour for small accents, and the petal count. A palette missing one of those roles is an error naming it.
- **The size** is the master guide's: 2400 × 600 for the masthead, 1280 × 640 for the social preview.
- **Art only:** the prompt asks for the text area left empty, with no letters, numbers or emoji anywhere, because Gildframe sets the text afterwards with `frame --art`. The room's glyph isn't in the prompt; the guide's Don't list rules out emoji in art.
- **The style reference** is the image the prompt names to attach, for its painting style, light and mood, not its subject: the file `--reference` gives, or else the profile's own art in vixygrey/vixygrey's `.assets/` (`vixygrey-masthead.jpeg`, or `vixygrey-social-preview.png` for the social preview). Only `--reference`'s path is used, and a path that isn't a file is refused.

Exit status: 0 when the prompt is printed; 2 for a usage error, a `--reference` that isn't a file, a file that can't be read, a brand guide or master guide missing what `brief` needs, or an invalid palette or one missing an art role.

## `gildframe paint`

- **`gildframe paint TARGET [--palette FILE]`** prints the target's file for the palette (Estate by default) to standard output. Every later target takes the same shape.

- **`--check FILE`** compares a committed file with what `paint` would print, byte for byte. It exits 0 when they match, and 1 when they differ, saying which keys were added, removed or changed where it can read the file, or that it differs where it can't.

- **The `json` target** prints `{"name": PALETTE, "colors": {KEY: "#rrggbb", ...}}` with every palette colour, in palette order, values in lowercase hex, two-space indented, ending in a newline.

- **A key is the colour's name in snake_case** (`panel-soft` becomes `panel_soft`), unless the palette renames it.

- **The palette's `paint` block** renames keys for a target, at most one block per target; [palette.md](palette.md#paint) is its reference.

- **`estate.kdl` renames four:** `bg` for nightshade, `fg` for bone, `muted` for mist and `blush` for blossom, so Hallow's keys don't change.

Exit status: 0 when the file is printed or matches; 1 when `--check` finds drift; 2 for a usage error, an invalid palette, or a file `--check` can't read.
