# Unreal

Verified on pages of 5.9, with some of 5.6. Confirm in the project's version.

## Contents
- Before exporting
- Import
- Collision
- Sockets
- Skeleton
- Nanite and levels of detail
- A standard for all

## Before exporting

- **Centimeters.** A person has 180, not 1.8.
- **The pivot is the origin of the file** (0,0,0), not the center of the object. Put the piece on it before exporting.
- One file per piece, or named objects if they go together.

## Import

- **Interchange** is the new importer. glTF goes through it. For FBX, the 5.9 page still calls it experimental, and what runs by default may differ: type `Interchange.FeatureFlags.Import.FBX` in the console to see which importer the project uses, and keep the same one for all pieces.
- Do not create materials and textures on every import: use an instance of the project's master material.
- *Combine Meshes* joins everything into one: off for what has moving parts.

## Collision

Names in the file, and the engine recognizes them. `Piece` is the **exact** name of the visible mesh, or the collision is not linked:

| Prefix | Shape |
|---|---|
| `UBX_Piece_01` | Box |
| `USP_Piece_01` | Sphere |
| `UCP_Piece_01` | Capsule |
| `UCX_Piece_01` | Any closed and convex shape. Several for a shape with a hole |

- **Simple** serves movement and physics. **Complex** is the mesh itself, for precise queries such as shots.
- *Use Complex Collision As Simple*: still scenery only. What uses it cannot be simulated by physics.
- See it: Static Mesh editor, or *Show > Collision* in the viewport.

## Sockets

An object named `SOCKET_Piece_01` in the file becomes a socket: muzzle of the weapon, point of smoke, place for loot. It may also be created in the editor.

## Skeleton

- Skeletal Mesh only for what bends. Turret and wheels can be separate Static Meshes in a Blueprint, except in Chaos Vehicles, which asks for a skeleton with a bone per wheel.
- **Clothes that are swapped:** *Leader Pose Component*, simple, one draw per piece; or *Skeletal Mesh Merge*, which joins them and, by default, loses the morph targets: leave the face out.
- **Tail, ears, skirt:** springs in the *Anim Blueprint* (*Spring Controller*, *AnimDynamics*, or KawaiiPhysics, MIT), **or** in the clip, and never both.
- To share animations between skeletons: **IK Rig** and **IK Retargeter** (`ue-animation-system`).

## Nanite and levels of detail

- **Nanite** for solid and opaque pieces: it replaces the levels of detail. It does not serve translucent. Masked materials (leaves) cost much more than opaque ones: Epic recommends real geometry.
- Movement of vertices in the material (wind, wobble) also costs: limit it by distance and with the maximum displacement.
- Without Nanite, generate levels of detail with a *LOD Group*. All levels share the pivot.
- Weak machine, phone, VR or web: decide without Nanite from the beginning.

## A standard for all

Import settings are remembered from one time to the next, and that is not a standard. Write the project's in `docs/`, use *LOD Groups* and the *Data Validation* plugin to refuse names and settings outside the rule, and an Editor Utility or Python script for batches.
