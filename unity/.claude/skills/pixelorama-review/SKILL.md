---
name: pixelorama-review
title: Review a sprite before calling it done
description: "Run the mechanical checks and the by-eye checks, then report what you found"
# full-description: Run the mechanical checks and the by-eye checks, then report what you found with evidence instead of declaring success. Use before finishing any pixel-art task, and when the user asks "is this good" or "why does this look off".
---

> **Note from skills-jogo, not from the author:** made for Pixelorama with the community Pixelorama-MCP, which can run code inside the program. Without it, use only the drawing rules in '../pixelorama-regras/rules'. Skip the 'concept' step, which asks an AI for an image.

# Review a sprite before calling it done

"Done" is a claim. This is how you earn it.

## Procedure

### 0. Cold read

Before you look at the brief again: `capture_canvas_image(scale: 1)`, and write
one sentence on what the picture shows to someone who was never told, plus the
three things the eye lands on first. If that sentence does not name the subject,
or misses a part the brief makes central, the sprite fails review whatever
`validate_sprite` says. Squint at the same preview for value: the subject's lit
side should be among the lightest values and its core shadow among the darkest;
everything in the bottom third reads as murk.

### 1. Mechanical checks

```text
validate_sprite(all_layers: true, all_frames: true, palette: "active")
```

Reports enclosed transparent holes, isolated stray pixels, unique colour count,
bounding boxes, and palette compliance — each with a location where one exists.

Fix every **error**. For each **warning** you do not fix, have a reason and say
it.

Pixelorama-MCP has no `expect` block, no `layerFrames` check, and no
`mustNotOverlap`. Substitute:

- **Layer/frame coverage:** `get_frames` + `get_animation_tags`, then list any
  untagged range yourself.
- **Overlap:** `get_layer_markers(layer: "sword", frame: 2)` and
  `get_layer_markers(layer: "head", frame: 2)`, then intersect the coordinate
  sets. A shared coordinate is a collision.
- **Palette:** pass `palette: "active"` or `allowed_colors: [...]`.

Do not claim a check you did not run.

### 2. Look at it

```text
capture_canvas_image(scale: 1)
```

Work down [rules/07-review-checklist.md](../pixelorama-regras/rules/07-review-checklist.md):

- **Silhouette** — recognisable as one flat shape?
- **Value contrast** — would it survive desaturation?
- **Light** — one direction, everywhere?
- **Ramps** — do shadows hue-shift, or are they just darker?
- **Lines** — even runs, no doubled pixels?
- **Outline** — one style, applied consistently?
- **Banding** — long parallel stripes of adjacent ramp steps?
- **Detail placement** — spent on the face and weapon, not the boots?

If the sprite was drawn from a reference, hide the reference layer
(`set_layer_visibility`) and capture again. A mismatch the PixelSpec lists as a
deviation is a decision; any other large one — a limb in a different place, a
silhouette that lost its defining shape — is a finding.

### 3. Look closely at anything that felt off

```text
get_region(x: 8, y: 10, width: 16, height: 12, layer: "base", frame: 0)
```

This is where you find the pixel one row too low and the line run of 3 in a
sequence of 2s. If step 2 left you with "something is wrong but I cannot say
what", this is the step that names it.

### 4. For animation

```text
export_animation(mode: "spritesheet", prefix: "walk", columns: 8, exact_path: "/tmp/walk-strip.png")
```

Volume consistent? Height consistent? Does it loop? Do contact poses hold
longer? Is there anticipation before strong actions?

Then check the in-betweens one at a time against their neighbours:
`get_region` on frame `i-1`, `i`, `i+1`, or turn on `set_onion_skinning` and
capture. Ghosts of the neighbours show whether the spacing eases or jumps, and
whether a limb changed length on the way — both invisible in a filmstrip.

### 5. Report

State what you checked, what you found, and what you chose not to change:

> Validated clean. Silhouette reads at 1×; value contrast holds desaturated.
> Two compromises: the plume colour snapped from `#e04a6a` to `#ff77a8` because
> PICO-8 has nothing closer, and the far arm is 2px thick rather than 3 to keep
> the silhouette from fusing with the torso.

A user can act on a stated compromise. They cannot act on one you hid.

## When the user asks "why does this look off"

Run the same checks, then name the specific cause rather than listing
possibilities. The usual answers, in order of frequency: too many colours, flat
shading, semi-transparent pixels, mushy silhouette, uniform animation timing.

## Related

[Rules: review checklist](../pixelorama-regras/rules/07-review-checklist.md), and every other rule
it points at; [generated-art tells](../pixelorama-regras/rules/92-generated-art-tells.md); and the
*Subject rules* table in `pixelorama:studio` for what was drawn.
Tool recipes: [compatibility guide](../pixelorama-regras/README.md#pixelorama-mcp-compatibility-guide).
