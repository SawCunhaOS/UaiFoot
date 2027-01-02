---
name: meshmind-character
description: "Plans and guides the making of an animated 3D character or creature for any"
# full-description: Plans and guides the making of an animated 3D character or creature for any engine and art style, covering body regions, polygon budget as a conversation, fur, feathers or scales, clothes that can be swapped, fabric, skeleton, weights, a face that talks and blinks, clips, and moving parts of objects such as doors, wheels and chains, and checks the exported GLB with real numbers. Use when the user wants an anthropomorphic animal, a person, a monster or a mascot for a game, asks how many triangles a character should have, how to make fur, clothing or fabric, which bones a tail, ear, door or vehicle needs, how to split a body into parts, or which animations to use. Not for a static prop from request to delivery (meshmind-asset), finding why an existing rig deforms badly (meshmind-rig-check), UV, bake, LODs and export of a finished mesh (meshmind-finish), or import settings inside Unity (meshmind-unity).
---

> **Note from skills-jogo, not from the author:** it works with the MeshMind MCP server, which this installer already set up, and with Blender 5.2 LTS, which the user installs. No meshmind tools in the session? Say so, and point to art-tools-3d, 'Who makes the model'. Read `references/meshmind.md` of art-tools-3d first: it says what comes from the documents of the game, which agent does each part and what goes back. The `neural_*` tools make content with AI: `art.generative_3d` in the configuration says whether they may be used. The list of clips is docs/design/animation.md (art-animation-3d), and who the character is comes from docs/design/story/bible.md: do not ask again what they answer.

# Characters, creatures and parts that move

Goal: a character sheet the user agreed with, parts that follow it, and an exported file whose skeleton, weights and clips were checked. Answer in the language of the user.

It serves any animal or creature, any style and any engine. Those are answers of the user, never defaults of this skill.

## What the tools do, and what they do not

| Step | With what |
| :-- | :-- |
| Body | A neural backend for a draft, from one picture or several sides of the same character (`meshmind:neural_split_views`, then `views`), the user's own mesh, or a person modeling. Sculta is not meant for it |
| A torn or fused body, such as the draft of an AI model | `meshmind:mesh_rebuild`, with the points of `meshmind:rig_landmarks` |
| Skeleton and weights | `meshmind:rig_landmarks`, then `meshmind:rig_create`. For a creature they do not fit, `meshmind:neural_rig_mesh` |
| Look at it bending | `meshmind:rig_pose_test` |
| Mouth that opens, teeth, tongue, blinking, speech and moods | `meshmind:face_landmarks`, then `meshmind:face_create` |
| Clothes | `meshmind:garment_from_body`, `meshmind:rig_transfer_weights`, `meshmind:body_hide_covered` |
| Fabrics | `meshmind:texture_create`: 13 made for clothes, in three styles |
| Fur | `meshmind:fur_tufts` for the outline; the texture for the rest |
| Clips | `meshmind:clip_import`, `meshmind:clip_create`, `meshmind:neural_make_motion`, seen with `meshmind:clip_preview` |
| Doors, wheels, drawers | `meshmind:part_set_joint` |
| UV, bake, LODs, export | The tools of `meshmind-finish` |
| Check of the file | `meshmind:rig_inspect`, also inside `meshmind:asset_validate` |

**No tool yet:** painting markings, nose wrinkles and face tracking, collars, pockets and folds of clothes, fur cards with transparency, long hair, cloth simulation. Those are for a person in Blender. Say it before starting, not at the delivery.

These tools were tested on simple test characters and on two sample models, not on a finished game character, and not in an engine. Expect a round or two of corrections at the shoulders, the hips and the base of the tail.

## Steps

1. **Sheet.** Ask for what is missing with `references/character-sheet.md`, in one message, each question with a suggested answer. Then wait.
2. **Budget.** Talk about it with `references/budget.md`. The numbers there are a start for the conversation. The user decides, and only then a limit exists. Reopen it whenever a part turns out to need more or less.
3. **Parts, in this order,** reading the reference of each when its turn comes:

| Part | Read |
| :-- | :-- |
| Body, regions, loops, kinds of legs | `references/body.md` |
| Skeleton, weights and poses to test | `references/skeleton.md` |
| Face: mouth, teeth, tongue, eyelids, moods | `references/face.md` |
| Clothes and what they hide | `references/clothes.md` |
| Fabric textures | `references/fabric.md`, and `references/fabric-styles.md` to create them: realistic, cartoon or wild |
| Fur, and notes on feathers and scales | `references/fur.md` |
| Clips, retargeting and loops | `references/animation.md` |
| AI models for skeleton and movement: which fit, which may be sold | `references/animation-models.md` |
| Doors, wheels, drawers, chains | `references/moving-objects.md` |
| What changes between engines | `references/engines.md` |

   The body and the skeleton come first because clothes and fur copy their shape and weights. A change in the body later means redoing both.
