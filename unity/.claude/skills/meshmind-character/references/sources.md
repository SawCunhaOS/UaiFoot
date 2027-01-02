# Sources

Read in December 2026. Terms and versions change: open the page again before a decision that depends on it.

## Engines and formats

- [Unity: characters optimized for performance](https://docs.unity.com/en-us/engine/6000.7/manual/assets-and-media/asset-types/models/creating-dccassets/modeling-optimized-characters)
- [Unity: Humanoid characters](https://docs.unity.com/en-us/engine/6000.7/manual/assets-and-media/asset-types/models/creating-dccassets/using-humanoid-chars)
- [Unity: Mesh LOD](https://docs.unity.com/en-us/engine/6000.7/manual/analysis/graphics-performance-profiling/lod/mesh-lod/mesh-lod-introduction)
- [HDRP: fabrics](https://docs.unity3d.com/Packages/com.unity.render-pipelines.high-definition@17.0/manual/understand-fabrics.html)
- [Unreal: modular characters](https://dev.epicgames.com/documentation/en-us/unreal-engine/working-with-modular-characters-in-unreal-engine)
- [Unreal: shading models](https://dev.epicgames.com/documentation/en-us/unreal-engine/shading-models-in-unreal-engine)
- [glTF: sheen](https://github.com/KhronosGroup/glTF/tree/main/extensions/2.0/Khronos/KHR_materials_sheen)

## Games

- [CryEngine: budgets of Hunt: Showdown](https://www.cryengine.com/docs/static/engines/cryengine-5/categories/23756816/pages/23307976)
- [Strand hair in Indiana Jones and the Great Circle](https://www.advances.realtimerendering.com/s2025/content/Strand%20Hair%20in%20IJGC%20-%20Final%20Slides%20(Post-Conference).pdf)

## Programs and libraries

None is installed by MeshMind. Ask before installing, and say the size and the license.

| Program | For | License | Video memory |
| :-- | :-- | :-- | :-- |
| [MakeHuman, base meshes](https://static.makehumancommunity.org/makehuman/faq/are_makehuman_files_free.html) | Base body | CC0 for the core files; code AGPL and GPL | |
| [Robust Skin Weights Transfer](https://github.com/rin-23/RobustSkinWeightsTransferCode) | Weights from body to clothes | MIT | None |
| [UniRig](https://github.com/VAST-AI-Research/UniRig) | Automatic skeleton and weights | MIT, with a part under GPL-3.0: run it as a separate program, copy no code | 8 GB or more |
| [Kimodo](https://github.com/nv-tlabs/kimodo) | Movement from words | By model: see `animation.md` | Under 3 GB, or about 17 GB |
| [PartCrafter](https://github.com/wgsxm/PartCrafter) | Mesh in parts from a picture | MIT code | 8 GB or more |
| [meshoptimizer](https://github.com/zeux/meshoptimizer) | Smaller files | MIT | None |
| [Universal Animation Library](https://quaternius.com/packs/universalanimationlibrary.html) | Clips | CC0 | |
| [Mixamo](https://helpx.adobe.com/creative-cloud/faq/mixamo-faq.html) | Clips and simple rig, two legs | Free in games, no passing on of raw files | |

"8 GB or more" is the minimum its authors give. None was run here on an 8 GB card. A GeForce RTX 50 needs PyTorch built for CUDA 12.8.

They run one at a time, as `SKILL.md` says.

More models, and why each was left out: `animation-models.md`.

Left out: SkinTokens (needs about 14 GB); HY-Motion (its license excludes the European Union, the United Kingdom and South Korea); the simulator of GarmentCode (a non-commercial part).

## What we measured

On a character of 87,536 triangles, and on Cesium Man and Fox, the samples of Khronos.

| Test | Result |
| :-- | :-- |
| Reducer to 10,000 triangles | Mean distance 0.003% of the height, worst 0.05%; 8% to 10% regular vertices |
| QuadriFlow, 9,360 triangles | Mean 0.034%, worst 0.59%; 99% regular; 3.9 s |
| Voxel remesh | Mean 0.084%, worst 1.0% |
| Automatic weights against the artist, Cesium Man | Mean 0.6% of the height, worst 8.2% |
| Automatic weights against the artist, Fox | Mean 2.7%, worst 13.3% |
| LOD of a skinned mesh | Half: 0.01%. A quarter: 0.04% |

Three models are few. Use it to know what to look at, not as a promise.
