---
name: art-background-2d
description: "Creates tiles, autotiles, parallax background layers and 2D scenery objects"
# full-description: Creates tiles, autotiles, parallax background layers and 2D scenery objects that repeat without seams and do not hurt game readability. Use when the user mentions a tileset, tile, autotile, 2D terrain, parallax, background, 2D scenery, a line showing between tiles or scenery that looks repetitive. Not for designing the level (gd-levels-2d) or characters (art-pixel, art-painting-2d).
---

# 2D scenery

**Single goal:** a world built from few pieces, without seams, that lets the character stand out.

**Team:** references and program versions with `game-researcher` (Haiku). Independent pieces go to one `game-artist` each, after the style is approved, and `game-art-reviewer` looks at them. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research before drawing

1. **How it works:** tile size, equal to the level grid (`gd-levels-2d`). Changing it later means redoing everything.
2. **How it is applied:** tilesets from 2 games. Count how many different pieces there really are.
3. **What is expected:** what is floor, wall, deadly or decoration must be visible in 1 second.

## Start small

| Set | Pieces | Enough for |
|---|---|---|
| Minimum | 1 full, 1 top | Proving the level |
| Nine slices | 3×3: corners, sides, middle | Platforms and rooms |
| Plus inner corners | 13 | Terrain with recesses |
| 16 (by sides) | 16 | Paths and pipes |
| 47 (sides and corners) | 47 | Full organic terrain |

Build one level with the 13-piece set before facing the 47.

## Steps

1. **The walkable top** has a light, continuous line. It is the most important piece in the game.
2. **The fill** is quiet, with low contrast. Showy detail here becomes wallpaper.
3. **Seamless edges:** draw with the tile offset by half, so the seam sits at the center of the canvas.
4. **Variations** of fill and top: 2 or 3, used in 1 out of 5. They break the grid.
5. **Loose decorations** on top: tuft, stone, crack, sign. They pay off more than new tiles.
6. **Danger** has a pointed shape and the reserved color, never color alone.
7. **One-way platforms** look different from solid ones.

## Background layers

| Layer | Speed relative to the camera | Drawing |
|---|---|---|
| Sky | 0 to 0.1 | Almost flat |
| Far | 0.2 to 0.3 | Light silhouette, no detail |
| Middle | 0.5 to 0.6 | Large shapes |
| **Game** | 1 | Highest contrast and saturation |
| Front | 1.2 to 1.4 | Dark, sparse, only at the edges |

- **In the engine:** `layer.x = start + camera.x * (1 - value)`, after the camera moves. With 0 the layer goes along with the camera and looks infinitely far; with 1 it stays in the world.
- The farther away, the closer to the sky color.
- Each layer repeats horizontally and is wider than the screen.
- Background motion bothers some people: offer an option to turn it off.
- In pixel art, layers move in whole pixels, otherwise they shake.

## Check the seam

```bash
uv run ../art-import-2d/scripts/sheet.py seam tiles/grass.png --tile 32
```

The script compares the edge with the inside of each tile and flags jumps. It is a suspicion, not a verdict: assemble 3×3 and look.

**A thin line between tiles in the game** almost never comes from the drawing: it is filtering, atlas spacing or a camera at a fractional position. See `art-import-2d`.

## Check

- [ ] Whole level assembled, seen full screen: does the repetition disappear?
- [ ] In grayscale, character and dangers stand out
- [ ] An outsider points out where they can step, without playing
- [ ] Collision matches the drawing

## Pitfalls

- **Drawing the full tileset before the level.** Half will not be used.
- **Decoration that looks like floor.** If it cannot be stepped on, fade it a little.

## Skills to combine

`pixelorama-tileset` (Pixelorama), `create-tile-palette-or-rule-tiles` and `unity-tilemap-2d` (Unity).
