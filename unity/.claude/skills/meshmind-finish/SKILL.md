---
name: meshmind-finish
description: "Takes a 3D mesh whose shape is settled to a game-ready file with Blender 5.x"
# full-description: Takes a 3D mesh whose shape is settled to a game-ready file with Blender 5.x and the MeshMind MCP server, covering import, repair, decimation, UV, PBR and ORM bake, LODs and the distance where each comes in, preview renders, GLB or FBX export, the Quality Gate and a delivery folder with a document for whoever imports it. Use when a .blend, .glb, .fbx, .obj or .stl already exists and the user asks to fix, clean, reduce, unwrap, texture, bake, add LODs to, validate or re-export it for a game, when an exported asset fails the gate, or when meshmind-asset reaches the finishing stage. Not for creating a new object from an idea (meshmind-asset), changing proportions in a shape draft (meshmind-shape), Unity import settings, Mask Maps or lightmaps (meshmind-unity), bones and weights (meshmind-rig-check), 3D printing, renders or films.
---

> **Note from skills-jogo, not from the author:** it works with the MeshMind MCP server, which this installer already set up, and with Blender 5.2 LTS, which the user installs. No meshmind tools in the session? Say so, and point to art-tools-3d, 'Who makes the model'. Read `references/meshmind.md` of art-tools-3d first: it says what comes from the documents of the game, which agent does each part and what goes back. The color may come later, with `textures.py` of art-tools-3d: then deliver with UV and one material per part.

# Finishing in Blender

Goal: a file that passed the Quality Gate and still looks like the approved shape. Answer in the language of the user.

Settle before starting: the final name (`SM_CoffeeTable`), the category, the texture size and the format. `meshmind:profile_get` has the categories and their budgets. Without an answer, take the smallest texture of the category, FBX when there are LODs to deliver or the engine is Unity or Unreal, GLB otherwise, and say so. An object outside the list, such as a car, takes the category nearest in size.

**No word about the texture?** If the work includes texturing and neither the request nor a model sheet says which texture each material gets, ask before the UV, with two or three options per material. Do not fall back to flat color in silence. The same goes for parts that should be separate.

**The mesh came from the user?** Ask where it came from, because the license goes into the record at export. No answer: export without `license_id` and say that it is recorded as not cleared for commercial use. Work on a copy: `blend_out` in `source/`. Final files go to `delivery/`, tests to `work/`. Do only what was asked: someone who wants LODs did not ask for new textures. Then skip the steps below that do not apply, and still finish with "Export and validate", so that what comes back can be used.

**"Too heavy" has two meanings.** Triangles cost time to draw; textures make most of the size of the file. Measure both with `scripts/check_glb.py`, say which one weighs, and reduce that one. Smaller textures need a new bake at that size.

## Steps

Every tool reads `blend_in` and writes `blend_out`. Pass both, with the same path, to keep working on one file. Without `blend_out` nothing is saved; without `blend_in` the scene starts empty.

1. **Get the shape in.** From Sculta: `meshmind:sculta_prototype_to_blender` with `name` set to the final name (`SM_CoffeeTable`): brings every part, in place, joined into one object with the pivot at the base. One object means one atlas and one material. An existing mesh: `meshmind:scene_import_mesh`, or its `.blend` in `blend_in`. Add `normalize_on_import: true` only when `meshmind:scene_inspect` shows scale, rotation or pivot to fix: it moves the pivot to the base, which breaks a part that turns on a hinge.
2. **Something moves** (a drawer, a door in its frame)? Follow "Moving parts" below instead of step 1.
3. `meshmind:mesh_repair` with `triangulate: true`. It also welds what the import split at UV seams.
4. Over the budget? `meshmind:mesh_retopo` with `target_tris`. A neural mesh always is.
5. Materials: Sculta brings flat colors. For real wood, metal, stone or fabric, `meshmind:material_from_textures` with a CC0 set or one made with `meshmind:texture_create` (ArtCraft): read `references/textures.md`. For another flat color, `meshmind:material_assign_pbr` with the name the material already has.
6. `meshmind:uv_unwrap_and_pack` with the texture size and the `gutter` from the profile. A mesh that already has textures keeps them: the old layout stays in a second layer until the bake moves the colors to the new one.
7. **The mesh came from a picture?** `meshmind:neural_pixel_match` paints the picture over the side it shows, sharper than what the generator made. Pass a picture with a transparent background, the right `view`, and `license_id`. When the picture shows more than this object, pass all of them in `frame_objects`. Read the warnings: a different proportion means another view, and the result will be stretched. Compare before and after, and leave it out if it does not help.
8. `meshmind:bake_pbr_maps` (with `delight_albedo: true` when the color came from a picture, because light and shadow are painted in it). It covers all materials and connects the maps. Relief that follows the shape comes from a denser mesh in `high_object`: `references/surface-detail.md`.
9. `meshmind:render_preview_views` in `lit` and in `culling_magenta`. Open both contact sheets and check them with `references/render-review.md`.

