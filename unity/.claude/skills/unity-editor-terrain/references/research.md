# Research: Terrain and Terrain Tools

Checked on 2026-12-28 in the documentation of Terrain Tools package 5.3.4.

## How it works
Terrain stores heights in a heightmap, textures in weight maps per layer, and trees and details in their own lists, all in a `TerrainData` asset. The Terrain Tools package adds tools to what ships with Unity:

| Group | Tools | Serves |
|---|---|---|
| Sculpt | Bridge, Clone, Noise, Terrace | Links, repetition, variation, steps |
| Effects | Contrast, Sharpen Peaks, Slope Flatten | Enhance or soften relief |
| Erosion | Hydraulic, Thermal, Wind | Natural look |
| Transform | Pinch, Smudge, Twist | Shape adjustment |

**Brush Mask Filters** decide where the brush acts. Those that read the terrain: Aspect, Concavity, Height, Slope, Layer. There are also math filters.

**Terrain Toolbox**: create several blocks, import RAW, change settings in batch, export heightmap and splatmap, and view the altitude map in colors.

Bridge: hold Control and click the start; release and click the end.

## How it is applied
- Block, play, nature, path, texture, vegetation.
- Unity's e-book recommends procedural work for large environments and manual work where the player stops.

## What to expect
- From a high point, the next goal can be pointed out.
- The trail reads by its shape and lack of vegetation, not only by texture.

## Sources
- https://docs.unity3d.com/Packages/com.unity.terrain-tools@5.3/manual/index.html
- Official `edit-terrain` skill: https://github.com/Unity-Technologies/unity-agent-plugin (lists the manual pages by subject)
- https://unity.com/pt/blog/games/e-book-for-level-designers
