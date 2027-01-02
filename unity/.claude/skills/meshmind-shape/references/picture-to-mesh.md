# From a picture to a mesh

For what is hard to describe in measures: rocks, statues, creatures, plants, or an object in a picture that has to be copied. A chair or a door comes out better in Sculta: straight, editable and with separate parts.

## Before

1. `meshmind:neural_list_backends`. Use one with `available: true`. None? Say that a generator has to be installed, point to `docs/neural.md` of the MeshMind repository, and do not promise a date or a result.
2. **Whose picture is it?** The license goes in `image_license_id`: `own-work` when the user made it, the license when it came from a site, nothing when nobody knows. Without it the asset is recorded as not cleared for commercial use, until the user says it: `source_licenses` in `asset_export`.
3. **Cut out the background.** The official Pixal3D and TRELLIS.2, and TripoSR, remove it with a model that is not for commercial use, so MeshMind refuses a picture without transparency for them. With `rembg` installed it cuts by itself. Without it, ask the user for a PNG with a transparent background.
4. The whole object has to be in the picture, from the front and a little above, with soft light. What the picture does not show is invented: a second picture, of the back, avoids it. See **Several pictures, one model**.

The official Pixal3D and TRELLIS.2 also write the GLB with a library that is not for commercial use (`nvdiffrast`), and are refused for it. `commercial_safe_as_configured` in `neural_list_backends` tells which one is installed. The answer is not to accept the license: point the user to the versions without it, in `docs/neural.md` of the MeshMind repository.

`accept_restricted_license` is for the user to decide, after reading what it means: the asset cannot be sold. Never pass it to get past an error.

## Several pictures, one model

Two sides of a character in the same picture come out as **two characters**. We saw it: a sheet with the front and the back of a wolf became two wolves side by side, joined at the hands. [measured]

1. **One file with several sides** (front and back, a turnaround)? `meshmind:neural_split_views` with `views` in the order of the figures, left to right: `["front", "back"]`. It writes one picture per side, at the same scale. Open each one. When hands or feet touch in the sheet, the cut goes through them, and it warns: ask the user for a sheet with space between the figures.
2. **Separate files?** Use them as they are. They have to be the same character in the same pose, with the same clothes. Two poses of it are two models.
3. **Names.** They are of who looks at the front. In `right` the face looks to the left of the picture, and in `left` to the right. Swapping them mirrors the marks of the body. Not sure? Ask.
4. `meshmind:neural_generate_asset` with the front in `image_path` and the rest in `views`: `{"back": "wolf_back.png", "right": "wolf_right.png"}`. The front is always needed, and the back is the one that helps most. [proposal]
5. It needs a backend with `takes_views_as_configured: true` in `meshmind:neural_list_backends`. The others are refused instead of ignoring pictures. None has it? Point to trellis.cpp in `docs/neural.md` of the MeshMind repository. Until then, generate from the front alone and tell the user that the back is invented.

A picture that shows more than one figure is refused. Different objects go to `meshmind:neural_slice_prop_sheet`. A pair of boots, or one object that only looks like two, goes with `several_objects: true`.

**A character that will move** needs space around it, in every picture: arms open, away from the body, hands open with the fingers apart, legs apart, tail away from the legs. What touches in the picture is born joined in the mesh. In that wolf the hands were joined to the thighs, and raising the arms pulled the skin of the legs. [measured] The user has only a picture with the arms down? Say this before generating.

## Generate

`meshmind:neural_generate_asset` with `image_path`, `views` when there are other sides, `output_path`, `backend_id`, `image_license_id`, `seed`, `name` and `blend_out`. It takes minutes, and the first run also downloads gigabytes.

Preview with `meshmind:render_preview_views` in `clay` and in `lit`. The front of the object looks to -Y, which is `angles_deg: [270]`. **Count the bodies:** two means that the picture had two sides in it. Look at the back and the underside: that is where it goes wrong. With `views`, compare each side with its picture, and look for a face on the back or a side that came mirrored. A bad shape is not fixed by finishing: try another `seed`, or a better picture. Three attempts, and then show the best one and say what is wrong.

**One model at a time.** Two AI models together fill the memory of the video card and can freeze the computer.

- Before generating, look at `meshmind:gpu_status`. Another agent, another conversation or the user may already have a model open.
- Taken? `meshmind:neural_generate_asset` waits for the other to end. If it answers `state: waiting`, nothing was started: call again with the same arguments, as many times as needed.
- The other one is a program of the user, such as Ollama or ComfyUI, and it is idle? Ask the user to close it. Never close it yourself.
- Never start a generator by another way to skip the wait. A tool without a MeshMind command goes after the `run_prefix` of `meshmind:gpu_status`, which waits too. That includes `rembg`.

To compare attempts, `meshmind:neural_perceptual_check` between the picture and the render of the same view. Higher `silhouette_iou` is closer. It does not say that the result is good.

The mesh has hundreds of thousands of triangles and light painted into the color. It is a shape to approve, never a delivery.

## From the draft to a character that moves

A draft has holes, double walls, fur fused to the skin, and hands grown into the thighs. Reducing it as it is gave 39,000 triangles that failed the gate, with LODs that stopped halfway. This order worked on the wolf: 25,000 triangles with the fur, and the gate passed. [measured]

1. `meshmind:rig_landmarks`. Open the picture and correct the points, with the tail and the ears in `chains`. Everything after depends on them. Fur pushes the guess to the back, and the two sides are often in different positions: pass the `_r` points too.
2. `meshmind:mesh_rebuild` with the same points: closes holes, sets apart what only touches, and reduces. Fur fused to the body? `tufts_off_m`, 0.022 for 1.8 m, with the ears in `keep_bones`. Horns, glasses and jewels go in `keep`. It takes about a minute.
3. Look at it in `clay` from four sides. A finger, an ear or the tip of the tail is gone? Add it to `keep` and start again from the draft. `edges_still_joined` above zero? A landmark of that limb is out of place.
4. `meshmind:uv_unwrap_and_pack`, and `meshmind:bake_pbr_maps` with the draft, now `<name>_High`, in `high_object`. `cage_extrusion` 0.03 reached the tufts on a body of 1.8 m.
5. `meshmind:rig_create` with the same points and chains. It makes nothing when a point is outside the body, and names it: show the picture to the user and correct it. It reads which part each vertex belongs to, so a hand beside the thigh does not pull it. Then `meshmind:rig_pose_test` with the arms up: that is where a bad cut shows.
6. It talks or blinks? `meshmind:face_create`, by `face.md` of `meshmind-character`. For that the picture needs the mouth closed.
7. `meshmind:fur_tufts` gives the fur back, with the baked color. Then clips, and the LODs last.

What it does not fix: fingers closed in a fist stay closed, a limb that the draft does not have is not made, and a face with the wrong features stays wrong. For those, a better picture.

Do not expect sharper textures than the draft had: a larger bake only repeats the same pixels.

## A sheet with several props

`meshmind:neural_slice_prop_sheet` with `rows`, `cols` and `names`, one per prop. It skips empty cells and warns when a prop touches the edge, which usually means the wrong grid. Open one or two of the pictures before generating. Then generate each cell: every prop is an asset of its own, with its folder and sheet.
