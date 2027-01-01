# Surface detail

For wood, metal or stone as such, use a texture: `textures.md` is faster and looks better. This page is for relief that follows the shape: a carved emblem, dents in one place, boards of different heights.

**Model the detail in a second, dense script** and bake it onto the asset:

1. Start from a copy of the first script, so that both have the same size and place. Add the relief: thin sheets with `noise()` just above each face, long in the direction of the grain, 0.5 to 1 mm deep, with small color differences between boards.
2. `meshmind:sculta_prototype_to_blender` with `blend_in` and `blend_out` on the `.blend` of the asset and `name: "SM_Name_high"`.
3. `meshmind:bake_pbr_maps` with `high_object: "SM_Name_high"`. `cage_extrusion` has to be larger than the relief and smaller than the gap to the next part: 0.002 to 0.005 for furniture.
4. Open the `_N.png`. Flat blue means the rays did not reach the detail; stains of another part mean the cage is too large.

The high mesh stays in the `.blend` and is never exported. In Sculta 0.6.0, `noise()` goes from 0 to 1 and a list holds up to 512 items: split a large surface into several sheets.
Do not promise grain and deliver a flat color: say which of the two was done.
