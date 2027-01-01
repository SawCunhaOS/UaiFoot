---
name: meshmind-shape
description: "Makes the shape of a 3D object, as a Sculta script for hard-surface objects"
# full-description: Makes the shape of a 3D object, as a Sculta script for hard-surface objects or from a picture with a neural backend for organic ones, previews it and changes it in rounds until the user approves, with no UV, texture or export. Use when the user wants only a blockout, a shape draft or a quick look at proportions, asks to change the proportions, parts or measures of a .sculta script, wants the raw mesh of a picture or of a sheet of props, or when meshmind-asset reaches the shape stage. Not for a complete new game asset (meshmind-asset), repairing, texturing or exporting a mesh (meshmind-finish), sculpting by hand, rigged characters, 3D printing, or drawing 2D concepts.
---

> **Note from skills-jogo, not from the author:** it works with the MeshMind MCP server, which this installer already set up, and with Blender 5.2 LTS, which the user installs. No meshmind tools in the session? Say so, and point to art-tools-3d, 'Who makes the model'. Read `references/meshmind.md` of art-tools-3d first: it says what comes from the documents of the game, which agent does each part and what goes back. The `neural_*` tools make content with AI: `art.generative_3d` in the configuration says whether they may be used.

# Shape rounds

Goal: a shape that the user looked at and approved. Answer in the language of the user.

Came here without a model sheet? Ask, in one message, where it will be used, the real size, and which parts move or come off. Textures can wait: this stage has none.

**From a picture, or an organic shape?** Read `references/picture-to-mesh.md` and use steps 4 to 7 below for the approval. The rest of this page is about Sculta.

Read `references/sculta-scripts.md` before writing the script. For what Sculta cannot describe, use `meshmind:mesh_create_primitive` with `dimensions` plus `meshmind:mesh_apply_modifier`, and preview with `meshmind:render_preview_views` in `clay` mode.

1. Write `<name>.sculta` and call `meshmind:sculta_preview`, with `glb_out` in `work/` (`shape_r1.glb`).
2. Open the PNG. A file that exists proves nothing. Look for:
   - Front and side: proportions, heights, thickness. Would a person of 1.75 m use this?
   - Top: symmetry, spacing, how far the legs are set back.
   - Every part of the model sheet is there, and the ones that move are separate. Nothing floats, nothing is sunk.
   - Seen small, is the object still recognizable by its outline?
3. Read the report: `F=` is the number of triangles, and it has to fit the category of the model sheet already here. Read `warnings`: a list of meshes left out of the scene is a missing part. Fix it before anyone sees the picture.
4. Something opens or comes off? Make a second picture without that part, from a copy of the script, so that the inside is seen and approved too.
5. Call `meshmind:model_viewer` with the GLB of **every** round, oldest first, always to the same `preview/<name>.html`: the user turns the model on the computer or phone, takes the parts apart and compares the rounds. A `.blend` instead of a script? `meshmind:asset_export` to `work/` makes the GLB.
6. **Show the picture and the page to the user**, with the measures and the assumptions, and ask: is the shape approved, or what changes?
7. Changes? Edit the script, write the next picture and GLB under a new name (`_r2`, `_r3`), and write the page again.

Stop here until the user approves. After 3 rounds without approval, go back to the model sheet: something in it is still unsaid. When the user said to go straight to the end, or nobody is there to answer, do one round by yourself and say so.

Return the approved `.sculta` or `.blend`, the picture, the page, the measures and the parts that move. The next stage is `meshmind-finish`; do not start it when the user asked only for the shape.
