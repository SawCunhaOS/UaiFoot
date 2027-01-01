# Outline and flat shading in the engine

## Contents
- Three ways to draw the line
- Unity, URP
- Unreal
- Shadow in tones
- The line in motion
- Choose the thickness

## Three ways to draw the line

Choose by what must have it, then test in motion.

| Way | How it works | Good for | Watch out |
|---|---|---|---|
| Inverted hull | A second copy of the mesh, pushed out along the normals, shows only its back faces | Few chosen pieces, thickness per piece | Hard edges open gaps: use smooth normals saved for the line. Doubles the drawing of the piece |
| Edges on the screen | A full screen pass compares depth, normals or color between neighboring pixels | The whole scene at once, with inner lines | Far away and at low angles it gets noisy. Does not know which piece is which, unless you give it a mask |
| Mask by object | Pieces write an id, and the pass draws where the id changes | Highlight, selection, only allies or enemies | Two pieces with the same id have no line between them |

## Unity, URP

- **Edges on the screen:** Full Screen Pass Renderer Feature, with Depth and Normal in *Requirements*, and in *Pass Material* a material of a Fullscreen Shader Graph.
- **Inverted hull:** Render Objects Renderer Feature, choosing the pieces by *Layer Mask*, with the line in *Override Mode: Material*. The *Shader* mode is slower and leaves the SRP Batcher. Or a second pass in the shader itself.
- **Mask by object:** the stencil of the same feature. URP leaves the values 0 to 15 for you.
- **Tones:** an unlit Shader Graph that reads the main light (direction, color and shadow attenuation), multiplies one by the other and looks the result up in a ramp. Shadow received and dark side then cut at the same place.
- **Unity Toon Shader** is an official package that does tones and line, still in preview: read its state before depending on it.
- Look in the renderer asset before creating anything: someone may have added one already.

## Unreal

- **Edges on the screen:** post process material, reading scene depth and world normal.
- **Mask by object:** Custom Depth-Stencil Pass on "Enabled with Stencil" in the project settings, and Render CustomDepth Pass on the mesh, with a value per role.
- **Inverted hull:** a second mesh, or the overlay material, with World Position Offset along the normal. Test with Nanite before deciding: translucent does not work in it, and the offset has limits.
- **Tones, the common way:** a post process material that divides the lit image by the base color, cuts the result in steps and multiplies back. It does not separate light from color perfectly: it fails on what glows, on metal and on very dark colors. Use the stencil to leave those out.
- **Tones, the new way:** Substrate has a toon material with a profile of its own. It is younger: try it in the test scene before the art depends on it.
- **Substrate or not:** new projects come with it on, and updated projects stay on the old path. Look in the project settings, decide once, and test on the target machine, because support varies by platform.

Names change between versions: confirm in the documentation of the project's version (`game-researcher`).

## Shadow in tones

- 2 or 3 tones, with a hard border, from a ramp texture. A soft gradient of 5 tones already looks like common shading.
- The shadow has a hue. Warm light, cold shadow, or the opposite. `color-game` gives a shadow tint for each material (`ShadowSkin`, `ShadowMetal`): use it in the ramp.
- Give the important pieces a minimum of light of their own, so that they do not vanish in the shadow.
- Many lights break the tones: choose one main light, and let the others only add color.

## The line in motion

- Edges on the screen flicker with thin things and far away. Fade the line with distance.
- **Where in the image it is drawn changes the result.** After tone mapping, the line keeps its color, but it also comes after the smoothing by previous frames and after the upscaler, and may shake. Before them, it is stable, and its color moves with exposure. Test both, with the anti-aliasing **and the upscaler that ships** (`graphics-upscaling`).
- MSAA does not smooth lines made on the screen.
- Colored line (a dark version of the piece's own color) is softer than black, and separates less. Choose one rule: black on what is played with and none on the scenery is a common one.
- Transparent things, particles and glass usually have no line. Decide, or they will look like a mistake.

## Choose the thickness

- **In pixels:** the same at every zoom. From far away, small pieces turn into a blot.
- **In meters:** shrinks with distance, and disappears on the smallest zoom.
- With zoom in the game, test both ends. A limit between a minimum and a maximum in pixels solves most cases.
