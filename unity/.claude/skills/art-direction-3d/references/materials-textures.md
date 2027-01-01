# Materials and textures

## Contents
- Choose the family
- What to lock for textures
- Values that do not fight the light
- Large, medium, small
- Wear, dirt and rust
- Repetition
- Maps and packing
- Distance, filter and compression
- Test

## Choose the family

It is the decision that most changes cost and look. One for the whole game, with the exceptions written.

| Family | Where the look comes from | Good when | Watch out |
|---|---|---|---|
| Flat color, one palette or gradient texture | Form, color and light | Small team, far camera, many pieces | Without good light and bevels, it looks unfinished. Every piece must take its color from the same palette |
| Toon: tones from a ramp | Shading and line | Comic and cartoon, strong reading | Needs a rule for tones and shadow, and tests in motion: `outline.md` |
| Hand-painted | Color texture, with light and form suggested in the painting | Fantasy, close or medium camera | Costs hours of painting. Painted light fights a sun that moves |
| Stylized PBR | Simple forms with materials that react to light | Medium camera, light as protagonist | Easy to become "plastic": roughness needs variation |
| Realistic PBR | Measured materials, scans | Bought libraries, realistic theme | One wrong piece shows. The most expensive to keep consistent |
| Low resolution, retro | Few pixels, no smoothing | Nostalgia, horror, one person | Text and far things become unreadable. Same density in everything, or it looks like a mistake |

## What to lock for textures

1. **Pixels per meter**, from the camera: pixels the piece takes on the screen divided by its size in meters, at the **closest zoom of play** and the highest resolution promised. Round to a power of two. One number, with written exceptions (what gets close). Prove it with a checker texture on every piece: the squares must look the same size.
2. **How the surface gets its texture**, by kind of thing:

| Kind | Use |
|---|---|
| Large surfaces: ground, wall, road | Tiling texture, broken up with a second one or with decals |
| Frames, borders, profiles, metal beams | Trim sheet: strips side by side in one texture, reused by many pieces |
| Characters, hero pieces | Texture of their own |
| Small and far things | Shared palette or atlas |
| Rocks, cliffs, terrain slopes | Projection by axis (triplanar), no unwrapping |
| Signs, cracks, stains, tire marks | Decals |

3. **What is drawn in the texture and what is form.** The usual rule: if it changes the silhouette in the game's camera, it is form. If not, texture. If it does not even appear, nothing.
4. **Patterns:** direction of brush strokes, dots or hatching, size **on the screen**, and where they may appear (only in the shadow, for example).
5. **Text:** real letters with the game's font, in decals or in separate pieces, so that it can be translated. Never small text in the shared texture.

## Values that do not fight the light

- **No light or shadow in the base color** when the light is real time. Light painted from the left with the sun on the right is the most common contradiction. Hand-painted is the exception, and then the scene's light is chosen to match it.
- **Never pure black or white** in base color. For realistic materials, Adobe's guide sets non-metals from 30 (tolerant) or 50 (strict) to 240, in sRGB, and metals from about 180 to 255. Stylized may leave these limits, on purpose and in everything.
- **Metal is yes or no.** Painted, rusty or dusty metal is not metal at that point.
- **Roughness is where the material is told apart.** Same color, different roughness: rubber, paint and plastic. For flat styles, choose one matte value and leave it.

## Large, medium, small

Three sizes of detail: the mass of color, the parts, the scratches. From the game's camera, most of the surface shows only the first. Choose how much of each the game has, and write it. Large areas without small detail are intentional: they are where the eye rests.

The programs that make this, and a script that applies states of wear: `art-tools-3d`.

Judging by the texture open at 100% in the painting program is the mistake: it will never be seen like that.

## Wear, dirt and rust

A rule, not a layer applied over everything:

- **Where:** what the use explains. Edges and handles wear, dust settles on top, rust runs down from screws, mud stays low.
- **How much:** a percentage of the piece, by state (new, used, destroyed).
- **Edge:** hard stain or soft gradient. In a comic style, hard. The same in the whole game.
- **What stays clean:** what identifies friend, enemy and resource never gets covered.
- **Who tells what:** wear is history. A well-kept car among rusty ones says something about its owner.

## Repetition

The ground repeats, and a far camera shows it at once. In order of cost: a texture without anything striking; a second mix at another scale; painting by vertex or mask; decals; real objects on top. Look from the largest zoom, moving.

## Maps and packing

Ask for a map only if the style shows it. Flat color may need none besides the palette. Each map is memory and one more thing to keep consistent.

| Engine | Packed in one texture | Import |
|---|---|---|
| Unity URP Lit | R metallic, G occlusion, B free, A smoothness | sRGB off |
| Unity HDRP Mask Map | R metallic, G occlusion, B detail mask, A smoothness | sRGB off |
| Unreal | No fixed standard: the project decides, and the usual is R occlusion, G roughness, B metallic | sRGB off for masks |

- **Smoothness is the inverse of roughness.** A pack made for Unreal comes inverted for Unity.
- **Normal map** has a green channel that may be inverted between programs: raised letters that look sunk are the sign.
- **sRGB on** only in what is color to the eye. Masks and normals, off.

## Distance, filter and compression

- **Mipmaps on** in the 3D world. Without them, far textures sparkle. The exceptions are the interface and the palette texture, below.
- **Ground seen at a low angle** blurs: raise the anisotropic filter for the ground, before increasing the texture.
- **Retro look:** point filter (Nearest in Unreal), and still decide about mipmaps by looking in motion.
- **Compression damages flat color and soft gradients first,** which is exactly the stylized look: bands and blocks. Test the palette in the format of the target platform. On desktop, BC7 keeps more quality than BC1 and takes twice the memory. On phones, ASTC.
- **A palette texture:** no compression and no mipmaps, because a smaller level mixes neighboring colors. Solid squares take the point filter. Gradients take the bilinear one, with a margin around each strip.
- **See which level is really used:** in Unity, the Scene view's texture streaming mode and the Rendering Debugger; in Unreal, the mip selector of the texture editor and the required texture resolution view.

## Test

- Three materials side by side, under the game's light, in the game's camera: can each be told apart in two seconds?
- The same three in the shadow.
- The camera moving, at the largest and the smallest zoom: does anything shimmer?
- A piece from another author among yours: which rule gives it away?
