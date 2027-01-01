---
name: meshmind-asset
description: "Leads the making of a game-ready 3D prop from a short request to the delivered"
# full-description: Leads the making of a game-ready 3D prop from a short request to the delivered file with the MeshMind MCP server, filling in a model sheet with the user (use, look, textures, separate parts), running the shape and finishing stages in order, stopping for the approval of the user and handing over the result. Use when the user asks to model, generate or create a new 3D object for a game, such as furniture, a door, a crate, a weapon or a modular piece, or wants a set of assets, or asks to continue an asset that is halfway, even if MeshMind is not mentioned. Not for a mesh that already exists and needs repair, UV, textures, LODs or export (meshmind-finish), a quick look at a shape alone (meshmind-shape), import problems in Unity (meshmind-unity), characters, creatures and their clothes (meshmind-character), rigs that bend badly (meshmind-rig-check), 3D printing, renders or films.
---

> **Note from skills-jogo, not from the author:** it works with the MeshMind MCP server, which this installer already set up, and with Blender 5.2 LTS, which the user installs. No meshmind tools in the session? Say so, and point to art-tools-3d, 'Who makes the model'. Read `references/meshmind.md` of art-tools-3d first: it says what comes from the documents of the game, which agent does each part and what goes back. The `neural_*` tools make content with AI: `art.generative_3d` in the configuration says whether they may be used. Without its own subagents, game-artist does the work of asset-shaper and asset-finisher, and game-art-reviewer that of asset-reviewer.

# From the request to a game-ready asset

Goal: one asset that looks like what the user asked for and that an engine can use as it is. Answer in the language of the user.

This skill leads: it talks to the user, keeps the model sheet and hands out the work. **Building and checking are done by subagents**, each with a clean context, so that scripts, logs and renders of one stage do not crowd the next, and whoever judges has not made the piece.

| Subagent | Does | Loads |
| :-- | :-- | :-- |
| `asset-shaper` | The shape and its changes | `meshmind-shape` |
| `asset-finisher` | UV, textures, LODs, export, gate | `meshmind-finish` |
| `asset-reviewer` | Looks at the pictures and compares with the sheet | nothing |

No subagents here? Load the skill of each stage when it starts, do the work yourself, and say in the delivery that nobody else reviewed it.

UV and bake are slow and have to be redone when the shape changes. So the shape is approved first, on a preview that takes seconds.

| Stage | Who | Ends when |
| :-- | :-- | :-- |
| 1. Model sheet | this one | **The user answered what was missing** |
| 2. Shape | `asset-shaper`, then `asset-reviewer` | **The user approved the shape** |
| 3. Finish | `asset-finisher`, then `asset-reviewer` | **The user approved the material** and the Quality Gate passed |
| 4. Unity, when it is the engine | `meshmind-unity` | The import list is checked or handed over |
| 5. Deliver | this one | The user has the files and the list of what was not checked |

Halfway through? Read "Where it is" in the model sheet and go on from there. Without a sheet, look at the files: an approved `.sculta` or `.blend` starts at stage 3, a file that passed the gate at stage 4. Write the sheet from what exists.

## 1. Model sheet

Call `meshmind:blender_status` and `meshmind:sculta_status`. For an organic shape, or when the user sends a picture to be turned into a model, also `meshmind:neural_list_backends`.

- **No `meshmind` tools?** Say that the MCP server is not connected and point to the installer or to "Ligar o servidor MCP" in `docs/installation.md` of the MeshMind repository. Do not replace it with a script of your own: the result would have no gate and no provenance.
- **No Blender?** The shape stage still works with Sculta alone. Say that finishing needs Blender 5.2 LTS.
- **How the shape is made** goes in the sheet. Furniture, architecture, weapons and machines: Sculta, which is exact and editable. Rocks, statues, creatures, or "make this picture 3D": a neural backend, if one is available. None is? Say so, and offer Sculta for a simple version. `asset-shaper` does both ways.

Read `references/model-sheet.md` and write the sheet. **Where it will be used, how it should look, the texture of each material and which parts are separate are always asked when the request does not say**, in one message, each with a suggested answer. Then stop and wait: modeling starts after the answer. With everything answered, show the complete sheet and go on without waiting again.

**A character or creature?** `meshmind-character` has the questions, the budget conversation and what has no tool yet. Load it before writing the sheet. For an object with parts that move, load it only to decide pivots and what moves.

The format is settled here, because stage 3 already exports: for Unity, the table at the top of `meshmind-unity` decides.

## 2 and 3. Working with the subagents

**The sheet is the memory they share.** They do not see this conversation, nor each other. Each call carries: the path of the model sheet, the files to start from, the output folder, and what to do in this round. What the user said about the asset goes into the sheet before the call, not only into the call.

**You are the only one who writes in the sheet.** After each answer, update "Where it is" and add one line to "History": who, what came out, what was decided. Do it before showing anything to the user, so that the work can be picked up by somebody else at any point.

**Everything of one asset goes in its own folder**, sorted as "Folders" of the model sheet says: `meshmind:asset_folder` creates it before the first file, and with `tidy: true` puts away what a subagent left loose. Call it after each stage. Give each subagent the subfolder it writes in, not the root.

**Read the `STATUS` of the answer:**

- `done`: send the pictures to `asset-reviewer`, with the sheet and without your opinion. Goes back? Return its list to the subagent that built, word by word. After 2 rounds of this without approval, show the user what is left.
- `question`: ask the user, write the answer in the sheet, and continue the same subagent.
- `blocked`: solve it, or tell the user what is missing.

**Continue the same subagent** when the tool allows sending it a message: it still remembers the script and what was tried. Otherwise call a new one with the sheet and the current files.

One asset has one builder at a time, because two would write in the same `.blend`. Different assets can run in parallel, each with its own sheet and folder. **The exception is the video card:** only one AI model runs at a time, or the computer may freeze. Send the assets that need a neural backend one after the other, each after the `STATUS` of the one before, and let the rest go on meanwhile. `meshmind:gpu_status` shows whether another conversation has a model open: wait for it too.

### The two stops

The approvals belong to this conversation: a subagent cannot ask the user in the middle of its work.

- **Shape:** picture, the page to turn the model, measures and assumptions shown; wait for the answer.
- **Material:** `lit` contact sheet shown before exporting; wait for the answer.

When the user said to go straight to the end, or nobody is there to answer, do not stop at these two: do one shape round by yourself and say so in the delivery. The questions of the model sheet are still asked.

`asset-finisher` returns before exporting, for the approval of the material, unless you tell it that the user wants no stops. For several assets, approve all the shapes first.

## 5. Deliver

The last review was of the exported file? If not, ask `asset-reviewer` once more, with the final pictures and the sheet.

The delivery goes to another skill, tool or person? `meshmind:asset_handoff` writes the folder with a document that explains itself.

Tidy the folder and add the final GLB to the page in `preview/`, with `meshmind:model_viewer`. Then give the user: the contact sheet, the page, the files, the updated model sheet, and a short table with dimensions, triangles per LOD, materials, texture size and the gate result. Name what was **not** checked (`metrics.checks_not_run`) and that nobody has opened it in the engine yet. A `.glb` opens in Blender with File > Import, not with File > Open.
