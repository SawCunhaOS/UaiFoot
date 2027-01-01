# State of DirectX 12 on 2026-12-28

## Agility SDK

The package that ships new D3D12 with the game, without waiting for a Windows update. The card and driver must still accept it.

| Version | Date | New |
|---|---|---|
| **1.621.0** | 2026-12-02 | Shader Model 6.10; direct writes to depth textures; explicit per-device PSDB |
| 1.620.1 | 2026-10-28 | Batched Async Commands; Fence Barriers Tier 1; DX Dump Files; Partial Graphics Programs |
| 1.619.0 | 2026-02-26 | Shader Model 6.9; DXR 1.2 (Shader Execution Reordering and Opacity Micromaps); long vectors |
| 1.618.1 | 2025-09-25 | Advanced Shader Delivery; State Object Database |
| 1.613.0 | 2024-03-11 | Work Graphs |

**Still in preview:** 1.722 (clustered geometry and partitioned TLAS for DXR, CopyDescriptors on the GPU timeline, linear algebra matrix APIs) and mesh nodes in work graphs. The page does not say when linear algebra reaches the final version.

## Advanced Shader Delivery

The store delivers shaders already compiled for the player's card. In October 2026 Microsoft announced availability on Windows for AMD, Intel, NVIDIA and Qualcomm through the Xbox app, with other stores on the way.

## Unity

- DirectX 12 is the default in new projects since 6.1.
- On DX12 only, not DX11: ray tracing, graphics state collection, native render pass, native and split graphics jobs.
- Unity describes its ray tracing at the DXR 1.1 level. Do not count on 1.2 features without confirming in your version.
- `GraphicsStateCollection` works on DX12, Vulkan, Metal and WebGPU. In 6.3 it was still experimental.

## Unreal

The documentation compares three ways to avoid stutter:

| | Precaching | Bundled Cache | Advanced Shader Delivery |
|---|---|---|---|
| Work | Almost none | Record by playing | Prepare for the store |
| Where | Compatible RHIs | D3D12, Vulkan, Metal, GLES | Windows, D3D12, SM6 |

With precaching on, the recorded cache is often unnecessary.

## Tools
- **PIX**: GPU and timing capture. In 2026 it gained the Shader Explorer.
- **DRED** and **DX Dump Files**: what the GPU was doing when it crashed.

## Sources
- https://devblogs.microsoft.com/directx/directx12agility/
- https://devblogs.microsoft.com/directx/agilitysdk-1-620-retail-and-1-722-preview/
- https://devblogs.microsoft.com/directx/category/directx/
- https://unity.com/blog/directx-12-improvements-in-unity-6
- https://docs.unity3d.com/Manual/shader-pso-introduction.html
- https://dev.epicgames.com/documentation/unreal-engine/avoiding-runtime-shader-compilation-in-unreal-engine
- https://dev.epicgames.com/documentation/unreal-engine/pso-precaching-for-unreal-engine
- The "worth it" column, the levels and the diagnosis are this set's guidance, not text from the makers.
