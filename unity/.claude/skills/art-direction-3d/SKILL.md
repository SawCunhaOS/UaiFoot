---
name: art-direction-3d
description: "Defines the art direction of a 3D game, with style, camera, light"
# full-description: Defines the art direction of a 3D game, with style, camera, light, shadows, reflections, textures, materials, outline, color by role, effects, movement and visual budget, from the feeling to an approved target picture, and tests it in the engine and on screenshots. Use when the user mentions the visual style of a 3D game, shadows, reflections, shine, glass, water, lighting mood, textures, materials, low poly, cartoon, toon or realistic look, outline, wear and rust, texel density, how many triangles, art bible, or 3D pieces that do not look like the same game. Not for 2D or pixel art games (art-direction-2d), making the 3D models, lighting one scene (unity-editor-lighting, unreal-editor-lighting) or writing the shader (partner shader-programming).
---

# 3D art direction

**Single goal:** decide, before modeling, the rules that make every model look like the same game and run on the target machine.

**Team:** references go to `game-researcher`, one question each. The test scene goes to one `game-programmer`. Style options go to 3 `game-artist`, each with a different constraint, and later one per group of pieces. `game-art-reviewer` looks at everything before the user does. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

This skill decides and tests. It does not model, and it does not use a generator of images or models. Who makes the pieces: `art-tools-3d`, "Who makes the model". What is decided here fills the sheet of MeshMind: camera, height on screen, style, colors, triangles.

## Guides

Open only the one for the decision of the moment:

| Decision | Guide |
|---|---|
| The order, references, target picture, sheet of a piece, packs, rights | `references/process.md` |
| Free images, textures, models, icons and photos, site by site | `references/libraries.md` |
| Camera, silhouette, what is read first, crowded screens | `references/camera.md` |
| Style of the surface, textures, wear, maps, compression | `references/materials-textures.md` |
| Light, shadow, color by place, tone mapping, fog, effects of image | `references/light-shadow.md` |
| Shine, reflection, glass, water, what glows | `references/reflections.md` |
| Line and shading in tones, in Unity and Unreal | `references/outline.md` |
| Sky, ground, vegetation, decals, interiors, characters | `references/world.md` |
| Effects, movement, states, marks in the world, flashes | `references/effects-motion.md` |
| Triangles, materials and lights that fit in the time of a frame | `references/budget.md` |
| Where each claim came from | `references/sources.md` |

## Research before deciding

1. **How it works:** read `game.md` or `concept.md`, and `docs/design/story/bible.md` if there is one. Who will make the models, in which program, and with how many hours a week? Buying or downloading a pack is an answer too, and then the style comes from the pack.
2. **How it is applied:** 5 games with **the same camera distance**, not only the same mood. What identifies a piece from there: outline, color, size, movement?
3. **What is expected:** the weakest machine it must run on, the frame rate, and how many things are on screen at the worst moment.

## The camera comes first

It decides everything else. Lock height, angle, field of view (or orthographic size) and the smallest and largest zoom.

- **Measure on the screen, not in the model.** How many pixels tall is the main character, or the most common enemy, at 1080p? That number says how much detail exists for the player.

| Height on screen, at 1080p | Detail that is seen |
|---|---|
| Up to 60 px | Silhouette and one or two colors. A face, bolts and text do not exist |
| 60 to 200 px | Big forms, color blocks, one mark that identifies |
| Over 200 px | Secondary forms, material, expression |

These ranges are a starting point: confirm with your own scene.

- **Seen from above, the roof is the face.** Cars, towers and people are recognized by the top: hood, hat, shoulders. Put the mark there.
- **Exaggerate** what identifies: wheels, weapon, head. Real proportions vanish from far away.

## Rules to lock

Each one is a sentence that someone can check, with a picture of right and of wrong for the most important.

1. **Pillars:** three, and what each refuses.
2. **Reading order:** what is understood first, second and third, and by which channel (color, shape, light, movement).
3. **Scale:** 1 unit is 1 meter in Unity and 1 centimeter in Unreal. Height of a person, a door and a car, with a 1.8 m doll in the test scene. Pivot on the ground, in the center, except in what turns. Pieces that fit together share one grid.
4. **Form:** round or straight, how the edges are, what is exaggerated.
5. **Surface:** which family, how much small detail, pixels per meter, what is form and what is texture, rule of wear.
6. **Light:** direction, height and color of the main one, color of the fill, minimum of the important pieces.
7. **Shadow:** hard or soft, color (never pure black), length, who casts it, contact with the ground, and what must be seen inside it.
8. **Shine and reflection:** what each material reflects and how, what may glow, how glass and water are made.
9. **Line and tones,** if there are any: who has a line, color, thickness, how many tones.
10. **Color by role:** friend, enemy, item and danger, that do not appear in the scenery and do not change with place or hour. With the partners: "Colors and letters", below.
11. **Tone mapping, exposure and fog,** chosen before the palette: they change every color.
12. **Effects and movement:** hierarchy, time, and how each state looks.
13. **Budget:** by kind of piece, measured in the fullest scene, with the "low" version approved.

## The tests

In a scene **inside the engine**, with the game's camera, not in the modeling program:

