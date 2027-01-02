# Unity

Verified on pages from 6000.3 to 6000.7. Confirm in the project's version.

## Contents
- Model settings
- Collision
- Skeleton
- Levels of detail and many copies
- A standard for all
- glTF

## Model settings

Select the file, Inspector, **Model** tab:

| Field | Choose |
|---|---|
| Scale Factor, Convert Units | 1 meter in the world has to be 1 unit. Leave the object's scale at 1 |
| Bake Axis Conversion | On when the root comes with a rotation of 90 degrees and that gets in the way. Changing it later turns what is already in the scene |
| Normals | *Import*. *Calculate* only if the file has none |
| Tangents | Those of the file if it was baked with them. Otherwise *Calculate Mikktspace* |
| Mesh Compression | Off for pieces that fit together: it moves vertices |
| Read/Write | Off. On only if code reads the mesh |
| Generate Colliders | Only for still scenery and simple meshes. Never on what moves |
| Generate Lightmap UVs | On if the light is baked and there is no second UV |

**Materials:** extract them or point to those of the project. Do not leave one material for each imported file.

## Collision

From the cheapest to the most expensive: sphere and capsule, box, several of them together (compound), convex mesh, concave mesh.

- **Convex mesh:** at most 255 triangles.
- **Concave mesh:** only on still things. It does not work in a Rigidbody that is not kinematic.
- A moving car: two or three boxes in children of the Rigidbody.
- Door or arch: one box per side and one for the top.

## Skeleton

- **Humanoid:** two legs, two arms and a head. It is the one that lets animations be shared between different characters. Check the map of bones.
- **Generic:** everything else, vehicles and animals included. Say which is the root node.
- 4 influences per vertex is the default and is enough.
- Turning wheels and turret do not need a skeleton: separate objects, turned by code.
- **Clothes that are swapped:** each piece is a *SkinnedMeshRenderer* on the same skeleton. On exchange, give the new one the `bones`, in its own order, and the `rootBone` of the body. Turn off the part of the skin it hides. Each piece is drawn apart: for many characters, join them when the outfit changes.
- **Far versions of a character** are meshes of its own in the *LOD Group*. Mesh LOD ignores the weights.
- **Tail, ears, skirt:** springs at run time (*Damped Transform* of Animation Rigging, or UniVRM SpringBone, MIT), **or** in the clip. With both, they swing twice.

## Levels of detail and many copies

- **LOD Group:** each level is a mesh, and may change material. **Mesh LOD**, generated on import, only lowers triangles.
- **GPU Resident Drawer** groups copies by itself, in Forward+ (and Deferred+ in newer versions). It leaves out what uses *MaterialPropertyBlock*, what is under an *Animator*, and more than 128 materials. Different colors per unit: `../../game-systems-3d/references/many-units.md`.

## A standard for all

1. Adjust one piece until it is right.
2. Save the settings as a **Preset**, and use it as the default for a folder or a name filter in the Preset Manager.
3. For rules ("everything in `Vehicles/` has no collider and no animation"), an `AssetPostprocessor` in an `Editor/` folder. Put it in the repository: it runs for everyone.
4. To check the whole project, a small Editor script that lists scale different from 1, triangles, materials and Read/Write turned on.

## glTF

Package `com.unity.cloud.gltfast`. Imports in the editor and with the game running. Skeleton animations come out in the old system or as clips that you connect yourself: test before choosing it for characters.
