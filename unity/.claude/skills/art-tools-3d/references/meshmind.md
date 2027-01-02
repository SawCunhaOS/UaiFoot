# MeshMind inside the flow of the game

MeshMind (partner skills `meshmind-*`, version 0.5.0 or newer) makes the file. This set decides what it should be, and puts it in the game. This page is the joint between the two. How to use each tool is in the partner skills.

## Contents

- Which path
- From the idea to the game
- Who does what
- What goes into the sheet, without asking again
- What comes back
- A trap seen in the 0.5.0
- AI, and the decision of the user
- The computer
- What has no tool

## Which path

| The piece | Leads | Skeleton? |
|---|---|---|
| **Hard piece that stays still:** barrier, sign, furniture | `meshmind-asset` | No |
| **Piece with parts that turn or slide:** turret, wheel, door, chest | `meshmind-asset`, and `meshmind-character` only for the pivots (`moving-objects.md`) | No: a part with its own pivot |
| **What bends:** person, animal, creature, rope, tentacle | `meshmind-character` | Yes |
| **A face that talks, blinks, has moods** | `meshmind-character` (`face.md`), on a body with skeleton | Jaw, tongue and eyelids |
| **Clothes, fur, accessory** of a character | `meshmind-character` | The one of the body |
| **A model that arrived**, bought or from an artist, and needs UV, LODs, clothes or another skeleton | `meshmind-finish`, or `meshmind-character` | Depends |
| **Only a shape to test** in a prototype or blockout | `meshmind-shape`, stopping at the draft | No |

Organic and **without AI**? MeshMind does not sculpt a body. The body comes from the user, an artist or a library with a license; from there on, skeleton, clothes, fur and clips need no AI.

## From the idea to the game

| Stage | In this set | In MeshMind |
|---|---|---|
| 1. Who and why | `gd-story-bible` for the character, `naming.md` for the name | |
| 2. Look and budget | `art-direction-3d`, and the sheet of the piece in `art.md` | |
| 3. Movement | `art-animation-3d`: the list of clips in `docs/design/animation.md` | |
| 4. Task | `game-task`: **one piece, one task.** A character is several (below) | |
| 5. Sheet and form | The user approves the form, turning it in the page of `model_viewer` | `meshmind-asset` or `meshmind-character` |
| 6. UV, texture | One place for the color: bake there, or `textures.py` here | `meshmind-finish`, `texture_create` |
| 7. Skeleton, face, clothes, clips | `game-art-reviewer` looks at each sheet. The cut of the mouth needs a yes from the user | `rig_create`, `rig_pose_test`, `face_landmarks`, `face_create`, `clip_preview` |
| 8. Far versions | The camera of the game decides where each one enters | `mesh_generate_lods`, `lod_compare` |
| 9. Deliver and check | `check_model.py` of `art-import-3d`, on the GLB | `asset_handoff`, which exports, validates and writes the document |
| 10. Into the engine | `art-import-3d`, `unity-animation` or `ue-animation-system` | `meshmind-unity` |
| 11. In the game | Test scene, `game-art-reviewer`, `game-tester` | |
| 12. Store | `check_model.py --origins`: credits and what to declare | The `.provenance.json` of each file |

**A character as tasks**, each one seen and approved before the next, because each copies the one before:

1. Body with its final shape, UV and texture, standing still in the test scene
2. Skeleton, with the sheet of poses approved
3. The first three clips, walking in the game
4. The face, if the camera gets close or it talks
5. Each piece of clothing that is swapped, and fur
6. The other clips, and the far versions

Order the body in gray first, and prove the mechanic with it. Clothes and fur for a character whose size still changes are thrown away.

## Who does what

MeshMind speaks of subagents of its own. Installed by this set, ours do it:

| Role there | Here | Rule |
|---|---|---|
| Coordinator | The main conversation | Asks the user, keeps the sheet |
| `asset-shaper`, `asset-finisher` | `game-artist` | One per piece: two do not write in the same `.blend` |
| `asset-reviewer` | `game-art-reviewer` | Did not make it. Opens the pictures before reading the numbers |
| Import and code: outfit exchange, springs, doors | `game-programmer` | Receives `delivery/` and the `.joints.json` |

Different pieces go in parallel, **except for AI models: one at a time on the whole computer.**

## What goes into the sheet, without asking again