Photograph the game running and make the sheet: grayscale, blur, three tones and small size.

```bash
uv run scripts/screens.py screen.png --out .skills-jogo/evidence/sheet.png --spot enemy=820,410,60 --spot tower=500,300,60 --spot ground=700,600,60 --against ground
```

- **Silhouette from the game camera:** everything in flat black. Can you tell enemy from ally, and one enemy from another?
- **Grayscale:** without color, does the piece pop from the ground?
- **Real size:** 1 meter from the screen, or at the distance of a console on a sofa. Then the smallest zoom.
- **In motion:** the outline flickers? The thin parts shimmer?
- **In the shadow:** the piece still reads in the darkest point of the map, and in every light of the game.
- **The worst moment:** as many copies as the fullest wave, with effects. Measure the milliseconds with `code-performance`. This is where the triangle limit comes from: passed with room to spare, the limit is good.

Do the **one-piece test** before the list: one character, one enemy and one piece of scenery, finished, in this scene. Count the hours. Multiplied by the list, does it fit the schedule in `scope.md`?

**Write the pass line before testing**, for example: difference of light and dark above 25 against the ground or an approved exception; 9 of 10 answers right in one second; frame time up to 80% at the worst moment. These are working numbers.

## Options to choose

Show 3 styles that differ from each other, in the **same scene and camera**, drawn or built with simple forms. Save them in `.skills-jogo/evidence/`. Only the chosen one enters `docs/design/art/` (`../game-maestro/references/templates.md`, "Images").

## Colors and letters

The partner skills measure what the eye forgets. If they are installed, load them; if `.skill-cores/config.toml` exists, what is written there is already approved.

| Moment | Skill | What it gives |
|---|---|---|
| After the light and tone mapping are locked in the gray scene | `color-palette` | 3 combinations by mood, for the user to choose |
| Combination chosen | `color-game`, with `--light` equal to the main light | Roles with 5 shades, `Sun`, `Ambient`, `Fog`, a shadow tint per material, `WadaPalette.cs` or `unreal_palette.csv` |
| First screenshot with the palette | `color-check`, `vision` with `--at` on the lit **and** shaded side of each piece | Pairs that get confused |
| Fullest wave | `color-check`, `area` | How much of the screen is danger |
| Signs, interface, title | `typography`, then `font-maker` for a letter of the game's own | Pair, sizes per screen, font files |

- `ShadowSkin`, `ShadowMetal` and the others go to the ramp or to the shadow color of the material (`references/outline.md`).
- Several places: one build for each light, with the **same** `danger`, `player` and `pickup`. Only the scene changes.
- What came out different on the screen is corrected in the light and tone mapping first, and only then in the palette.

## Asset list

```markdown
| Piece | Triangles | Materials | Moving parts or animations | Priority | State | Author and license | Hours |
```

Start with **blocks of the right size**, in the color of their role. The game is proven without art. Count variations that come cheap: the same car with another roof and color is another enemy.

## Origin and license

Every piece that is not yours enters the list with author, address, license and date. NC does not work for a sold game, and "free" without a written license does not either. Real cars, brands and logos are not free to use because the model was. Generative AI is the user's decision, made beforehand, and must be declared in the store (`store-steam`).

## Output: `docs/design/art.md`

```markdown
# Art
Pillars, and what each refuses: / Target picture:
Camera: height, angle, field of view (and axis), zoom / Distance: nearest ___ usual ___ farthest ___ m / Character on screen: ___ px at 1080p
Read first, second, third:
Scale, pivot, grid: / Form:
Surface: family, detail, pixels per meter, wear
Light: / Shadow: / Line and tones:
Shine and reflection by material: / Glass, water, what glows:
Color by role: / Tone mapping, exposure, fog:
Effects and movement: / States:
Budget by kind of piece: / Low version:
Right and wrong: [pairs of pictures]
Never:
## Pieces
## Origin and license
```

Record who made and who checked: `../game-maestro/scripts/work.py add`.

## Check

- Two pieces made on different days look like the same game, side by side, in the game's camera.
- The fullest moment holds the frame rate on the target machine.
- The listed hours fit. If not, cut pieces, then variations, and only last change the style.

## Pitfalls

- **Judging the model up close**, in the modeling program. The player never sees it from there.
- **Copying a triangle table from another game.** The camera and the number of copies are different.
- **An outline to fix pieces that do not stand out.** First color and light. The outline comes after.
- **Choosing colors in the palette and not on the screen.** Light and tone mapping change them.
- **Black shadow** to look serious. It hides the game.
- **Mixing packs** with another bevel, another texture density and another light painted on the texture.

## Next

`unity-editor-blockout` or `unreal-editor-blockout`, then `unity-editor-lighting` or `unreal-editor-lighting`. Partners: `game-visuals`, `shader-programming`, `create-game-assets`. Interface, marks in the world and icons: `art-ui-3d`. Models that arrive: `art-import-3d`. What moves, of people and machines: `art-animation-3d`. Programs for textures and materials, with the approved colors in them: `art-tools-3d`. The scene of styles is a prototype, with a sheet: `game-prototypes`. Vehicles, placement, water, effects: `game-systems-3d`. The map in gray before the art: `../gd-level-design/references/map-prototype.md`.
