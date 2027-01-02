---
name: art-painting-2d
description: "Creates high-resolution 2D art for games, hand-painted or vector"
# full-description: Creates high-resolution 2D art for games, hand-painted or vector, with layered characters ready to animate, in Krita, PhotoCraft, Inkscape or VectorCraft. Use when the user mentions drawn art, illustration, vector, cartoon, digital painting, a character in parts, a layered PSD or cover art. Not for pixel art (art-pixel), animating (art-animation-2d) or scenery and tiles (art-background-2d).
---

# Painted and vector art

**Single goal:** a clean piece, in the guide's style, with layers that serve the game.

**Team:** references and program versions with `game-researcher` (Haiku). Independent pieces go to one `game-artist` each, after the style is approved, and `game-art-reviewer` looks at them. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research before drawing

1. **How it works:** `docs/design/art.md`, and where the piece appears: maximum size on screen, in pixels.
2. **How it is applied:** 3 pieces in the style, seen up close. Does line thickness vary? How many tones per material?
3. **What is expected:** will it stay still or move? That changes everything about the layers.

## Painting or vector

| | Painting (Krita) | Vector (Inkscape, VectorCraft) |
|---|---|---|
| Good for | Mood, texture, expressive character | Simple shapes, humor, icons, color variations |
| Resizing | Loses quality | Free |
| Claude helps by | Preparing, organizing, exporting | Actually drawing |

## Size

Work at **2 times** the largest on-screen size and export reduced. For a character 400 pixels tall at 1080p, draw at 800, and think about 4K before exporting.

## Steps

1. **Thumbnails:** six 2 cm silhouettes. Choose one. This is the cheap moment to be wrong.
2. **Sketch** with a line of action and simple volumes.
3. **Flip horizontally.** Proportion errors show up.
4. **Line** on its own layer, thicker on the outline and on the shadow side.
5. **Flat color** on a closed layer per part. Palette colors only.
6. **Shadow** on a multiply layer clipped to the color; **light** above. Two tones solve almost everything.
7. **Remove detail** until it is almost missing. Too much detail becomes noise in motion.
8. **Export** PNG with transparency and check the edge on light and dark backgrounds.

## A character that will move by parts

Draw for the bones:

- One layer per part: head, torso, arm (upper, lower, hand), leg (upper, lower, foot), hair, cloth.
- **Paint under the joint:** each part continues, rounded, inside its neighbor, otherwise the elbow opens a hole.
- Neutral pose, arms away from the body, no shadow overlap between parts.
- Eyes and mouths as swappable pieces.
- Same names in every character: `arm_upper_L`. One skeleton then serves several.
- Deliver as **PSB**, or PSD, for Unity's PSD Importer. A `.psd` needs the importer chosen by hand (`art-import-2d`). Krita saves PSD: reopen it and check layers and blend modes, because not everything carries over.

## When Claude draws

Vector written as SVG, with simple shapes: up to about 30 paths per piece. Render it, **look**, fix proportion first and curves later. For an expressive character, deliver silhouette, palette and named layers for the user to draw over.

If the user has the `desenho-anime` skill installed, it covers anatomy, faces and line work in Krita in far more depth. Use it to draw and come back here for layers and export.

## Check

- [ ] Recognizable in silhouette and in grayscale
- [ ] No light fringe at the edge
- [ ] Named layers, no "Layer 37"
- [ ] Original saved in the project's folder for sources, with the export separate
- [ ] Parts rotated 45° open no holes

## Pitfalls

- **Finishing a beautiful character before testing the style in the game.**
- **Layer effects** that exist only in that program. Flatten a copy before exporting.
