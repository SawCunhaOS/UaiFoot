# Reflection, shine, glass, water and glow

## Contents
- Two different things
- Decide by material
- Reflection in the style
- When it helps and when it harms
- Glass and transparency
- Water and wet ground
- What glows
- Ways to do it: Unity
- Ways to do it: Unreal
- Test

## Two different things

- **Shine** (specular highlight): the mark of the light on the surface. It says what the thing is made of. Small and hard: polished. Wide and soft: matte. Almost every style has it, even if drawn.
- **Reflection:** the image of the world on the surface. It costs more, and few surfaces need it.

Decide shine first. Many styles stop there.

**In a PBR material the two go together:** polishing sharpens the highlight and the reflection at the same time. "Sharp shine over a soft base" needs a second layer, the clear coat (URP *Complex Lit*, the coat of the HDRP Lit, *Clear Coat* in Unreal), or a stylized shader.

## Decide by material

One line for each material of the game, in `art.md`:

| Material | Shine | Reflects | Border effect |
|---|---|---|---|
| Rubber, cloth, dry earth | Wide and weak, or none | No | None |
| Plastic, matte paint | Medium, white, as soft as the reflection | Blurry, weak | Light |
| Car paint | Clear coat: sharp on top, wide below | Sky and horizon, in the coat | Strong at the edges |
| Car paint, cartoon | One hard band across the hood and the roof | No, or a painted horizon | A line of light, or none |
| Bare metal | In the color of the metal | It is what makes it look like metal | Little |
| Chrome, mirror | Hard | Sharp. Few pieces | Little |
| Skin | Wide, soft | No | Light, warm |
| Glass | Very small and hard | Sky, more at the edges | Strong |
| Wet surface | Sharp: a layer of water over a darker base | As sharp as the shine. Broken by ripples | Strong |

A metal with nothing to reflect looks gray or black. Before raising the light, give it something to reflect: a sky, a probe or a painted picture.

## Reflection in the style

From the cheapest to the most expensive. Go down only if the one above does not serve:

1. **None.** Shine in one or two hard tones, masked by the artist. Toon and flat color.
2. **Painted in the texture** or a band of gradient that suggests horizon and ground. Comic metal and glass. It does not move with the camera: good for a fixed one.
3. **A fixed picture projected** by the angle of view (matcap) or a panorama painted for the game, the same everywhere. VALORANT takes most of the shine from panoramas with light spots painted by hand. It gives full control, and does not know where the piece is.
4. **A probe per place:** the real surroundings, photographed beforehand.
5. **On the screen or traced:** the real thing, moving. For the few surfaces that are the star of the scene.

The reflection follows the same rules as the rest: in a style of three tones, a sharp photographic reflection gives away another game.

## When it helps and when it harms

**It helps:** to tell materials apart, to give life to a wet street at night, to show the shape of a curved piece, to attract to an object, to show what comes from behind.

**It harms when:**

- **The color of the role changes.** A blue piece reflecting orange ground stops being an ally. Lower the reflection on the pieces that have a role, or tint it.
- **It duplicates what matters.** An enemy, a light or a shot repeated on the ground confuses the count. Leave them out of the reflection of the ground, or blur it.
- **It sparkles in the distance.** Small shiny things become noise. Raise the roughness with distance.
- **It competes.** The brightest point of the screen should be what matters, and not a window. Shine also has a budget.

**Bright border** (fresnel) belongs here: it separates the silhouette and may say who is who. VALORANT uses a red one on enemies, that grows with distance, and a neutral one on allies. Use a mask, so that it does not become a halo on everything.

**Seen from above,** the ground is the surface that most reflects to the camera, and sides of buildings almost do not appear. Roofs, hoods and puddles are what is worth deciding.

## Glass and transparency

- **Does the player need to see through it?** If not, make it opaque: dark color, painted reflection. It is cheaper and has no order problem. From far away nobody notices.
- If so: little color, reflection at the edges, a clear center.
- **Transparent things are drawn after the solid ones, sorted by distance.** Two large ones crossing each other blink or swap places. Avoid crossing, or cut them in parts.
- **Transparency that hides** (smoke, water, curtain) needs a clear border: the player has to know if they are seen. VALORANT uses a hard geometric edge on the smoke.
- Many layers over each other weigh a lot: `budget.md`.

## Water and wet ground

Choose the family of water as you choose that of the surface:

| Water | Made of | Good for |
|---|---|---|
| Graphic | Flat color, foam line at the border, few drawn waves | Toon, flat color, far camera |
| Painted | Color by depth, texture of foam, soft shine | Fantasy |
| Realistic | Reflection, refraction, waves | When water is a protagonist |

- The **border** is what most says "water": foam where it touches ground and things. Sea of Thieves makes it on the crest of waves and in contact with objects, and mixes painted texture so that it belongs to the style.
- Say by the look where it is shallow, deep and forbidden.
- **Wet** is a state: the color gets darker, the shine gets sharper, and it dries slowly. Puddles in places that make sense, and not a mirror everywhere.

## What glows

- **Glow is a signal.** List what may glow: eyes, screen, danger, item. If everything glows, nothing calls.
- A material that glows does **not always light** what is around. When it needs to, put a light with it, or count it in the baked light.
- The hue is in the halo; the center tends to white with the strength: `light-shadow.md`.
- Keep a version without image effects: the signal has to work without bloom.

## Ways to do it: Unity

| Way | Shows | Misses |
|---|---|---|
| **Environment Reflections** (Lighting window, Environment tab): sky or a cubemap of yours | The same picture everywhere. A painted cubemap is the easiest way to have style | The place around |
| **Reflection Probe:** a box that photographs the place | The surroundings, still | Who moves, if baked. Outside every box, only the sky appears |
| **Screen Space Reflections** | What is on the screen, moving | What is outside or behind. HDRP has had it for a long time; in URP it is new, from 6.7. It needs the renderer feature **and** the override in the volume, and falls back to the probe or the sky where it does not see: set those first |
| **Ray tracing**, HDRP | Everything | Time per frame: `graphics-raytracing` |

- The probes blend by the *Blend Distance*. Greater than half of the box, and the probe never reaches full strength.
- URP Lit: *Smoothness* controls shine and sharpness of the reflection. *Environment Reflections* and *Specular Highlights* can be turned off in the material: do it in everything that is matte by style. It is also cheaper.
- Real mirror of the ground (planar) does not come ready in URP. HDRP has a planar probe.

## Ways to do it: Unreal

| Way | Shows | Misses |
|---|---|---|
| **Lumen reflections** | The scene, moving, in rough and polished | Costs by roughness: *Max Roughness To Trace* defines up to where it traces |
| **Screen Space** | What is on the screen. It is also what remains at lower quality levels | What is outside |
| **Reflection Capture**, sphere or box | Photographed beforehand, cheap | Moving things. It is ignored when Lumen lighting is on |
| **Planar Reflection** | Perfect mirror | Draws the scene again: expensive |

- Glass with sharp reflection asks for *High Quality Translucency Reflections*.
- *Single Layer Water* always reflects like a mirror in Lumen: calm the surface by other means.

Confirm names and state in the documentation of the project's version. `game-researcher` does it.

## Test

1. A sphere of each material in a line, in every light and place of the game. Can each be named?
2. The camera turning or sliding: does anything blink, swim or cut at the border of the screen? Reflection on the screen fails exactly there.
3. The pieces with a role over each kind of ground: is the color still theirs?
4. Reflections turned off, side by side: what was lost? If nobody notices, leave it off.
5. The low quality version: when the reflection goes, does the metal still look like metal?