**Stop:** show the `lit` sheet to the user before exporting, unless they asked to go straight to the end.

10. `meshmind:mesh_generate_lods` last. The levels copy the UVs and the material, so LODs made earlier cannot share the texture. Then `meshmind:lod_compare` with `camera_distances_m`, `camera_fov_deg` and `screen_height_px` from the model sheet: it finds the size on the screen where each level comes in without being noticed. Open its picture, and show it to the user. A level that is noticed at every size went too far: generate again with a larger ratio. One that comes in at the same place as the one before saves little: leave it out. No camera in the sheet? Ask; without an answer, use the defaults and mark them as assumed. `warnings` says that a level stopped above what was asked? The mesh is torn, and a smaller ratio changes nothing: rebuild it first, a character with `meshmind:mesh_rebuild`.

## Moving parts

1. **Import the parts separately:** `meshmind:sculta_prototype_to_blender` without `name`.
   - Slides (a drawer): add `scope: "parts"`. Each part gets its own pivot at the base.
   - Turns (a door, a lid): put the pivot on the axis in the script, `| pivot((x,y,z))` as the last step of the part, and import with `normalize_on_import: false`. Normalizing would move it back to the base.
2. `meshmind:mesh_join` once per group: the fixed parts into `SM_Chest`, the moving ones into `SM_Chest_Lid`. The result keeps the pivot of the first object in the list. It also renames a single part.
3. Check the `location` of each object with `meshmind:scene_inspect`: that is its pivot.
4. Unwrap both. Bake one at a time, **each with `isolate: true`**. Baked together in the closed position, the inside of both comes out black, and nobody sees it until the lid opens in the game.
5. Render each part alone with `object_names` and look at the inside. A deep container stays dark there even so: say it, because the engine can lower the strength of the occlusion. The tools do not render the open position: say so.
6. Export for Unity one FBX per part with `object_names`, so that each gets its own LOD Group. For GLB, export them together.

## Export and validate

1. `meshmind:asset_export`. GLB carries LOD0 only, because glTF has no LOD switch; FBX carries every level, but not the ORM map, which goes beside it as a file. Meshes from outside need `license_id`.
2. `meshmind:asset_validate` with `blend_in`, `category` and `glb_path`. With separate parts, validate the whole scene: a small part alone warns about too few triangles. It reads GLB only: when the delivery is FBX, export a GLB from the same `.blend` too and validate that one.
3. An error? Fix the cause, export and validate again, until it passes. Never change the category or a limit to make it pass. A warning is a decision: fix it or explain it.

**Somebody else imports it** (another skill, another tool, a person, or you in a project of the engine)? Deliver with `meshmind:asset_handoff` instead of steps 1 and 2: it exports, validates, and writes one folder with the files of each engine, the textures, and `<name>.handoff.md` and `.json`, which explain themselves. Pass `category`, `tris_max`, the camera, `looping_clips`, and in `notes` what was agreed and the file does not show. `passed: false` is step 3: fix it, and run it again. This skill stops at the folder: placing the model in the engine belongs to who receives it.

Return the files, the `lit` contact sheet, dimensions, triangles per LOD, materials, texture size, the gate result and what was **not** checked (`metrics.checks_not_run`). Nobody has opened it in the engine yet: say so.

## References

- `references/games-pc-standard.md`: budgets, UV, PBR and names; read it when the gate complains
- `references/textures.md`: free texture sites and their licenses, programs that create materials, and how to apply both
- `references/surface-detail.md`: relief and dents from a dense mesh
- `references/render-review.md`: what to look for in each render
- `scripts/fetch_texture.py`: finds and downloads CC0 textures, with the license written down
- `scripts/check_glb.py`: measures a GLB without Blender: `uv run scripts/check_glb.py file.glb`
