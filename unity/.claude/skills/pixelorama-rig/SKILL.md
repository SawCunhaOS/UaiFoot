---
name: pixelorama-rig
title: Rig a character for animation
description: "Split a character onto named layers — head, torso, arms"
# full-description: Split a character onto named layers — head, torso, arms, legs — so it can be animated by moving cels instead of redrawing pixels. Use before animating anything, or when limbs are baked into one layer.
---

> **Note from skills-jogo, not from the author:** made for Pixelorama with the community Pixelorama-MCP, which can run code inside the program. Without it, use only the drawing rules in '../pixelorama-regras/rules'. Skip the 'concept' step, which asks an AI for an image.

# Rig a character for animation

Pixels baked into a single layer cannot be animated without redrawing them. Rig
first; separating a finished sprite later is more work than building it split.

## The standard rig

Bottom to top, so nearer parts draw over farther ones:

```text
arm-near     ← camera-side arm
leg-near
head
torso
arm-far      ← partly hidden by the torso; this is what sells depth
leg-far
shadow       ← ground contact, if the style has one
```

Add `weapon`, `cape`, `hair-front`, `hair-back` as the design needs. Keep names
stable — every later call refers to them by name.

Two limbs with the same name make later calls ambiguous. Pixelorama does not
support `group/child` paths through the MCP, so do not rely on groups for rig
targeting: give every layer a unique name and keep the stack flat.

## Building it fresh

One `batch_commands` call, one undo step. Layers are added bottom-to-top:

```json
{
  "operations": [
    { "tool": "add_layer", "params": { "name": "shadow" } },
    { "tool": "add_layer", "params": { "name": "leg-far" } },
    { "tool": "add_layer", "params": { "name": "arm-far" } },
    { "tool": "add_layer", "params": { "name": "torso" } },
    { "tool": "add_layer", "params": { "name": "head" } },
    { "tool": "add_layer", "params": { "name": "leg-near" } },
    { "tool": "add_layer", "params": { "name": "arm-near" } }
  ]
}
```

Then draw each part on its own layer from the start.

`create_layer_group` can make a visual folder, but the MCP cannot move an
existing layer into it. If the user wants groups, treat them as organisation
for later hand-editing and keep the rig flat for tool calls.

## Splitting an existing sprite

When the art is already baked into one layer:

1. `describe_canvas` and `get_layers` to see what you have. Use
   `get_region(x, y, width, height, layer: "base")` to find exact part
   boundaries. Guessing at coordinates here is how limbs get clipped.

2. Create the rig layers (above).

3. For each part, copy the source region into the target layer. There is no
   blit operation; read the region as hex and re-emit only non-transparent cells:

   ```js
   // get_region returns a 2D matrix of hex strings
   const source = await get_region({ x: 12, y: 4, width: 8, height: 8, layer: "base" });
   const data = [];
   source.grid.forEach((row, dy) => {
     row.forEach((color, dx) => {
       if (color.endsWith("00")) return; // skip transparent
       data.push(12 + dx, 4 + dy, color);
     });
   });
   // draw_pixels_fast({ data, layer: "head", frame: 0 })
   ```

4. Clear the copied region from the original layer, or rename the original to
   `flat-original` and hide it. **Prefer hiding** — if a boundary was wrong you
   want the original still there:

   ```text
   set_layer_name(index: "base", name: "flat-original")
   set_layer_visibility(index: "flat-original", visible: false)
   ```

5. `capture_canvas_image` with the original hidden. The sprite should look
   unchanged. If a limb lost pixels, the boundary was wrong.

## Overlap matters

A limb needs a pixel or two of overlap with the torso, or a gap appears the
moment it rotates. Copy generously and let the stacking order hide the excess.

## Then

`pixelorama:animate`.

## Related

[Rules: layers and rigging](../pixelorama-regras/rules/06-layers-and-rigging.md),
[silhouette and form](../pixelorama-regras/rules/03-silhouette-and-form.md),
[anatomy and pose](../pixelorama-regras/rules/31-anatomy-and-pose.md) for where the joints really
are. Tool recipes: [compatibility guide](../pixelorama-regras/README.md#pixelorama-mcp-compatibility-guide).
