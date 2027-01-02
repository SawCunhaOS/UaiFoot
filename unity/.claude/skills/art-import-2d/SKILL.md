---
name: art-import-2d
description: "Checks, packs into sheets and imports 2D art into Unity and Unreal without blur"
# full-description: Checks, packs into sheets and imports 2D art into Unity and Unreal without blur, lines between tiles, shaking or wrong size, with a script that finds flaws in the PNG. Use when the user mentions importing sprites, a spritesheet, atlas, pixels per unit, a blurry sprite, a line between tiles, a shaking sprite, Paper2D, Aseprite in Unity or the PSD Importer. Not for drawing (art-pixel, art-painting-2d) or building the level (gd-levels-2d).
---

# Importing 2D art

**Single goal:** art appears in the game exactly as it was drawn.

**Team:** references and program versions with `game-researcher` (Haiku). Independent pieces go to one `game-artist` each, after the style is approved, and `game-art-reviewer` looks at them. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research before importing

1. **How it works:** `docs/design/art.md` gives resolution, pixels per unit and style.
2. **How it is applied:** is there already a correct sprite in the project? Copy its settings.
3. **What is expected:** how many pieces will come in? More than ten calls for automatic settings.

## 1. Check the file

```bash
uv run scripts/sheet.py check art/export/*.png --pixel --palette docs/design/art/palette.hex
```

| Flags | Why |
|---|---|
| Different sizes in the same animation | The character shakes |
| Half-transparent pixel in pixel art | Dirt at the edge |
| Color outside the palette, or too many (`--colors 32`) | Was resized, or painted by eye. `color-game` writes the `.hex` |
| No transparency | White background in the game |
| Drawing touching the edge | Gets cut or bleeds in the atlas |
| Name with spaces, accents or capitals | Breaks on another system |

## 2. Pack into a sheet, if needed

```bash
uv run scripts/sheet.py build frames/coin_*.png --output coin.png --columns 8 --ms 80
```

It writes the image and a `.json` with the position and time of each frame. In Unity, leaving loose frames and using **Sprite Atlas** is less work.

## 3. Unity

| Setting | Pixel art | High-resolution art |
|---|---|---|
| Texture Type | Sprite (2D and UI) | Same |
| Pixels Per Unit | From the guide, equal everywhere | Same |
| Filter Mode | **Point** | Bilinear |
| Compression | **None** | Normal or High Quality |
| Mip Maps | Off | Off, except with large zoom |
| Pivot | Character's feet | Same |
| Max Size | The larger side of the image, or more: the default of 2048 shrinks larger ones | Same |

- **Preset:** get one right, save it as a Preset and register it in the *Preset Manager* for the folder. The next ones come in right.
- **Pixel Perfect Camera** with the guide's resolution. The official guide is `configure-2d-pixel-perfect`.
- **Sheet:** *Sprite Mode* on **Multiple**, and in the Sprite Editor, *Slice* by cell size, with *Offset* and *Padding* equal to the `--spacing` used.
- **Panel that stretches (nine-slice):** Sprite Editor, green lines of *Border*; *Mesh Type* on Full Rect; in the interface, *Image Type* on Sliced.
- **Sprite Atlas** with 4 pixels between pieces. The atlas has a filter and compression **of its own**: in pixel art, Point and None there too.
- **Direct `.aseprite`:** the *2D Aseprite Importer* package, with animations from tags. Pixelorama 1.2.2 or newer saves in this format.
- **Layered PSD:** *2D PSD Importer*, with *Mosaic* and *Character Rig* for bones. It takes `.psb` by itself. A `.psd` enters flat until you choose `UnityEditor.U2D.PSD.PSDImporter` in the *Importer* field of the Inspector.
- **Real light:** the normal map enters as the secondary texture `_NormalMap`, in the Sprite Editor (`unity-2d-lighting`).
- **Maps:** LDtk through LDtkToUnity; Tiled through SuperTiled2Unity. Both are community tools.

## 4. Unreal

1. Enable the **Paper 2D** plugin.
2. Same *Pixels per unit* everywhere, in *Project Settings > Paper2D - Import*. **Before** creating sprites: it only applies to new ones.
3. Import and right-click the texture: *Sprite Actions*, apply the Paper 2D settings (the name of the command changes with the version). This removes blur.
4. *Extract Sprites* cuts the sheet. Choose the name before extracting: the Flipbook depends on order.
5. **So that the color and the pixel are those of the drawing:** orthographic camera, anti-aliasing off, automatic exposure, bloom and motion blur off, and compare a screenshot with the original, because the tone mapping changes strong colors. An unlit sprite material avoids the scene's light.
6. Select the sprites, right-click, *Create Flipbook*.
7. **Panel that stretches:** in the widget's brush, *Draw As* on Box, with the *Margin* as a fraction of the side.
8. Tiled maps come in saved as `.json`.

**Honest note:** Unreal does 2D, but Paper 2D has had little attention for years. For a 2D-only game, Unity saves time. Choose Unreal when there is 3D or lighting that justifies it.

## Common flaws

| Flaw | Likely cause |
|---|---|
| Blurry | Bilinear filter, compression, or a scale that is not a whole number |
| Line between tiles | No atlas spacing, fractional camera position, antialiasing on |
| Shakes when walking | Fractional position, frames of different sizes, varying pivot |
| Pixels of different sizes | Different pixels per unit or scale between pieces |
| White fringe | Exported without color at the transparent edge. Export without a white background underneath |
| Washed-out color | sRGB off, or a color profile in the PNG |

## Check

- [ ] Side by side with the original, at 1× and 4×
- [ ] In motion, with the camera moving slowly
- [ ] At 1080p, 1440p and 1280×800
- [ ] Few atlases per scene

## Skills to combine

`configure-2d-pixel-perfect`, `create-tile-palette-or-rule-tiles`, `unity-tilemap-2d`, `unity-2d-animation`.

Sources in `references/research.md`.
