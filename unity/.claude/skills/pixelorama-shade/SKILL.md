---
name: pixelorama-shade
title: Shade a sprite
description: "Add light and shadow with proper hue shifting, one step at a time"
# full-description: Add light and shadow with proper hue shifting, one step at a time, so the sprite gains form without gaining the flat-luminance look that marks generated pixel art. Use when flat art needs volume.
---

> **Note from skills-jogo, not from the author:** made for Pixelorama with the community Pixelorama-MCP, which can run code inside the program. Without it, use only the drawing rules in '../pixelorama-regras/rules'. Skip the 'concept' step, which asks an AI for an image.

# Shade a sprite

Flat shading — the same hue, darker — is the clearest signal that a sprite was
made by moving a brightness slider. Real shading shifts hue.

## The rule

- **Shadows** rotate toward blue/purple and desaturate slightly.
- **Highlights** rotate toward yellow/orange and saturate slightly.

`generate_color_ramp` implements this. Use it instead of choosing darker hex
values yourself:

```text
generate_color_ramp(base_color: "#c04030")
```

The result is a five-step ramp: highlight, light, base, shadow, deep shadow.

## Procedure

1. **Fix the light direction** and state it. Upper-left is the safe default. It
   does not move again — not across the sprite, not across animation frames.

2. **Confirm the flat art is right first.** `capture_canvas_image`. Shading a
   bad silhouette wastes the effort.

3. **One shadow step.** Select the region away from the light with
   `select_rect`, then either:

   ```text
   color_replace(old_color: "#c04030", new_color: "#7a2430", layer: "base")
   ```

   for a flat colour mass, or `remap_to_palette` with the two-step ramp if the
   whole cel should move. For a shape that must follow a form the selection
   tools cannot describe, draw the shadow shape directly with
   `draw_pixels_fast` / `draw_path`.

   `adjust_hsv(value: 0.8, layer: "base")` darkens the whole cel but does not
   hue-shift it; use it only as a quick preview, not as the final shade.

4. **Look.** `capture_canvas_image`. Does it read as volume, or as a stain? A
   shadow that follows the form's cross-section reads; one that follows the
   outline does not.

5. **One light step**, on the side facing the light: `color_replace` the base
   with the ramp's light step.

6. **Look again.** Most sprites are finished here.

7. **Only if it needs it**: a deep shadow in occluded crevices, a specular
   highlight of one or two pixels on the hardest material, or reflected light —
   a faint cool step on the shadow side's outer edge, which makes metal read as
   metal.

Selection caveat: `color_replace`, `adjust_hsv` and `remap_to_palette` work on
a whole cel, not a selection. Use them per layer, or use `eval_gdscript` for a
region-limited pass. Do not claim a selection clipped a recolour when it did
not.

## Ramps

If you will shade a material more than once, put its ramp in the palette:

```text
generate_color_ramp(base_color: "#c04030")
add_palette_color(colors: ["#e88a7a", "#c04030", "#7a2430", "#4a1620"])
```

Then draw with ramp entries directly. Reuse the darkest step across materials —
it ties a sprite together and costs no palette slots.

## Dithering

Only on 32px+ and only in large flat areas. Use `apply_dithering` with two
adjacent ramp steps and a `bayer_50` pattern; stop if it reads as noise. See
[rules/02-shading-and-light.md](../pixelorama-regras/rules/02-shading-and-light.md).

```text
apply_dithering(x: 8, y: 12, width: 16, height: 8, color1: "#7a2430", color2: "#c04030", pattern: "bayer_50", layer: "shading")
```

## Checks

- Is the light in exactly one place?
- Do the shadows hue-shift, or are they the same hue darker?
- Any banding — long parallel stripes of adjacent steps?
- Any semi-transparent pixels? (`validate_sprite` will tell you.)
- Did a full-cel recolour touch a layer you meant to leave alone?

## Related

[Rules: shading and light](../pixelorama-regras/rules/02-shading-and-light.md),
[palette and colour](../pixelorama-regras/rules/01-palette-and-color.md),
[hard materials](../pixelorama-regras/rules/22-materials-hard.md),
[soft materials](../pixelorama-regras/rules/23-materials-soft.md),
[lighting scenarios](../pixelorama-regras/rules/24-lighting-scenarios.md),
[3D forms](../pixelorama-regras/rules/72-3d-forms.md).
Tool recipes: [compatibility guide](../pixelorama-regras/README.md#pixelorama-mcp-compatibility-guide).