| Question of the sheet | Answer is in |
|---|---|
| Engine, pipeline, weakest machine | `docs/technical/architecture.md`, `docs/design/art.md` |
| Camera: nearest, usual and farthest distance, field of view, how many together | `art.md`, line "Camera". Missing one? Measure it in the test scene, and not by guess: `lod_compare` depends on them |
| Talks, blinks, moods | The lines in `docs/design/story/`, and how close the camera gets. Below about 200 pixels of height, no face |
| Style, colors, wear | `art.md`, `palette.json`. `texture_create` takes the hex of the role |
| Who it is, clothes, what it carries | `docs/design/story/bible.md` |
| Clips, which ones loop | `docs/design/animation.md` |
| Triangles | The budget of `art.md` is the start of the conversation. What the user agrees goes in `tris_max` and `part_limits` |
| Names | The standard of the project (`../../art-import-3d/references/delivery.md`): `SM_`, `SK_` |

Ask only for what is missing. What the user answers goes **also** into `art.md` or `animation.md`, or the next piece asks it again.

## What comes back

- `art/<Piece>/` holds the originals. From the folder of `asset_handoff`, **copy only the one of the engine** (`unity/` or `unreal/`) and `textures/`. With `gltf/` together, the model enters twice.
- **`<asset>.handoff.md`** is what `game-programmer` reads to import: sizes, far versions, materials, skeleton, clips, license. It does not replace the import settings of the project.
- **Distances of the far versions:** in `art.md`. In Unity they hold for a *LOD Bias* of 1.
- **`docs/design/art.md`**, table of pieces: triangles measured, agent, hours, state, license.
- **`docs/design/animation.md`**: source and license of each clip, and the seconds after the cut.
- **`<asset>.joints.json`**: pivots, axis and limits for whoever programs doors, wheels and turrets. Blender is Z up: X stays, Y and Z change places in Unity.
- **What was not checked**, copied from `not_checked`, in the task. MeshMind opens nothing in an engine: bending, springs and LODs are approved in the game.

## A trap seen in the 0.5.0

On a simple test head, `face_create` left 16 faces without area, and the gate failed with `GEO_ZERO_AREA`. **Do not run `mesh_repair` after the face:** there it broke the edges of the mouth. Repair before, and validate before and after. If the error only shows after the face, keep the file, say so to the user and look at the mouth in the engine.

## AI, and the decision of the user

`art.generative_3d` in the configuration:

| Value | Model from a picture (`neural_generate_asset`) | Skeleton (`neural_rig_mesh`), movement (`neural_make_motion`) |
|---|---|---|
| `ask` | The user decides first | The user decides first |
| `no` | No | No |
| `rig` | No | Yes |
| `yes` | Yes | Yes |

Put on the table before the answer: the store asks for it to be declared (`store-steam`), it needs a video card and a program installed apart, and the result is a **draft**, which goes through `mesh_rebuild` and the rest of the path. Then write the value. Everything else in MeshMind works without AI.

- **Several pictures of the same character make one model:** `views`, with front, back and sides. Open arms, hands away from the body, **mouth closed and eyes open**: `face_create` opens the mouth afterwards, without AI.
- **Only what may be sold:** never `accept_restricted_license` to get past an error.
- **One at a time.** `gpu_status` before, and `run_prefix` for a program without a tool. `state: waiting` means call again, and not another way.

## The computer

- Blender 5.2 LTS, and the server that the installer turns on. Check: `uv run ../game-tools/scripts/tools.py --root .`, and `blender_status` of MeshMind.
- UniRig and Kimodo are optional, and point to folders of this computer: `MESHMIND_UNIRIG_CWD`, `MESHMIND_KIMODO_CMD` and others, in the guide of MeshMind (`docs/character.md`). Put them in the **variables of the system**, and not in `.mcp.json`, which goes to git. Claude Code and OpenCode pass them on. For Antigravity, the installer copies them into its file: run it again after changing one.
- The server costs about 14 thousand tokens in the agent that loads every tool on opening.

## What has no tool

Nose wrinkles, cheeks that puff, face tracking, collars, pockets and folds, long hair, fur with transparency, simulated cloth, sculpting by hand. An eye painted on the skin blinks, but does not look aside: for that, it is a separate piece. For those, a person in Blender (`game-business` for the contract), or the cheap way of the engine: `../../game-systems-3d/references/physics-characters.md`. Say it when planning, and not at the delivery.
