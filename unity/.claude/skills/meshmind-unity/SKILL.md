---
name: meshmind-unity
description: "Prepares finished 3D assets for Unity and sets up their import in URP"
# full-description: Prepares finished 3D assets for Unity and sets up their import in URP, HDRP or Built-in, covering FBX or GLB choice, axes and scale, ORM to Mask Map conversion, LOD Group names, lightmap UVs, Humanoid or Generic Avatar and BlendShapes. Use when the target engine is Unity and a model already exists, or when a model arrives in Unity rotated, at the wrong scale, too shiny or matte, pink, without LODs, with lightmap seams or with missing blend shapes, or when the user mentions glTFast, FBX import settings, Mask Map, metallic smoothness, UV2 or Avatar mapping. Not for creating, repairing or baking the mesh (meshmind-finish), checking bones and weights in Blender (meshmind-rig-check), Unreal or Godot, or for Unity scene lighting, shaders, gameplay code or build size.
---

> **Note from skills-jogo, not from the author:** it works with the MeshMind MCP server, which this installer already set up, and with Blender 5.2 LTS, which the user installs. No meshmind tools in the session? Say so, and point to art-tools-3d, 'Who makes the model'. Read `references/meshmind.md` of art-tools-3d first: it says what comes from the documents of the game, which agent does each part and what goes back. The import settings of the project are in art-import-3d, and win over the ones here.

# Bringing an asset into Unity

Goal: the asset in a Unity scene with the right size, material and LODs. Answer in the language of the user.

If the project already has a preset or a naming rule for models, follow it: this page fills what the project left open.

## 1. FBX or GLB first

The format decides almost everything below, so settle it before exporting.

| Need | FBX | GLB with glTFast |
| :-- | :-- | :-- |
| Imported in the editor, static prop | **Yes** | Works |
| LOD Group made from the names | **Yes** | No |
| Humanoid Avatar | **Yes** | No: use FBX |
| Loaded while the game runs | No | **Yes** |
| Materials ready on import | Base color and normal; the ORM goes by hand | **Yes**, with the shaders of the package |
| Blend shape weight | 0 to 100 | 0 to 1 |

Then read the page of the format: `references/fbx.md` or `references/gltfast.md`. For a character, also `references/characters.md`.

## 2. Export

- The asset passed the Quality Gate. Not yet? Use `meshmind-finish` first.
- FBX: `meshmind:asset_export` with `format: "fbx"`. All `_LODn` levels of a part go in one file, and each moving part gets its own file.
- GLB: `meshmind:asset_export` as it is. It carries LOD0.

## 3. Textures

Only for FBX, or when replacing the glTFast materials with the native Lit ones. Unity does not read ORM: roughness has to become smoothness, and the channels change places.

```
uv run scripts/orm_to_mask.py T_SM_Table_ORM.png
```

It writes `T_SM_Table_MaskMap.png` with R = metallic, G = occlusion, A = smoothness. Where the map goes in each pipeline, and which textures are sRGB: `references/textures.md`.

## 4. Check in Unity

Look at it in a scene, at the camera distance of the game, beside an object whose size you know:

- [ ] Size: 1 unit is 1 m. The root has scale 1 and rotation 0
- [ ] Material: the metal reflects, the wood does not look wet
- [ ] LOD Group present and changing when the camera moves away
- [ ] No console warning from the import

Without access to the editor, hand this list to the user and say that it has not been checked. Do not report it as working.

## Symptom and cause

| What is seen | Cause | Fix |
| :-- | :-- | :-- |
| Rotated by 90 degrees on X | Axis conversion left on the root | **Bake Axis Conversion** in the Model tab |
| 100 times too big or small | Scale of the file | **Convert Units** on, Scale Factor 1. Do not fix it on the object |
| Everything shiny | Roughness used as smoothness | Convert with `orm_to_mask.py` |
| Too matte or strange metal | Mask Map imported as sRGB | Turn off **sRGB (Color Texture)** |
| Pink | Material of another render pipeline | Convert or replace the material |
| Relief looks inverted | Normal map in DirectX | Export in OpenGL (+Y), or **Flip Green Channel** |
| Normal map does nothing | Texture type | **Texture Type: Normal map** |
| No LOD Group | GLB, or names without `_LOD0` | FBX with `_LOD0`, `_LOD1`, ... |
| Seams or stains with baked light | No second UV | **Generate Lightmap UVs** |
| Blend shapes gone | A modifier was applied on export | Export again; MeshMind keeps them and warns |
| Blend shape moves too little or too much | Weight range of the other format | 0 to 100 in FBX, 0 to 1 in glTFast |
