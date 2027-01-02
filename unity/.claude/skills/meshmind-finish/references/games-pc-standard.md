# `games_pc` standard

`meshmind:profile_get` returns the values in force; this page explains them.

- **Scale and axes:** 1 unit = 1 m. Blender is Z-up, glTF and Unity are Y-up. Scale 1 and rotation 0 applied, pivot at the center of the base.
- **Geometry:** no faces with 5 or more sides, no open or shared-by-three edges, no zero-area faces, no loose pieces. LOD1 and beyond may open thin parts: that is only a warning.
- **UV:** one map named `UVMap`, inside 0 to 1. The gate does not measure overlap: look at it. Texel density of 10.24 px/cm is the reference; the gate reports the number and warns below 5.12.
- **Texture gap:**

  | Texture | Edge padding (bake) | Gutter (UV) |
  | :-- | :-- | :-- |
  | 512 | 4 px | 8 px |
  | 1024 | 8 px | 16 px |
  | 2048 | 16 px | 32 px |
  | 4096 | 32 px | 64 px |

- **PBR:** metallic-roughness. ORM is R = ambient occlusion, G = roughness, B = metallic. Only base color and emissive are sRGB. Normal maps are OpenGL (+Y); Unreal expects DirectX (-Y), so flip the green channel there.
- **Names:** ASCII, no spaces, no `.001`, up to 63 characters. `SM_` static mesh, `SK_` skinned mesh, `M_` material, `T_` texture, `UCX_` collision. Texture suffixes: `_BC`, `_N`, `_R`, `_M`, `_AO`, `_ORM`, `_E`.

## Gate codes

| Code | Usual cause | Fix |
| :-- | :-- | :-- |
| `MESH_MISSING` | Empty scene, or the wrong `.blend` | Check `blend_in` |
| `GEO_NGONS`, `GEO_ZERO_AREA` | Boolean or bevel left them | `mesh_repair` with `triangulate` |
| `GEO_NON_MANIFOLD` | Split vertices from an import, or a hole | `mesh_repair`, then `fill_holes_sides` |
| `GEO_FLOATERS` | A small piece touching nothing | Move or remove it in the shape |
| `TRANSFORM_UNAPPLIED_*` | Import without normalizing | `asset_normalize_transforms` |
| `UV_OUT_OF_BOUNDS`, `UV_COLLAPSED` | Tiled, broken or missing UV | `uv_unwrap_and_pack` |
| `TEXEL_DENSITY_LOW` | Small texture, or space spent on hidden faces | Next texture size, or remove those faces |
| `GLTF_SCENE_MISMATCH` | Another file, an old export or a modifier not applied | Export again; validate part of a scene with `object_names` |
| `TEXTURE_MISSING` | No bake yet, or a flat color on purpose | `bake_pbr_maps`, or explain it |
| `GLTF_TEXTURES_MISSING` | Exported before the bake | Export again |
| `BUDGET_MATERIALS_EXCEEDED` | Parts not joined or not baked | `mesh_join`, then bake |

`checks_not_run` lists what was not checked. `gltf_validator` there means it is not installed; `floaters` means that `trimesh` is missing.
