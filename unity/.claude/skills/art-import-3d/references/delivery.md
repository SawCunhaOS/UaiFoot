# The delivery sheet

Send it filled in to whoever will make the model, or use it to judge a pack before paying. It says **how** the file must arrive. **What** the piece should look like is in the sheet of the piece, in `../../art-direction-3d/references/process.md`.

## Sheet

```markdown
Piece: ___  Used in: ___  How many at the same time: ___
Format: FBX or GLB, and the original file of the program
Unit: 1 = 1 meter (Unity) or centimeters (Unreal)   Size: L ___ x W ___ x H ___ m
Up: ___  Front: ___
Pivot: center of the base | axis of what turns | corner of the module
Module of the grid: ___ m. The piece stays inside its module
Triangles: up to ___   Materials: up to ___   Textures: ___ px, with ___ pixels per meter
Maps: base color (without light painted on it), normal (which green), mask (which channel is which)
Moving parts: separate objects, with the pivot on the axis: ___
Collision: simple pieces, named ___
Far versions: ___ levels, of ___ triangles
Skeleton: bones ___, influences per vertex up to 4, names ___
Names: ___
Clothes: separate meshes, on the same skeleton and the same rest pose: ___
Clips: ___, which loop: ___
License: ___  Author: ___
```

## Names

If the project has none, choose one and write it down. Epic publishes a standard with a prefix per type (`SM_` static mesh, `SK_` skeletal, `M_` material, `T_` texture) and a descriptor at the end. The community adds: no spaces or accents, two digits for variants (`_01`), and a suffix for the map (`_D` or `_BC` color, `_N` normal, a letter per channel in the packed ones). In Unity there is no official one: the same serves.

## Formats

| Format | Good | Watch out |
|---|---|---|
| **FBX** | Accepted by both engines and by almost every program. Skeleton and animation | Belongs to Autodesk. Units and axes vary with the exporter. Materials arrive incomplete |
| **glTF, GLB** | Open standard, by Khronos. Meters, Y up and materials defined by the standard: fewer surprises | It is a delivery format, not one for editing. In Unity it comes from a package (*glTFast*), and its animations need checking |
| **USD** | Whole scenes, exchange between large teams | More than a small team needs. Support varies |
| **OBJ** | Simple shapes | No skeleton, no unit |

Always ask for the original file too: without it, fixing something becomes redoing it.

## Modules

From Bethesda's talk on the pieces of Skyrim: every piece snaps to the same grid or to a multiple of it; the empty space around it is part of the piece; the pivot stays at the same point, usually the bottom center; and before producing, the set is stressed: turn a corner and come back to the start, stack, repeat ten in a row. What does not close shows up there.

## Judging a pack before buying

1. Published license, and whether it allows a sold game.
2. One piece in the test scene, beside an approved one, in the game's camera.
3. Pixels per meter, bevel and painted light like those of the project?
4. Number of materials: a pack with one material per piece weighs more than it looks.
5. Version of the engine and pipeline.
6. Does it have the original file?

## Where the facts came from

Checked in December 2026. Official: glTF 2.0 (Khronos), FBX SDK (Autodesk), names (Unreal documentation). From the studio: J. Burgess and N. Purkeypile, *Modular Level Design for Skyrim*, GDC 2013. Community: Unrealistic Style Guide, derived from Allar's. No survey with "the most used" import standard was found.
