# The visual budget

The limits come from **your fullest scene on the weakest machine**, not from a table on the internet. Published numbers belong to another camera and another amount of things.

## How to find it

1. Build the worst moment: the largest wave, all effects, all lights, the widest zoom. With blocks that already have the planned number of triangles.
2. Measure in a **built game**, on the target machine: `code-performance`.
3. Time per frame: 33.3 ms for 30 frames, 16.7 ms for 60. Leave room: the game still grows.
4. **Goal at the worst moment:** up to 80% of the time of the frame. The rest is for what is still missing. It is a working number.
5. Multiply the pieces until it breaks. Half of that is a comfortable limit to start.
6. Write the limit by kind of piece, and what is cut first.

## What costs, and what the art decides

| Cost | Art decision |
|---|---|
| Different materials and shaders | One shader for almost everything, one material per piece, variation by color inside the same material |
| Transparent things over each other | Smoke, glass and leaves: few, small, short. Cut the empty corners |
| Lights with shadow | One with shadow on weak machines, the others without. More only after measuring. In Unreal, MegaLights is made for many, on capable hardware |
| Very small triangles | Detail that takes less than a few pixels costs and does not show. Simplify far things |
| Characters with bones | Fewer bones and fewer materials in the ones that come in crowds |
| Textures | Size by the camera, compression, the same texture in several pieces |
| Pixels | Image effects cost by resolution, even on an empty screen |

## Far versions are a decision of look

Each lower level keeps the silhouette, the color of the role and the value. What goes first is small contrast and shine, which is what flickers from far away.

- The swap is approved with the camera moving, never still. If it is seen, change the distance or use the cross-fade by dithering, which costs drawing both for an instant.
- Seen from above with a fixed zoom, two levels may be enough.
- A flat picture (impostor) serves trees and buildings on the horizon, not what turns or takes part in play.

## By engine

- **Unity:** the SRP Batcher groups by shader: few shaders, many materials is fine. GPU Resident Drawer helps scenes with many equal things, and leaves out what uses material property blocks, or animation. Simplified versions: the import can generate Mesh LOD, which lowers triangles only; LOD Group also changes materials. Texture memory: play the fullest scene, read `Texture.desiredTextureMemory`, and set the budget a little above.
- **Unreal:** Nanite removes the worry about triangles in solid geometry, and not about materials, transparency or shadow of what is outside it. Lumen has its own slice: Epic aims at about 4 ms at 60 frames and 8 ms at 30, on consoles.
- **Steam Deck:** test at 1280×800. Valve asks for letters of at least 9 pixels there, and recommends 12.

## What to cut first

What the player does not miss. In general: resolution of soft shadows, number of things that cast shadow, image effects, density of grass, distance of small objects. **Never** the outline, the color or the light that tell friend from enemy. Make the "low" version part of the direction, with its own picture approved.