4. **Work in this order,** showing the picture of each step to the user before the next:

   1. From pictures? Read `picture-to-mesh.md` of `meshmind-shape` first: several sides make one model, and the draft needs `mesh_rebuild` before anything else. Body with its final shape, transforms applied, front to -Y, feet at the origin, **already reduced to its share of the budget**: `meshmind:mesh_retopo` (decimate), or by hand when the face and elbows matter. Clothes and weights are as dense as it. One mesh, plus eyes, teeth and the like apart.
   2. UV, textures and bake of the body. Fur takes its color from them.
   3. `rig_landmarks`: open the picture, correct the points, repeat. Then `rig_create`.
   4. `rig_pose_test`. Bad joint? Move the landmark a little, or correct the weights in Blender. Do not go on with a bad shoulder: clothes copy it. `rig_create` stops when a point is outside the body: show the picture, and correct it with the user.
      **Does it talk or blink?** The face comes here, before the clothes and the fur: `references/face.md`. The cut needs a yes from the user.
   5. Clothes, one at a time, from the inner layer to the outer, and `rig_pose_test` with `body`.
   6. Fur, with `avoid` naming the clothes that always cover it.
   7. Clips, and `clip_preview` of each.
   8. `body_hide_covered` for the outfit, in a copy of the file, since it cuts the body.
   9. UV and bake of the clothes, LODs of each mesh, `meshmind:lod_compare` with the camera of the sheet, export.
5. **Check the file.** `meshmind:rig_inspect` on the exported GLB, with `humanoid: true` when human clips will be used and `looping_clips` with the names from the sheet. Then `meshmind:asset_validate` with `glb_path`, and with `tris_max` and `part_limits` copied from the sheet.
6. **Fix the cause.** Never raise a limit to make the gate pass. If the part does need more, that is a question for the user, and the answer goes in the sheet first.
7. **Deliver** with `meshmind:asset_handoff`: the files of each engine and a document that whoever imports can follow without this skill. Say what was not checked. Say which poses and clips were looked at. The file alone does not show how the body bends.

FBX is not read by the check. For an FBX delivery, export a GLB of the same scene to a work folder and check that one.

## AI models: one at a time

**AI is optional here:** `rig_create`, clothes, fur and `clip_import` do not use it. When it is used, a skeleton, a clip and a mesh may each come from a different model. They run **one after the other**: look whether one is open, wait for it to end, load yours, save its result, let it close. Two together do not fit in 8 GB of video memory, and can freeze the computer. It makes no difference who opened the first: you, a subagent, another conversation or the user.

- `meshmind:neural_generate_asset` waits its turn. `state: waiting` means that nothing was started: call again with the same arguments.
- The same goes for `meshmind:neural_rig_mesh` (UniRig) and `meshmind:neural_make_motion` (Kimodo). `meshmind:neural_character_models` says if they are installed.
- Another model, with no tool here? Look at `meshmind:gpu_status`, and put its `run_prefix` before the command: it waits for the card and then starts. Run it in the background.
- Close servers and demo pages when done: a model that is open and idle still holds the memory.
- A program of the user has the card and is idle? Ask the user to close it. Never do it yourself.
- Subagents may prepare different parts at the same time, but only one of them may be using a model.

## Only what may be sold

Everything that goes into the asset has to allow **personal and commercial use**: models, clips, textures, meshes and programs. `references/sources.md` and `references/animation-models.md` say which do.

- Ask where each file of the user came from, and pass it in `license_id`, `own-work` when the user made it. Without it the asset is recorded as not cleared.
- Refused for the license? Offer another way. Never accept a restricted license to get past it.
- From Fab with the Standard license, or from Mixamo: fine inside the game, and never delivered as a loose file or put in a public repository. Marked "NoAI" on Fab: its terms forbid giving it to generative AI programs, so do not open it here.

## How sure each statement is

The references mark where each statement comes from. Keep the difference when you tell the user:

- **[source]**: read in the documentation or paper listed in `references/sources.md`.
- **[measured]**: measured by us, on the models named there.
- **[practice]**: common in the trade, not confirmed in a primary source.
- **[proposal]**: our suggestion. A start, to be changed.
- **[untested]**: a method that nobody ran with these tools yet.

A number with no mark is not a rule. For a decision that is expensive to undo, test on one part before doing all.
