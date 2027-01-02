# Clothing textures in three styles

The first use downloads the texture tool, about 90 MB. Ask the user together with the sheet, not in the middle of the work.

Made with **MaterialCraft**, from ArtCraft: free, no AI, no input pictures. This page helps to choose a recipe, size it on the garment and keep it readable from far. The user chooses the style; none is the default.

**Contents:** recipes, how to go more realistic, cartoon or wild, color, UV, distance and LOD, licenses, what is missing.

Marks: **[source]** read in documentation, **[measured]** by us, **[practice]** common in the trade, **[proposal]** ours, **[untested]**.

## Recipes

Pass the name in `material` of `meshmind:texture_create`. The size is the meters that one repetition covers. [proposal]

| Style | `material` | What it is | Size |
| :-- | :-- | :-- | :-- |
| Realistic | `denim` | 3/1 twill: dark warp over three light threads, uneven yarn, fading | 0.20, larger than real, to survive the bake. Real size: 0.06 |
| | `knit` | Rows of "V" with twisted yarn and pilling | 0.10 |
| | `leather` | Two sizes of grain, creases, rubbed places | 0.12 |
| | `velvet` | Soft pile leaning in patches. Needs sheen in the engine to be convincing | 0.20 |
| | `brocade` | Flowers of metallic thread on satin | 0.24 |
| Cartoon | `toon_cloth` | Three flat tones, and brush strokes that hint at the weave in a few places | 0.30 |
| | `toon_knit` | Large stitches with a dark outline and one stroke of light | 0.24 |
| | `toon_leather` | Flat tones, few drawn cracks with a light lip | 0.40 |
| Wild | `galaxy` | Clouds and stars that glow | 0.50 |
| | `op_art` | Checks that swell and sink on a flat surface | 0.40 |
| | `holo_scales` | Metallic scales, each with its piece of the rainbow | 0.20 |
| | `magma` | Dark plates with fire in the seams, which glows | 0.40 |
| | `patchwork` | Sixteen patches with different patterns, sewn by hand | 0.60 |

At 512, a texture took 10 to 41 s and its picture 8 to 34 s; `denim` at 1024 took 156 s and 38 s. On 2 processor cores, without a video card. [measured] So try at 512, and make 1024 once, after the user agrees.

## Which way to go

**More realistic**

- Vary three things at three sizes: the thread, the hand (fading, pilling) and the garment (dirt at the hem, shine at the elbow). A texture with only the thread looks like wallpaper. [practice]
- Differences in roughness say more than differences in color: rubbed leather shines, new denim does not. [practice]
- The third size does not repeat, so it does not belong in the tile: paint it in the unique map of the garment.
- `wear` near 0.2 is new, 0.5 used, 0.9 old. [proposal]

**More cartoon**

- Two or three tones for a matte cloth, without soft gradients; shiny cloth has smaller and brighter lights, tinted with the color of the cloth and not white. [source: art guide of Pocket Worlds, one studio and one style]
- **Leave places with nothing.** Detail on a third of the surface reads better than detail everywhere. [practice]
- The shadow changes hue as well: ours leans to violet. [proposal]
- Threads much larger than real, and the same roughness on the whole piece. [proposal]

**More wild**

- Break one rule and keep the others: impossible colors on a believable weave, or a normal color on an impossible material. All at once is noise. [proposal]
- Rainbows: `a + b * cos(2 pi (c t + d))` for each channel. With a whole `c` it repeats without a seam. [source: Inigo Quilez, for the formula]
- **Glow goes only in the thin part:** seams, stars, edges. In a large area it hides the drawing. [practice]
- A real hologram changes with the angle, and a texture cannot do that. `holo_scales` is a still picture of one: for the real effect, use the iridescence of the engine's material, if it has it.
- Drawings with a direction, such as `op_art`, cross UV seams badly. Hide the seams or use them on flat pieces.
- Strong flicker of light can harm people with photosensitive epilepsy: do not animate `op_art` or the glow with fast flashes.

## Color

`color` is the main color. In `patchwork` and `holo_scales` it moves the whole rainbow around it; in `magma` and `galaxy` it is the color of the light; in `op_art`, one of the two colors. `brocade` keeps the gold thread. `seed` draws another one, except in `op_art` and `holo_scales`, which are always the same.

Agree on it in words and hex, and show the picture: light and dark parts keep their distance, so a very light color leaves little room for highlights.

