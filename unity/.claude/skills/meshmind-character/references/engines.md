# What changes between engines

Make the character the same way for all of them, and change only the export and the settings.

| | Unity | Unreal | Others, by glTF |
| :-- | :-- | :-- | :-- |
| File | FBX | FBX | GLB |
| Human clips | Humanoid Avatar: at least 15 bones, T-pose [source] | IK Rig and IK Retargeter [source] | Depends: look in its manual |
| Bones per vertex | 4 [source] | 4 is safe; more is a setting of the project | 4 is what every reader must accept |
| LODs of a character | Your own meshes in a LOD Group. The automatic Mesh LOD ignores weights and always bends LOD0 [source] | Your own meshes, or the ones it generates | Your own, if there is support |
| Clothes that swap | Skinned meshes on the same bones; joining when the outfit changes is code of the game | Leader Pose, simple but one draw per piece; or Skeletal Mesh Merge, which joins [source] | Skinned meshes on the same bones |
| Springs for tail, ears, skirt | UniVRM SpringBone (MIT) | KawaiiPhysics (MIT), or the engine's | Depends |
| Fabric with sheen | HDRP has it; URP not confirmed [source] | Cloth shading model [source] | `KHR_materials_sheen` where supported |

## Notes

- **Unity** does not open BVH: convert to FBX or GLB first. [source]
- **Unreal, Skeletal Mesh Merge:** in the example of Epic, 150 draws became 50. It needs shared materials, and does not keep morph targets by default. [source] A face with blend shapes stays out of the merge.
- **Another engine** (Godot, Bevy, one of the studio): not researched. Ask which format, how many bones per vertex, and how it does retargeting and LODs. Deliver a GLB, and make one test import of a simple piece before producing everything.
- **Phone or VR:** ask for the limits of the platform before the budget. They are stricter than anything here, and change over time.

- **LODs of a character:** Unity takes one FBX with every level, and makes the LOD Group from the names. Unreal looks for a LOD group that the FBX of Blender does not write, so it gets one file per level. `meshmind:asset_handoff` writes both. The GLB takes LOD0, or all with `lods: "all"`.

Nothing in this page was opened in an engine by MeshMind. Say so in the delivery.
