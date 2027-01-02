---
name: art-import-3d
description: "Receives, checks and imports 3D models into Unity and Unreal"
# full-description: Receives, checks and imports 3D models into Unity and Unreal, with a delivery sheet for whoever makes or sells them, scale, axes, pivot, names, normals, collision, levels of detail, skeleton and textures, plus a script that measures glTF and GLB files. Use when the user mentions importing FBX, glTF or a purchased 3D pack, a model that comes in giant, tiny, rotated, black or with a wrong pivot, a collider that blocks a door, LOD, import presets, or what to ask of a 3D artist. Not for making models, deciding the style (art-direction-3d), 2D art (art-import-2d) or reducing the build size (partner unity-build-size).
---

# 3D models into the engine

**Single goal:** each model enters once, measured, and behaves like the others.

**Team:** independent packs go to one `game-programmer` each. Only one works in the editor at a time. `game-art-reviewer` compares with the sheet and with the approved pieces. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research before importing

1. **How it works:** engine, version and `docs/design/art.md` (scale, pixels per meter, budget, low version).
2. **How it is applied:** what is already in the project: folders, names, import presets, shader. Follow them.
3. **What is expected:** where the piece appears, at what size on the screen, how many at once, what moves and what it collides with.

## Steps

1. **Send the delivery sheet before the model is made or bought:** `references/delivery.md`.
2. **Register origin and license** in `art.md`. Without a written license, it does not enter.
3. **Measure the file:**

   ```bash
   uv run scripts/check_model.py car.glb --height 1.6 --max-triangles 6000 --max-materials 2
   ```

   It reads `.glb` and `.gltf`: size in meters, pivot, triangles, materials, textures, normals, UV, skeleton. Collision pieces (`UCX_`...) and far versions (`_LOD1`...) stay out of the count. For a file made with MeshMind it also reads the record of origin beside it, and refuses what has no license to be sold. **FBX is not read:** measure it in the editor, with the list of step 5, or ask for a GLB copy.
   **With a skeleton:** `rig_inspect` of MeshMind, if installed, on the GLB: weights, more than 4 bones per vertex, pairs, loops that do not close. The file does not prove how it bends: that is seen in step 5.
4. **Import one piece**, adjust, and only then save the settings as the standard for the rest: `references/unity.md` or `references/unreal.md`.
5. **Look at it in the test scene** next to the 1.8 m doll and an approved piece: size, front, pivot, normals, material, collision visible, each level of detail.
6. **The original does not go into the scene.** Make a prefab (Unity) or a Blueprint or a level instance (Unreal) with the model, collision and sockets. When the model is updated, the rest stays.
7. **Import the rest** with the standard and look at each one.

## The problem and the cause

| What is seen | Usual cause |
|---|---|
| 100 times larger or smaller | Meters against centimeters. Fix the export or the import factor once, never the scale of each object in the scene |
| Lying down, or facing the wrong way | Axes: each program has its own up and front. Turn it in the export, or convert the axes on import |
| Turns around a strange point | Pivot out of place, or transformations not applied before exporting |
| Black, or light coming from the wrong side | Inverted faces, normals missing, or negative scale (mirroring) |
| Relief that looks sunk | Green channel of the normal map |
| Seams or strange shading with a normal map | Tangents of another kind than those of the bake: MikkTSpace is the common one |
| Everything shiny, or everything matte | Roughness in place of smoothness, or a mask with sRGB on |
| Something invisible blocks the passage | One convex collision closing the opening: use several pieces |
| Pink (Unity), checkered gray (Unreal) | Material of another pipeline, or material missing |
| Pieces that do not fit | Pivot outside the grid, or measure outside the module |

## Check

- [ ] The script or the editor shows the size of the sheet, with a scale of 1 in the scene
- [ ] Pivot and front equal to those of the approved piece
- [ ] Triangles, materials and textures within the budget
- [ ] Simple collision, and the largest unit passes where it should
- [ ] Far versions approved with the camera moving
- [ ] Origin and license registered. Before publishing: `uv run scripts/check_model.py --origins art Assets/Art`, which lists licenses and what has AI
- [ ] Original file kept, and binaries in Git LFS or in a system with locking

## Pitfalls

- **Correcting in the scene** what is wrong in the file: the next instance comes in wrong.
- **Generating a mesh collision for everything.** It is the most expensive, and in Unity what moves with physics cannot use a concave one.
- **Turning on reading and writing of the mesh** in Unity for everything: it doubles the memory.
- **Importing the whole pack** to use three pieces. The rest enters the repository, and sometimes the game.

## Next

Is a piece missing, and nobody to make it? `art-tools-3d`, "Who makes the model". Pulls the shoulder, comes through the clothes, flips the knee? `meshmind-rig-check`. `art-direction-3d` to judge the look, `unity-editor-scene-prefabs`, `game-systems-3d` for vehicles and placement, `unity-animation` or `ue-animation-system` for the skeleton. `unity-build-size` for textures and compression.
