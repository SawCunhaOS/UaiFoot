# Exporting a rig

**Rigify**

- It ships with Blender but comes **turned off**: Preferences > Add-ons.
- It generates `DEF-`, `ORG-` and `MCH-` bones; the control bones have plain names, without a `CTL_` prefix.
- Many `DEF-` bones have a parent that is not `DEF-`. So "export only the DEF bones" does not give a clean hierarchy by itself: in a test, 116 of the 160 deform bones of the human rig had such a parent. Make a game armature with only the deform bones, parented among themselves and following the originals by constraint, and bake the animation on it.

**Export options**

| | FBX | GLB |
| :-- | :-- | :-- |
| Only deform bones | **Only Deform Bones**; parents outside the group still come along | **Export Deformation Bones Only** |
| Animation | Bake Animation; NLA Strips and All Actions according to the project | Mode: Actions |
| Leaf bones | Add Leaf Bones **off** | does not apply |

`meshmind:asset_export` does not expose these options: export the rig from Blender itself. After the export, import the file into an empty scene and compare the number of bones and one extreme pose.
