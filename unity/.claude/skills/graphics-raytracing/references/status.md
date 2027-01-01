# State of ray tracing on 2026-12-29

## Contents
- Where it runs
- Unity: what does not enter the rays
- Unreal: what does not enter the rays
- Unreal: commands and numbers
- What changed recently
- Sources

## Where it runs

| | Unity HDRP | Unreal |
|---|---|---|
| Windows | DirectX 12 only | DirectX 12 with SM6. Vulkan experimental |
| Native Linux | No | Vulkan, experimental |
| Mac | No | Experimental |
| PS5, Xbox Series | Yes | Yes |
| URP, mobile, VR | No effects in URP | Lumen does not support VR, forward shading or the mobile renderer |

Cards: NVIDIA RTX 2000, AMD RX 6000, Intel Arc A or newer. By maker: `gpus.md`.

In Unity, URP has no ray-traced effects. *Surface Cache Diffuse Lighting* is its realtime global illumination, accelerated by the hardware on Windows and consoles.

## Unity: what does not enter the rays

- Vertex animation, such as wind on plants.
- Terrain trees and details. The terrain itself enters.
- Tessellation, parallax and other per-pixel displacement.
- Water, volumetric fog, emissive decals, `Graphics.RenderMesh`, orthographic cameras, MSAA.
- Entities (DOTS).
- Materials outside HDRP: the mesh disappears from the reflections.
- Shader Graph: DDX, DDY, normal from height, view-space inputs and custom interpolators. The *Raytracing Quality* node gives rays a simpler path.
- Screen-space effects do not appear inside ray-traced reflections.
- Missing shadows in reflections: *Extend Shadow Culling*, at a cost.

The path tracer has its own list. Its denoisers are NVIDIA OptiX and Intel Open Image Denoise. On Windows builds, x86_64.

## Unreal: what does not enter the rays

- **Nanite:** the simplified version enters, not the full mesh. `r.RayTracing.Nanite.Mode`: 0 simplified, 1 streamed triangles, 2 CLAS (DirectX 12 and supported NVIDIA cards).
- **World Position Offset:** ignored by default. It is turned on per component and works near the camera. In instanced meshes, each copy starts to weigh as its own mesh.
- **Translucency:** no colored light passing through nor colored shadow.
- **Cutout materials in MegaLights:** by default only screen traces respect them. There is a console command for rays, with a cost.
- **Forward shading:** not supported.

Software Lumen, the fallback: walls at least 10 cm thick, static meshes and landscape only, reach of about 200 m.

## Unreal: commands and numbers

| For | Use |
|---|---|
| Turn on and off while playing | `r.RayTracing.Enable` |
| Total cost | `stat gpu`: RayTracingScene and RayTracing |
| How many objects | `stat SceneRendering`. Epic suggests up to 100,000 after culling for 30 frames on current consoles |
| Processor cost | `stat D3D12RayTracing` |
| Who rebuilds every frame | `D3D12.DumpRayTracingGeometries` |
| Where the rays suffer | `r.RayTracing.Visualize` in the traversal modes: 50 to 100 steps is common, over 1000 suggests a broken mesh |
| Characters | *Ray Tracing Min LOD* on the mesh, or `r.RayTracing.Geometry.SkeletalMeshes.LODBias` |
| Update budget | `r.RayTracing.DynamicGeometry.MaxUpdatePrimitivesPerFrame`, starting between 10,000 and 30,000 |
| Culling | `r.RayTracing.Culling`, `.Radius` (default 300 m) and `.Angle` |
| Hide from the rays | *Visible in Ray Tracing* off on the component: sky, grass |

Cost reference given by Epic: Lumen at *Epic* quality, about 8 ms on current consoles at 1080p internal.

## What changed recently

- **5.8:** MegaLights ready for production.
- **5.9:** old ray-traced shadows deprecated and off, unless `r.RayTracing.Shadows.Supported` is on. MegaLights renamed two settings: `MinSampleWeight` and `LightAttenuationFalloff` moved from `r.MegaLights.` to `r.LightCulling.`.
- **DLSS Ray Reconstruction** receives the noisy image before the engine's denoiser, does not accept dynamic resolution and does not go together with a second DLSS pass.

## Sources
- https://dev.epicgames.com/documentation/unreal-engine/hardware-ray-tracing-in-unreal-engine
- https://dev.epicgames.com/documentation/unreal-engine/ray-tracing-performance-guide-in-unreal-engine
- https://dev.epicgames.com/documentation/unreal-engine/lumen-technical-details-in-unreal-engine
- https://dev.epicgames.com/documentation/unreal-engine/megalights-in-unreal-engine
- https://dev.epicgames.com/documentation/unreal-engine/unreal-engine-5-9-release-notes
- https://docs.unity.com/en-us/engine/6000.7/manual/render-pipelines/choose-a-render-pipeline/feature-comparison
- https://github.com/Unity-Technologies/Graphics (HDRP, `Ray-Tracing-Getting-Started.md`, read on the main branch of 2026-11-25)
- https://github.com/nvidia-rtx/streamline (Ray Reconstruction skill, 2026-10-16)
- The order of effects, the noise advice, the Proton and Steam Deck notes and the "worth it" table are general guidance: measure in your game.
