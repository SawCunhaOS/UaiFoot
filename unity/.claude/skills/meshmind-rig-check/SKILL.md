---
name: meshmind-rig-check
description: "Guides a manual audit of a game character rig in Blender 5.x and reports each"
# full-description: Guides a manual audit of a game character rig in Blender 5.x and reports each problem with its bone, vertex group or action, covering unapplied transforms, deform bone hierarchy, bone roll, left and right symmetry, unweighted vertices, more than 4 influences, broken constraints and drivers, IK flips, slotted actions and shape keys. Use when the user asks to check, review or debug an armature, rig, skinning or weight painting, says that a mesh deforms badly, that a knee or elbow flips, that vertices stay behind or that an animation breaks after export, or before exporting a rigged character to an engine. Not for static props (meshmind-finish), mapping the Humanoid Avatar inside Unity (meshmind-unity), planning the bones, clothes or clips of a new character (meshmind-character), or generating a rig automatically from a mesh.
---

> **Note from skills-jogo, not from the author:** it works with the MeshMind MCP server, which this installer already set up, and with Blender 5.2 LTS, which the user installs. No meshmind tools in the session? Say so, and point to art-tools-3d, 'Who makes the model'. Read `references/meshmind.md` of art-tools-3d first: it says what comes from the documents of the game, which agent does each part and what goes back. The report goes to whoever made the skeleton.

# Checking a game rig in Blender

Goal: a list of what is wrong, where, and how to fix it. Answer in the language of the user.

**Numbers first.** `meshmind:rig_inspect` on an exported GLB finds vertices without weight, sums, more than 4 bones per vertex, roots, bones without a pair, scale, and loops that do not close. No GLB? Export one to a work folder.

The rest is a **manual** audit: constraints, drivers, roll, IK and how the mesh bends. For those, the user looks in Blender with the steps in `references/checks.md`, or allows `meshmind:blender_exec_python`, which is off by default. Never report as checked something that nobody looked at.

## Steps

1. **Open it safely.** A `.blend` from outside may carry scripts. Keep Auto Run Python Scripts off and look at the Text Editor and the drivers before trusting it.
2. **Start from the complaint.** With a symptom, go to its row below. Without one, go through `references/checks.md` in order: the first items cause the others.
3. **Move it.** Put the character in the extreme poses of the game: squat, arms up, twisted torso. Most weight defects do not show in the rest pose.
4. **Report** in the format below. Fix only what the user asks for, in a copy of the file.
5. **Check again** after fixing, including the neighbors of what changed.

| Symptom | Look first at |
| :-- | :-- |
| Knee or elbow flips | Pole target angle, then a slight bend in the rest pose |
| Vertices stay behind | Vertices without weight, or a group whose bone was renamed |
| Limb shrinks when it twists | Missing twist bones, or weight in the wrong place |
| Mesh twists on one side only | Bone roll and `.L`/`.R` names |
| Fine in Blender, broken in the engine | Unapplied scale, more than 4 influences, animation not baked from the controls |
| Too many bones in the engine | Export without deform bones only: `references/export.md` |
| Animation gone after opening in 5.x | Action without a slot assigned to the object |

## Report

```
[error|warning] <object> / <bone, group or action>: what is wrong
  Cause: ...
  Fix: ...
Not checked: ...
```

An error breaks the game or the export. Everything else is a warning.
