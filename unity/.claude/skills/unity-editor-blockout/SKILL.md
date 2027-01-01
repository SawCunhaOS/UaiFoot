---
name: unity-editor-blockout
description: "Builds a level blockout in the Unity 6 Editor with ProBuilder, grid"
# full-description: Builds a level blockout in the Unity 6 Editor with ProBuilder, grid, colors by function and measured pieces, ready to play and hand to art. Use when the user mentions ProBuilder, blockout, greybox, whitebox, a level prototype, modeling walls or stairs in Unity or exporting to FBX. Not for deciding the layout (gd-level-design), terrain (unity-editor-terrain) or 2D tile levels (gd-levels-2d).
---

# Blockout in Unity with ProBuilder

**Single goal:** turn the plan from `gd-level-design` into a playable gray level with correct measures.

**Team:** one `game-programmer` (Sonnet) builds, only one at a time in the editor. Scripts the scene uses can go to another, at the same time. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research before changing anything

1. **Version:** see `com.unity.probuilder` in `Packages/manifest.json`. **In version 6 the ProBuilder window no longer exists.** Tutorials for 5, including Unity's e-book, show buttons that moved.
2. **How it works and is applied:** `references/research.md` has the version 6 paths.
3. **What is expected:** read the metrics and piece list in `docs/design/levels/`. Without metrics, measure the character first, because a beautiful corridor of the wrong width goes to waste.

## Prepare

1. *Window > Package Manager*: install ProBuilder.
2. On the package page, under **Samples**, import the **URP** or **HDRP** support. Without it, vertex colors do not appear.
3. Turn on the grid: **Grid and Snap** overlay with **Grid Snapping**, and rotation on **Global** in **Tool Settings**. Use the kit's unit (for example 1 m, with 0.25 m for detail).
4. Put a dummy the size of the character in the scene. It stays on every screen as a ruler.

## Build

1. **Large volumes first:** floor and masses. Overlay **Tools > New Shape** (a long click chooses the shape: Cube, Stairs, Arch, Door and others). Type the measures in **Shape Settings** before drawing.
2. **Irregular rooms:** **New PolyShape**, draw the outline and extrude.
3. **Edit:** select the object, activate the **ProBuilder** context in the Tools overlay and cycle vertex, edge and face with **G**. **Esc** returns to the GameObject context. Actions are on the right-click menu.
   - *Shift + drag* a face or edge: extrudes.
   - *Alt + U*: Insert Edge Loop, to split a wall and open a door.
4. **Play now.** With floor and critical path ready, press Play before making detours.
5. **Colors by function**, always the same in the project: *Tools > ProBuilder > Editors > Open Vertex Color Editor*.

   | Color | Function |
   |---|---|
   | Gray | Static |
   | Blue | Interactive |
   | Red | Breaks or hurts |
   | Green | Critical path |
   | Yellow | Goal or reward |

   These colors are for the **ground and walls**. Units, towers and items use the colors of their role in `art.md`. Add a signal besides color (shape or text) for people who do not distinguish colors.
6. **Triggers:** *Tools > ProBuilder > Object > Set Trigger* creates the trigger collider and hides it in Play.
7. **Turn into a prefab** every piece used three times or more (`unity-editor-scene-prefabs`).
8. **Annotate the scene:** floating texts with the intention ("here the player sees the tower").

## Hand over to art

1. Freeze the layout after the playtest, not before.
2. Export: right-click in the Hierarchy, **Export To FBX** (FBX Exporter package), or *Tools > ProBuilder > Export* for OBJ, STL, PLY and Asset.
3. Send a screenshot with measures and the color table along with it.
4. Keep the blockout disabled in the scene, as a collision reference.

## Check

- The critical path was played from start to finish in Play.
- Doors, gaps and covers match the metrics table. Measure, do not eyeball.
- The camera does not go through walls in tight places.
- There are no cracks where the character falls or gets stuck.
- An outsider found the exit without help.

## Pitfalls

- **Detailing early.** Bevels and textures in the blockout make people defend the room instead of changing it.
- **Boolean, Bezier Shape and meshes as assets are experimental** and off by default (*Preferences > ProBuilder*). They can generate bad geometry. Prefer splitting the face.
- **Edge Loop stops at triangles.** Keep four-sided faces.
- **A reimported mesh** is no longer ProBuilder. Use **ProBuilderize** if it must be edited.

## Code skills to combine

`using-unity` (fix-3d-physics-collisions), `unity-navmesh`, `level-design` (lock checks).
