---
name: pixelorama-fix
title: Fix or iterate on existing art
description: "Change a sprite that already exists — the user's own work or your earlier output"
# full-description: Change a sprite that already exists — the user's own work or your earlier output — without destroying what is already right. Use for edits, touch-ups, style corrections and "make it more X" requests.
---

> **Note from skills-jogo, not from the author:** made for Pixelorama with the community Pixelorama-MCP, which can run code inside the program. Without it, use only the drawing rules in '../pixelorama-regras/rules'. Skip the 'concept' step, which asks an AI for an image.

# Fix or iterate on existing art

Editing someone's work has a failure mode that drawing from scratch does not:
breaking something that was already correct. The whole procedure is built around
not doing that.

## Procedure

### 1. Understand what is there before changing it

```text
list_canvases
describe_canvas
get_layers
capture_canvas_image(scale: 1)
```

For a targeted edit, also `get_region` on the region. You cannot edit pixels
precisely from a description.

**Never assume layer names, frame counts or the palette.** Drawing into the
wrong layer is the most common way an agent damages someone's file. Pixelorama
has no `group/child` path through the MCP, so duplicate layer names are
ambiguous; use the stable layer ID from `get_layers`.

### 2. Say what you are about to change

For anything beyond a small touch-up, state the plan in one line and let the
user stop you. Especially before: changing the palette (`remap_to_palette`),
resizing the canvas (`scale_canvas`), merging layers (`merge_layers`), or
editing a layer you did not create.

### 3. Scope the edit as tightly as you can

- Target a **layer** and **frame** explicitly on every call.
- Target a **region** with `get_region` and `draw_pixels_fast`, so only the
  rectangle you read is written back.
- Use a **selection** only where the tool honours it: `transform_selection`,
  `apply_gradient`, `apply_dithering`. `color_replace`, `remap_to_palette`,
  `adjust_hsv` and most draw tools work on the whole cel.
- For a region-limited recolour, either use `color_replace` per exact colour or
  write a small `eval_gdscript` pass that checks a selection mask.

Scoping is cheaper than repairing.

### 4. Make the change in one call

One `batch_commands` with all its operations, or one `draw_pixels_fast`. That is
one Ctrl+Z for the user if they dislike it. Describe the change in your reply
instead of relying on an undo label.

For a pixel-level fix, edit the text, not coordinates:

```text
get_region(x: 12, y: 8, width: 10, height: 6, layer: "base", frame: 2)
```

Change only the cells that are wrong, then send the same region back as a flat
`draw_pixels_fast` array at that origin. Only that rectangle is touched. Decide
per cell whether transparent means "erase" (`#00000000`) or "leave alone" (omit
it). Keep the same colours between reads so a glyph does not change meaning.

### 5. Verify what actually changed

There is no native diff tool. Snapshot the layer before editing:

```text
duplicate_layer(index: "base")
# get_layers now shows the duplicate; use its stable ID or new name
set_layer_name(index: "<duplicate id or name>", name: "snapshot-base")
set_layer_visibility(index: "snapshot-base", visible: false)
```

After the edit, compare the edited cel against `snapshot-base` with the
`eval_gdscript` recipe in [compatibility guide](../pixelorama-regras/README.md#diff-an-edit).
It returns `changed` and `bounds`. If you edited the hand and the bounds span
the whole sprite, something else moved. Delete the snapshot when done.

A capture shows you the result; the diff shows you the *change*, including the
parts you did not intend.

### 6. Validate and report

```text
validate_sprite(all_layers: true, frame: 2, palette: "active")
```

Report what changed and what you deliberately left alone.

## Interpreting vague requests

| Request | Usually means |
|---------|---------------|
| "more contrast" | Widen the value range of the ramps, not the hue |
| "cleaner" | Remove strays (`clean_isolated_pixels`), even out line runs, merge near-duplicate colours |
| "more detail" | Usually wrong at small sizes — ask what should read better |
| "pop more" | Contrast against the background, or a brighter accent |
| "less flat" | Shading exists but does not hue-shift, or has no light direction |
| "muddy colours" | Too many near-duplicates — `get_palette_usage` + `remap_to_palette` |
| "add a label / score / title" | `draw_text`; draw on a scratch layer and read its `bounding_box` before the final placement |
| "closer to the reference / concept" | Hide the reference layer, capture, list the three to five largest mismatches, fix only those |
| "off / uncanny" | Run `pixelorama:review`; name the specific cause |

Reflect your reading back before acting on it. "More detail" on a 16×16 sprite
usually means the sprite needs to be bigger, and that is worth one question.

## What not to do

- Do not redraw a sprite from scratch because it is easier than editing it,
  unless the user asked for that.
- Do not "improve" things nobody mentioned.
- Do not widen the palette without saying so. Pixelorama will not stop you;
  `validate_sprite` will.
- Do not flatten, resize or re-index without being asked.

## Related

`pixelorama:review`, [rules: core principles](../pixelorama-regras/rules/00-core-principles.md),
[generated-art tells](../pixelorama-regras/rules/92-generated-art-tells.md) for what makes art
read as machine-made, and the subject file for the part you are fixing (the
*Subject rules* table in `pixelorama:studio`) — "fix the hands" starts at
[rules/34-hands-and-feet.md](../pixelorama-regras/rules/34-hands-and-feet.md).
Tool recipes: [compatibility guide](../pixelorama-regras/README.md#pixelorama-mcp-compatibility-guide).
