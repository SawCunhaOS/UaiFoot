# How each engine draws it

Names and state change between versions: confirm in the documentation of the project's version (`game-researcher`).

## Contents
- The rule
- Unity: which system
- Unity: after the effects
- Unity: scale, safe area, cost
- Unreal: which system
- Unreal: after the effects
- Unreal: scale, safe area, cost
- A 3D piece inside the interface
- Mistakes

## The rule

The interface is drawn **after** exposure, tone mapping, bloom, fog and upscaling. Then the color of the palette is the color of the screen, and thin letters do not blur. Prove it: a square with a known color, a screenshot, and an eyedropper. If the code is another one, it is going through the effects.

## Unity: which system

Unity 6.7 offers two for the game, and its comparison page does not say one replaces the other:

| Need | UI Toolkit | uGUI |
|---|---|---|
| Styles for the whole game, data binding, blur and filters, SVG | Yes | No |
| In the world | Yes, set in Panel Settings | Yes |
| Lit by the scene, or with 3D objects inside | No | Yes |
| Order of the focus chosen by hand | No | Yes |

Choose one for screens and stay with it. Marks in the world may use the other, or meshes and sprites of their own. If the project already has one, continue with it. To program: `create-ui`.

## Unity: after the effects

- **Overlay** (*Screen Space - Overlay* in the canvas, *Screen Space Overlay* in Panel Settings): on top of everything, without effects. The standard for the interface of the screen.
- **Camera or world, in URP:** they go through the effects of the camera that draws them. To avoid it, use an **overlay camera**:
  1. A layer only for the interface, removed from the *Culling Mask* of the main camera.
  2. A second camera of type *Overlay*, that sees only this layer, with *Post Processing* off.
  3. Add it to the *Stack* of the main camera.
  4. In UI Toolkit, it is also the event camera in the *Panel Input Configuration*, or clicks do not arrive.
- **Post Processing on in both cameras applies the effects twice.**
- In an overlay camera, the walls no longer hide the mark, unless it keeps the depth of the main one: look at *Clear Depth* and test behind a wall.
- **Bars of dozens of enemies:** calculate the position on the screen and draw them in one overlay, instead of one canvas per enemy.
- Circles on the ground: a decal or a mesh receives light and effects. Choose its color from a screenshot, or draw it in the overlay camera.
- *Backdrop filter* (blur behind the panel) only works in the overlay mode, not in the world, and only in URP.
- **HDRP** has no camera stack: use the overlay canvas, and calculate the position on the screen for what follows something in the world.

## Unity: scale, safe area, cost

- *Scale With Screen Size*, reference 1920×1080, the same in the canvas and in Panel Settings. On wide screens, match by height.
- `Screen.safeArea` gives the usable area in pixels, with the origin at the bottom left. UI Toolkit starts at the top: turn the vertical around. Recent uGUI has a ready *Safe Area* component.
- **In uGUI, one thing that changes rebuilds the whole canvas.** Separate what changes on every frame from what is still. Turn off *Raycast Target* where there is no click.
- In UI Toolkit, use the usage hints on what moves, and keep the images in the atlas.
- Text: SDF fonts, with a fallback font for names of players, and the characters in `unity-characters.txt`, which `typography` writes.

## Unreal: which system

UMG for screens. **CommonUI** when there is a controller or several platforms: it sends the input to the active screen and draws the right buttons. MVVM to bind data: read its state in the version. To program: `ue-ui-umg-slate`.

## Unreal: after the effects

- Widgets on the viewport are drawn after the image: right color.
- **Widget Component:** in *Screen* space, it is drawn on the screen, always on top and with the right color. In *World* space, it is a mesh in the scene: walls hide it, and it goes through tone mapping, exposure and bloom. The usual complaint is "washed out".
- What to do, in order: use *Screen* space; if it has to be in the world, a material that is drawn after tone mapping, if the version offers it for translucent ones; as a last resort, correct the color on a screenshot.
- Tests in an empty level hide the problem: use the darkest and the brightest map, because automatic exposure changes it.
- Circles on the ground: decal, with the color chosen from a screenshot.

## Unreal: scale, safe area, cost

- Project Settings, User Interface: the *DPI Scale Rule* and its curve. Project fonts: look at the font resolution, 72 or 96, before comparing sizes with the drawing.
- A **Safe Zone** widget around what must be seen. The designer shows the red area.
- **Bindings run on every frame.** Update by event. Mark as *Volatile* only what changes all the time. Fewer Canvas Panels inside one another. Rich Text is expensive.
- *Draw at Desired Size* in a Widget Component costs when it changes every frame.
- A Retainer Box draws a set less often, in exchange for memory.

## A 3D piece inside the interface

- **Unity:** a camera of its own that draws to a *Render Texture*, in a layer with its own light, shown as an image. Turn the camera off when the panel closes. In uGUI, the object may also be in the canvas of a camera.
- **Unreal:** *Scene Capture 2D* to a render target, used in an interface material. Capture on demand, not on every frame. Lights and sky of the level enter the capture: isolate the piece, or show only what is on the list.
- For a list of many items, use the ready icons (`menus-icons.md`), and the live piece only for the chosen one.

## Mistakes

- Interface in the main camera, corrected by "a brighter red".
- One canvas or widget component per enemy, updated every frame.
- Resolution of the game reduced by the upscaler and the interface reduced with it: it is drawn at the final resolution.
- Text approved in the editor's window, and never in the built game on the target screen.
