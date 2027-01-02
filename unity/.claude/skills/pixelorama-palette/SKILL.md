---
name: pixelorama-palette
title: Choose, build and repair a palette
description: "Pick a palette that fits the request, build hue-shifted ramps"
# full-description: Pick a palette that fits the request, build hue-shifted ramps, or clean up a sprite whose colours have sprawled. Use when the user asks about colour, wants a specific retro look, or when validate_sprite reports off-palette colours.
---

> **Note from skills-jogo, not from the author:** made for Pixelorama with the community Pixelorama-MCP, which can run code inside the program. Without it, use only the drawing rules in '../pixelorama-regras/rules'. Skip the 'concept' step, which asks an AI for an image.

# Choose, build and repair a palette

Pixelorama does not lock drawing to the active palette. The palette is a
reference and a swatch table; compliance is checked afterwards with
`validate_sprite` and repaired with `remap_to_palette`. That makes cleanup a
deliberate step rather than something the editor does for you.

## Choosing

Match the request, in this order of preference:

1. **The user named a palette or a game.** Use it. `suggest_palette(theme: "…")`
   for a built-in match, `list_palettes` for what is installed, or
   `create_palette(name, colors: [...])` for a list they gave you.
2. **The user described an era.** "8-bit" → PICO-8. "Game Boy" → Game Boy.
   "NES" → build 12–16 colours by hand as 3–4 hues × 4 values.
3. **The sprite is joining an existing project.** `get_palette_colors` on the
   open project and match it exactly. Consistency beats a nicer palette.
4. **Nothing said.** PICO-8. It is 16 colours, forgiving, and reads well.

`list_palettes` tells you what is installed; `suggest_palette(theme: "…")`
returns a role-labelled set you can feed straight into `create_palette`. The
Aseprite pack's 2,000 Lospec palettes are not bundled with this MCP.

## Building ramps

A ramp is one material's run of colours. Build them hue-shifted:

```text
generate_color_ramp(base_color: "#c04030")
```

The result is a five-step ramp (highlight, light, base, shadow, deep shadow)
with the shadows rotated toward blue/purple and the highlights toward
yellow/orange. Add the steps you need to the palette with
`add_palette_color(colors: [...])`.

Three to five steps per material is plenty; more is decisions you will not use.
Reuse steps across materials. Sharing the darkest colour between skin and
leather ties the sprite together and costs nothing.

## Repairing a sprawled palette

Symptom: `validate_sprite` reports off-palette colours, or the sprite has ninety
near-identical browns.

1. **Diagnose:**

   ```text
   get_palette_usage(top: 48, all_layers: true)
   validate_sprite(all_layers: true, palette: "active")
   ```

   `get_palette_usage` gives you the exact histogram. `validate_sprite` tells
   you which pixels are outside the palette and how many unique colours exist.
   There is no automatic ΔE near-duplicate report; compare the top colours by
   eye.

2. **Decide the target palette.** Either the existing one, minus the
   near-duplicates, or a fresh one. Write the final hex list down before you
   snap anything.

3. **Snap the art onto it:**

   ```text
   remap_to_palette(palette_colors: ["#1d2b53", "#7e2553", "…"], layer: "base")
   ```

   This quantizes the whole target cel to the nearest colour in the list. It
   does not take a selection; do it per layer so a merge in one material does
   not silently flatten another.

4. **Re-check.** Run `get_palette_usage` and `validate_sprite` again, then
   `capture_canvas_image`. Merging two colours that were doing different jobs is
   the risk here; look for a form that has gone flat.

**Or start over from the art:** `get_palette_usage` gives you the sprite's own
dominant colours; turn that list into a palette with
`create_palette(name, colors: [...])`. This is the closest equivalent to
the extract workflow, useful when the sprite came from a full-colour
reference and never had a curated palette.

## Contrast

Value contrast carries readability, not hue contrast. Check by running
`adjust_hsv(saturation: 0)` on a duplicate layer — if the shapes stop reading
in greyscale, the palette's values are too close, and no amount of hue will fix
it. Delete the duplicate afterwards.

## Related

[Rules: palette and colour](../pixelorama-regras/rules/01-palette-and-color.md),
[shading and light](../pixelorama-regras/rules/02-shading-and-light.md),
[colour for pixel art](../pixelorama-regras/rules/20-color-for-pixel-art.md),
[limited and platform palettes](../pixelorama-regras/rules/21-limited-and-platform-palettes.md).
Tool recipes: [compatibility guide](../pixelorama-regras/README.md#pixelorama-mcp-compatibility-guide).
