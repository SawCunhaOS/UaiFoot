---
name: pixelorama-draw
title: Draw a sprite
description: "Draw a sprite from silhouette to finished pixels, in the order that catches"
# full-description: Draw a sprite from silhouette to finished pixels, in the order that catches mistakes while they are still cheap — block in, check the silhouette, shade, outline, verify. Use for the main body of any drawing task.
---

> **Note from skills-jogo, not from the author:** made for Pixelorama with the community Pixelorama-MCP, which can run code inside the program. Without it, use only the drawing rules in '../pixelorama-regras/rules'. Skip the 'concept' step, which asks an AI for an image.

# Draw a sprite

The order matters more than the technique. Detail added before the form is right
just makes the wrongness harder to see and more expensive to fix.

## Procedure

### 1. Look before you draw

`list_canvases`, then `describe_canvas`, `get_layers`, `get_frames`. You need
the real layer names, frame count and palette. Do not assume them — a wrong
layer name means drawing into the user's finished art.

If `pixelorama:concept` produced a PixelSpec, it is the plan: its landmarks and
bounding boxes are where the shapes go, its palette mapping is which colour
each mass gets, its deviations are what you leave out. When a reference layer
exists, you are drawing over it — the steps below are the same, and step 3
gains a comparison.

Then read the subject rules for what you are drawing — the table in
`pixelorama:studio` under *Subject rules* names them. A hand, a face, a horse,
an isometric crate or a waterfall each has its own file with size budgets and
grid templates. A template is a starting point you adapt to the pose rather than
inventing the shape from nothing.

### 2. Block in the silhouette

One flat colour, no detail. Target the `base` layer. Everything in one
`draw_pixels_fast` call.

For anything up to about 32×32, write it as a **grid**: one character per
pixel, so you see the whole silhouette while you write it instead of finding
out afterwards what a stack of ellipses and rects added up to.

```js
// 12×6 silhouette at x=8, y=10
const rows = [
  "....OOOO....",
  "..OOOOOOOO..",
  ".OOOOOOOOOO.",
  "OOOOOOOOOOOO",
  "OOOOOOOOOOOO",
  ".OOOOOOOOOO.",
];
const legend = { O: "#5f574f", ".": "#00000000" };
const origin = { x: 8, y: 10 };

const data = [];
rows.forEach((row, dy) => {
  [...row].forEach((ch, dx) => {
    const color = legend[ch];
    if (color === undefined) throw new Error(`unknown glyph ${ch}`);
    data.push(origin.x + dx, origin.y + dy, color);
  });
});
// draw_pixels_fast({ data, layer: "base", frame: 0 })
```

Every row must be the same width, and unknown glyphs should be rejected rather
than guessed. A `.` cell is sent as `#00000000` **when it should erase**; omit
transparent cells entirely when you only want to stamp over existing art.
`draw_pixels_fast` takes one layer and one frame per call, so name `layer` and
`frame` on every call.

Bigger sprites: one grid per body part or per layer, each at its own `x`/`y` —
long rows of identical characters are where a model miscounts. If you build the
art with a script, let the script emit the flat `[x,y,color,...]` array and send
that; do not paste a huge array into prose.

Shapes are still the right tool for big regular forms — a sky gradient, a
floor, a 40-pixel circle. Batch them:

```json
{
  "operations": [
    { "tool": "draw_ellipse", "params": { "cx": 16, "cy": 7, "rx": 4, "ry": 4, "color": "#5f574f", "layer": "base" } },
    { "tool": "draw_rect", "params": { "x": 11, "y": 12, "width": 10, "height": 10, "color": "#5f574f", "layer": "base" } }
  ]
}
```

Batch aggressively. One `batch_commands` call is one undo step for the user;
forty separate calls are forty. See
[rules/03-silhouette-and-form.md](../pixelorama-regras/rules/03-silhouette-and-form.md).

### 3. Check the silhouette immediately

```text
capture_canvas_image(scale: 1)
```

Ask yourself the only question that matters here: **is it recognisable as one
flat shape?** If not, fix it now. Shading a bad silhouette is wasted work.

Watch for: symmetry that reads as a statue, tangents where an arm fuses into the
torso, limbs all the same thickness.

With a reference, a normal capture blends the reference into the art. Instead,
toggle the reference layer's visibility (`set_layer_visibility`) and capture
with it off; compare that read against the reference. Name the three to five
largest mismatches (silhouette, proportion, pose, where the colour masses sit),
fix only those in one call, then look again. Stop when what is left is a
deviation the PixelSpec lists. This loop repeats after materials and after
shading: the reference is a check on every stage, not only the first.

### 4. Separate the materials

Replace regions of the blockout with each material's base colour — skin, metal,
leather, cloth. Still flat. Still one `batch_commands` or `draw_pixels_fast`
call.

### 5. Shade

See `pixelorama:shade`. One shadow step, look, one light step, look. Stop there
unless the sprite is 32px+ and genuinely needs more.

### 6. Outline

Pick one style from
[rules/04-outlines-and-edges.md](../pixelorama-regras/rules/04-outlines-and-edges.md) and apply
it consistently. Selective outlining — outside only — is usually right.
`apply_outline` does the mechanical part:

```text
apply_outline(color: "#1d2b53", thickness: 1, inside: false, layer: "base")
```

`inside: false` grows the shape by a pixel; `inside: true` recolours its edge
and keeps the size. Hand-place where you want the outline broken. Pixelorama's
outline tool is 4-connected; check the diagonals with `get_region` if square
corners matter.

### 6b. Text, if the art has words

`draw_text` lays out a string from a bitmap font and draws it in the same batch
as everything else:

```text
draw_text(text: "LV 3", x: 8, y: 2, scale: 1, color: "#ffffff", layer: "ui")
```

It returns a `bounding_box` and resolved metrics. There is no measure-only mode;
to centre a label, draw it on a scratch layer, read the box, then undo or clear
the scratch layer and redraw at the corrected position.

### 7. Verify precisely

```text
get_region(x: 8, y: 10, width: 12, height: 6, layer: "base", frame: 0)
```

The matrix is where you catch the pixel one row too low and the line run of 3
in a sequence of 2s. A preview cannot show you those.

To fix what it shows, edit the region's hex matrix or re-emit the rows as a
flat `draw_pixels_fast` array at the same origin. Only the region you send is
touched. Keep the same legend between reads so glyph meanings do not change.

### 8. Validate and report

```text
validate_sprite(all_layers: true, frame: 0, palette: "active")
```

Fix every error. Report warnings you chose not to fix, with the reason.

## Batching rules

- Ops run in array order, so paint fills before outlines and outlines before
  highlights.
- Keep the palette open but do not pretend it locks drawing. After a drawing
  pass, run `remap_to_palette` on the layer if the palette is meant to be
  strict.
- Use `save_project` before long experiments; undo history is not a backup.
- A `draw_pixels_fast` call is one undo entry. `batch_commands` is one undo
  entry. Prefer both over dozens of single-pixel calls.

## Related

[Rules: core principles](../pixelorama-regras/rules/00-core-principles.md),
[shading and light](../pixelorama-regras/rules/02-shading-and-light.md),
[silhouette and form](../pixelorama-regras/rules/03-silhouette-and-form.md),
[outlines and edges](../pixelorama-regras/rules/04-outlines-and-edges.md),
[lines and curves](../pixelorama-regras/rules/10-lines-and-curves.md),
[clusters and noise](../pixelorama-regras/rules/11-clusters-and-noise.md).
Tool recipes: [compatibility guide](../pixelorama-regras/README.md#pixelorama-mcp-compatibility-guide).
