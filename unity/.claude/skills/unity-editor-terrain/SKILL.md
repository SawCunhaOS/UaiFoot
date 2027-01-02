---
name: unity-editor-terrain
description: "Creates and sculpts terrain in the Unity 6 Editor with the Terrain system"
# full-description: Creates and sculpts terrain in the Unity 6 Editor with the Terrain system and the Terrain Tools package, with heightmap, layers, erosion, trees and grass serving gameplay. Use when the user mentions Terrain, heightmap, a mountain, a valley, painting ground textures, grass, trees, erosion or Terrain Toolbox. Not for buildings and interiors (unity-editor-blockout) or editing terrain by script (the edit-terrain skill, inside using-unity).
---

# Terrain in Unity

**Single goal:** make a terrain that guides the player and survives production, from block to detail.

**Team:** one `game-programmer` (Sonnet) builds, only one at a time in the editor. Scripts the scene uses can go to another, at the same time. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research before changing anything

1. **Version:** of Unity and of `com.unity.terrain-tools` in `Packages/manifest.json`.
2. **How it works and is applied:** `references/research.md`.
3. **What is expected:** read the plan in `docs/design/levels/` and gather 3 photos or relief maps of the place. If the map was not played in gray yet, `../gd-level-design/references/map-prototype.md` first.

Decide whether Terrain is really needed. A small-map, top-down or stylized game is usually simpler with meshes from `unity-editor-blockout`.

## Steps

1. **Define before sculpting:** size in meters, maximum height and heightmap resolution. Changing later resamples or loses relief.
2. **Create:** *GameObject > 3D Object > Terrain*. For several blocks or to import a heightmap, use the **Create New Terrain** assistant in the **Terrain Toolbox**.
3. **Sculpt from large to small**, in the Terrain Inspector, *Paint Terrain*:
   1. Masses: Raise or Lower and Set Height for playable plateaus.
   2. Paths: *Sculpt > Bridge* joins two points; *Sculpt > Terrace* creates steps.
   3. Naturalness: *Erosion > Hydraulic*, *Thermal* or *Wind*.
   4. Cleanup: Smooth Height where the player walks.
4. **Play at each stage.** Check slope with the real character. Where they should not climb, make the shape say so.
5. **Paint layers:** few (4 is a good start), each with one message: trail, grass, rock. Use **Brush Mask Filters** for *Slope* and *Height* so rock falls on the hillside by itself.
6. **Open caves** with Paint Holes and close them with a mesh.
7. **Vegetation last:** trees and details dense off the path and sparse on it. The clearing guides the eye.
8. **Split large maps** into neighboring Terrains and keep the borders connected.

**A real place:** elevation data with a license that allows selling, registered in `art.md`. Convert it with the commands of the guide below. Import it as 16-bit RAW in the Terrain's settings (*Import Raw*) or by the Terrain Toolbox, square, 2ⁿ + 1 points per side, and take width, length and height from the data. Then shrink and simplify for the game: `../gd-level-design/references/map-prototype.md`, "Map of a real place".

## Check

- The path reads in gray, without texture.
- The character neither slides nor gets stuck on the critical path.
- There is no visible seam between blocks.
- Performance measured from the worst viewpoint, with the Profiler, on the target machine.
- The `TerrainData` is under version control (it is an asset separate from the scene).

## Pitfalls

- **Duplicating the Terrain in the scene** makes both copies use the same `TerrainData`: sculpting one changes the other. Duplicate the asset too.
- **Erosion undoes plateaus and paths.** Erode only after the plan passed in gray, and then set the height of plateaus and paths again, with Set Height.
- **A mountain as an invisible wall.** If it looks climbable, players will try.
- **Dense grass** is usually the scene's largest cost. Reduce distance and density before blaming the relief.

## Code skills to combine

`using-unity` (edit-terrain: runs in the open Editor), `unity-navmesh`, `procedural-gen`, `performance-optimization`.
