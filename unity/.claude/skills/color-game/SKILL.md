---
name: color-game
description: "Turns a color combination into a working game palette"
# full-description: Turns a color combination into a working game palette, with roles for scene, player, danger and pickup, shades, light, shadows by material and files for Unity, Unreal, Krita and Aseprite. Use when applying colors to a game, deciding enemy, player or item colors, choosing the light or shadow color of a scene, or exporting a palette to an engine or art program. Also use when they say "cores do jogo", "cor do inimigo", "luz e sombra" or "paleta para a Unity". Not for finding the combination (color-palette), checking a screenshot (color-check) or menus built as web pages (color-site).
---

# Color in the game

**Single goal:** give each color a job in the game and export it ready to use.

**Script.** `wada.py` below is `../color-palette/scripts/wada.py`, counted from this skill's folder. Run it with `uv run` or `python3`; it needs no packages.

If the project has `.skill-cores/config.toml`, read it first: the tone and the combination written there are already decided. Without a combination yet, choose one with `color-palette`. Reply in the user's language.

## Build

```bash
wada.py build 194 --mode game --tone vivid --scene dark --light night --lang pt --out palette-194
wada.py build 257 --mode game --roles 4,3,1,2 --lang pt --out palette-257   # scene, player, danger, pickup by position in `show`
wada.py material "#d9a07c" --light golden             # shadow and deep shadow on skin, cloth, metal, stone, plant
```

## Roles

| Role | Rule |
|---|---|
| scene | The only role that is toned down, so actors stand out. Ramp of 5 for sky, distance, floor |
| player | Player, allies, towers |
| danger | **Only** enemies, their attacks and damage |
| pickup | **Only** what can be collected or spent |

- Each role comes with 5 shades (20 colors in total), shadow to light. Shade 3 is the book color; the others are derived.
- Combinations with more than four colors give `extra-1`, `extra-2` and so on, those farthest from danger first. Use them for a second faction, effects or decoration. The output says which ones are too close to danger: keep those out of the play area.
- 3-color combinations get a derived pickup color, marked as derived. 2-color ones are not enough for a game.
- The script assigns roles by separation. Swap them with `--roles` when the theme asks (food towers in warm colors, for example). A red in the combination usually belongs to danger.
- "Separation" is the worst case among normal vision and three kinds of color blindness, and grayscale against the scene; contrast under 2:1 against the scene also counts as weak. Under 12 is weak. These limits are this skill's rule of thumb, not a standard.
- A weak pair does not kill a palette, but that pair then needs a different shape, icon or outline. Tell the user which pair it is. Even with strong pairs, danger should never be told by color alone.
- Many enemy types: vary shape and shade inside the danger ramp before adding a hue.

### Light

Light changes every color at once, so choose it with the palette, not after. `--light` sets it; `preview.html` shows the scene under all five.

| Light | Sun | Shadows | Good for | Watch |
|---|---|---|---|---|
| `noon` | Slightly warm | Blue | Clear reading, long sessions | Can look flat |
| `golden` | Orange | Violet | Nostalgia, road, ending | Blues go dull and lose contrast |
| `overcast` | Neutral | Neutral | Truest palette colors, sadness | Little volume: rely on edges |
| `night` | Pale blue | Violet | Tension, party | Everything gets closer; needs edges and glows |
| `neon` | Pink | Cyan | Arcade, city | Whites and skin turn pink |

- **Shadows take the opposite temperature of the light, and are never black.** Shades 1 and 2 of each ramp already lean to the shadow color of the chosen light. Cool light with warm shadows looks strange; keep it for horror or dreams.
- **Edges (`rim`):** a thin light on the outline of player, danger and pickup in dark scenes; a dark outline in light ones. It does more for reading at night than raising saturation. Scenery gets none.
- **Distance:** `mid` and `far` lose contrast and move to the fog color. Keep the strongest contrast where the player acts.
- **Read the two lit lines in the output.** "In the light" should be fair or better. "In shadow" is often weak, which is normal; then keep key actors out of large shadows, or give them an edge or a glow.
- **Shadow depends on the material.** Multiply the base color by the tint of the material: skin stays warm and reddish, cloth takes the ambient color, metal goes dark and cold, stone almost neutral, plants turn green-blue. The build exports one tint for each (`ShadowSkin`, `ShadowMetal`...), to use in a toon shader or by hand.
- **Strong colors on dark look brighter than measured.** The build adds a note when a role does. Keep that color small, or use shade 2 on large bodies.
- Glows use the role's own color: danger glows in danger, pickup in pickup.
- The preview uses a simple model (color times light). The engine adds bounce, bloom and tone mapping, so test again on a screenshot.
- **Unity URP:** set the directional light to `Sun`, ambient to `Ambient` and fog to `Fog`. Start with Tonemapping in Neutral, because ACES changes hue and saturation. **Unreal:** the filmic tone mapper also shifts colors; compare against the preview.

## Files

The build writes: `palette.gpl` (Krita, GIMP, Aseprite, Inkscape), `palette.hex` (Aseprite, Lospec), `WadaPalette.cs` (Unity), `unreal_palette.csv` (Unreal data table; the row struct needs one `LinearColor` field named `Color`), `palette.json`, `preview.html`.

## Deliver

Give the credit line ("Combination #194 from Sanzo Wada's *A Dictionary of Color Combinations*"), the tone, the role of each color with hex, any weak pair, and what was derived. If other skills handle the art direction, this one only supplies the colors; they decide the rest.

Once the palette is in the running game, test a screenshot with `color-check`: light and glow change the result.