## UV and direction

- The pattern repeats without a seam in both directions. [measured: the step at the border is never larger than the steps inside]
- `meshmind:material_from_textures` places it by meters, not by the UV of the garment, and the bake moves it to the final UV. The size stays right after `meshmind:uv_unwrap_and_pack`. [measured on three sleeves]
- **Keep the `texture_direction: "vertical"`** that `meshmind:texture_create` returns and, if needed, pass `along`. The length of the cloth runs up the image. Without it, the stitches of our test sleeve lay sideways.
- Sleeve, body and collar have different directions: one material for each, or each cut as a separate object.
- A square of `patchwork` does not know where the garment ends. Use `offset_m` to choose which patch is in front.

## Distance and LOD

**LODs of the mesh share the same texture.** Three sleeves went from 5,244 to 2,622 and about 1,050 triangles with the same UV layout, one material and no visible change in the pattern. [measured, without a skeleton] Make the LODs after the bake.

**The texture has its own levels**, the mipmaps, which the engine makes on import: leave them on. The mean color of the 13 does not change from level to level, so the garment does not get lighter or darker when it moves away. [measured]

Below about 2 pixels, a detail turns into noise. For a 1080p screen with a vertical view of 60 degrees [calculated]:

| Detail | Size | Visible until | Density the bake needs |
| :-- | :-- | :-- | :-- |
| Thread of `denim` | 0.5 mm | 0.2 m | 43 px/cm |
| Twill line of `denim`, grain of `leather` | 1.9 mm | 0.9 m | 11 px/cm |
| Stitch of `knit` | 6 mm | 3 m | 3.2 px/cm |
| `holo_scales` | 12 mm | 6 m | 1.6 px/cm |
| Stroke of `toon_cloth` | 19 mm | 9 m | 1.1 px/cm |
| Stitch of `toon_knit` | 30 mm | 14 m | 0.7 px/cm |
| Patch of `patchwork` | 150 mm | 70 m | 0.1 px/cm |

- **Real-size denim did not survive the bake:** at 1024 for a sleeve, its lines became noise. At 0.20, about three times larger, it read as denim, so that is the default. [measured] For a real weave from close, keep the thread in a **detail map** of the engine, fading it out with distance, and bake only color and wear.
- `denim` keeps 86% of its contrast while its lines exist and 31% one level later: beyond that it is a flat blue. `velvet`, `leather` and `toon_leather` hardly change. [measured] It is the natural result, not a defect.
- The normal map also gets flat with distance: `knit` and `leather` look smoother and shinier than they should. Raise the roughness a little in the material of the last LODs, or use the correction of the engine if there is one. [practice]
- Last LODs: remove the detail map and the normal, and use a smaller texture. Keep the color.
- Glow is lost at a distance too: the lines of `magma` get thin and dim. For something that must be seen from far, use a larger size.

## Glow, sheen and transparency

- `galaxy` and `magma` also write `emissive`. In glTF it goes from 0 to 1, and `KHR_materials_emissive_strength` multiplies it. [source] The bake of MeshMind does not carry it yet: connect it in the engine by hand, and note that it uses the UV of the tile, not the one of the garment.
- MaterialCraft has outputs for sheen, opacity and anisotropy. [source: its list of nodes] No recipe here uses them.

## Licenses

- **MaterialCraft:** MIT or Apache-2.0, free for commercial use. [source] What it exports from our graphs belongs to who made it.
- **The recipes** were written for MeshMind and have its license. No graph, picture or code of others was copied. Articles were read for ideas and formulas; those without a stated license had no code reused.
- Patterns of a brand (monograms, a registered check or tartan) are not free, even drawn from zero. Do not copy them.

Sources, read in December 2026: [MaterialCraft](https://github.com/storytold/materialcraft), [cosine palettes](https://iquilezles.org/articles/palettes), [art guide of Pocket Worlds](https://github.com/pocketzworld/creator-docs/blob/main/pages/learn/designer-resources/artguides/material.md), [emissive strength in glTF](https://github.com/KhronosGroup/glTF/blob/master/extensions/2.0/Khronos/KHR_materials_emissive_strength/).

## Not done yet

- No recipe for lace, silk, felt, embroidery or single stitches along a seam.
- Not seen in Unity or Unreal, nor on a character that moves. The LOD test had no skeleton.
- TextureCraft, for painting the unique layer by hand, was not run in this study. [untested]
