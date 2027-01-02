---
name: art-pixel
description: "Draws pixel art sprites for games, from silhouette to shading"
# full-description: Draws pixel art sprites for games, from silhouette to shading, with size, palette, pixel clusters, outline and review, in Pixelorama or LibreSprite. Use when the user mentions pixel art, a sprite, 16x16, 32x32, 8-bit, retro, dithering, a sprite that looks blurry or a pixel character. Not for animating (art-animation-2d), tiles and backgrounds (art-background-2d) or painting and vector (art-painting-2d).
---

# Pixel art

**Single goal:** a sprite readable at real size, in which every pixel was decided.

**Team:** references and program versions with `game-researcher` (Haiku). Independent pieces go to one `game-artist` each, after the style is approved, and `game-art-reviewer` looks at them. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research before drawing

1. **How it works:** `docs/design/art.md` gives size, palette, outline and light. Without it, use `art-direction-2d`.
2. **How it is applied:** 3 sprites of the **same size** from good games, enlarged. Count the colors.
3. **What is expected:** a real reference of what will be drawn. An axe from memory comes out wrong.

## How many pixels for what

| Size | Fits | Do not try |
|---|---|---|
| 8×8 | Item, icon, projectile | A face |
| 16×16 | Body and one striking trait (hat, cape) | Fingers, mouth |
| 32×32 | Eyes, clothes, weapon | Subtle expression |
| 64×64 | Expression, cloth folds | Animating ten of them alone |

Exaggerate: big head, big hand, big weapon. Real proportions vanish.

## Steps

1. **Silhouette** in a single color. Read it at real size. Not recognizable? Stop and redo: detail does not save it.
2. **Flat colors** by area: skin, clothes, metal. Two to four.
3. **Shadow and light**, one of each per material, in the guide's direction. Do not outline the shape with even shadow ("pillow shading"): choose the side.
4. **Hue shift:** shadows move toward cool, lights toward warm. Only darkening looks dirty.
5. **Outline** per the guide. Break it where light hits, if the style allows.
6. **Cleanup:**
   - a loose pixel without a function leaves;
   - curved lines grow and shrink in order (1, 2, 3, 2, 1), without jaggies;
   - double corners on thin lines leave.
7. **Manual antialiasing**, only inside the sprite and sparingly. **Never** on the outer edge: it becomes dirt on another background.
8. **Test** over light and dark scenery, at 1×.

## In the program

- 1-pixel brush, no antialiasing. Zoom always in whole multiples.
- One layer per part that will move: body, back arm, front arm, weapon.
- Locked palette, loaded from the project's file.
- Export without resizing. If the game needs it larger, the engine enlarges it.

## When Claude draws

Write the sprite as a **text grid**, one character per pixel, and generate the PNG from it. This shows the silhouette before painting and allows fixing line by line. Go up to 32×32. Enlarge 8 times with nearest neighbor, **look at the image** and correct. Repeat at least twice. Tell the user what came out weak.

## Check

```bash
uv run ../art-import-2d/scripts/sheet.py check sprites/hero*.png --pixel --palette docs/design/art/palette.hex
```

- [ ] Recognizable in black, at 1×
- [ ] No half-transparent pixel
- [ ] Only palette colors: the script says which ones are outside. The `.hex` comes from `color-game` or Lospec, one color per line
- [ ] Same light and outline as the others

## Pitfalls

- **Shrinking a painting** and calling it pixel art. The blur does not leave: redraw over it.
- **Rotating or scaling** at odd angles. Redraw the frame.
- **Dithering out of habit.** On a small moving sprite, it flickers.

## Skills to combine

`pixelorama-draw`, `pixelorama-shade`, `pixelorama-palette` and `pixelorama-review` (Pixelorama; the `pixelorama-regras/rules` folder beside them has over 60 short guides by subject: hands, hair, water, metal). Read only the guide for what will be drawn.
