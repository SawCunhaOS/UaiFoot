---
name: graphics-directx12
description: "Uses DirectX 12 in Unity or Unreal games on Windows"
# full-description: Uses DirectX 12 in Unity or Unreal games on Windows, with current features (Agility SDK, Shader Model 6.9 and 6.10, DXR 1.2, work graphs, advanced shader delivery), removal of shader stutter and diagnosis. Use when the user mentions DirectX 12, DX12, D3D12, DXR, Agility SDK, Shader Model, PSO, stutter the first time something appears, PIX or device removed. Not for Linux or Android (graphics-vulkan), ray-traced effects (graphics-raytracing), DLSS and FSR (graphics-upscaling) or lighting a scene (lighting skills).
---

# DirectX 12

**Single goal:** decide which DirectX 12 features are worth it in this game, enable them through the engine and prove they work on players' cards.

**Team:** version and support research with `game-researcher` (Haiku), plan with `game-planner` (Opus), changes with `game-programmer` (Sonnet). Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research before changing anything

1. **How it works:** read `references/status.md` (a dated snapshot) and the Agility SDK page. A new version comes out every few weeks. What each card maker supports: `../graphics-raytracing/references/gpus.md`.
2. **How it is applied:** does the engine **expose** the feature? Existing in DirectX does not mean existing in Unity or Unreal.
3. **What is expected:** which minimum card is promised?

## The question that avoids wasted work

| Level | What it is | Who should use it |
|---|---|---|
| **1. Tick an option** | The engine already does it | Every game |
| **2. Shader or plugin** | Reachable without changing the engine | Whoever has a measured problem |
| **3. Change the engine** | Custom rendering code | Almost never in a small team |

Start at 1. Most of the gain is there. Go to 3 only with a measurement proving the need and maintenance time set aside.

## Level 1 in Unity

1. *Project Settings > Player > Other Settings*: turn off **Auto Graphics API for Windows** and put **Direct3D12** first. New projects since 6.1 already come this way.
2. **Graphics Jobs** in **Split** mode, which relieves the main thread.
3. **End of stutter:** record the states used with `GraphicsStateCollection` (Begin Trace, play, End Trace, save) and warm up on the loading screen. Compute shaders are left out.
4. Keep Direct3D11 in the list only if you test on it. With both, Unity may compile two sets of shaders.

## Level 1 in Unreal

1. *Project Settings > Platforms > Windows*: Default RHI on **DirectX 12** and format **SM6**. Nanite, hardware Lumen and MegaLights depend on it.
2. **End of stutter:** PSO Precaching is on by default. Keep a loading screen while `FShaderPipelineCache::NumPrecompilesRemaining()` is not zero.
3. Stutter left? Add the **Bundled PSO Cache**, recorded by playing the build. A DirectX 12 cache does not work on Vulkan.
4. **Advanced Shader Delivery**: shaders arrive ready through the store. Windows, D3D12 and SM6 only. Check whether your store participates.

## Newer features: worth it?

| Feature | Wins when | Not worth it if |
|---|---|---|
| Shader Execution Reordering | Ray tracing with very varied materials | There is no ray tracing |
| Opacity Micromaps | Foliage and grids in ray tracing | The scene has no cutout transparency |
| Work Graphs | The GPU decides its own work in large systems | There is no measured CPU bottleneck |
| Mesh Shaders | Custom dense geometry | Nanite is in use, which already solves it |
| Variable Rate Shading | GPU at its limit on large screens or VR | Upscaling already solved it |
| DirectStorage | Open world loading nonstop | The level fits in memory |
| Shader Model 6.10 | Research and custom techniques | The game ships soon |

Having the feature in the API is not having **acceleration** on the card. Query support at startup and keep a **tested** alternative path.

## Ray tracing

To choose, enable and optimize effects in Unity or Unreal: `graphics-raytracing`. Here, only what belongs to the API: DXR version, Agility SDK, Shader Execution Reordering and Opacity Micromaps.

## Diagnosis

| Symptom | Go to |
|---|---|
| Stutters the first time something appears | PSO. Clear the driver cache before testing, otherwise the test lies |
| Screen freezes and closes (device removed) | DRED data, DX Dump Files, updated driver |
| GPU at its limit | A **PIX** capture, sorted by cost |
| CPU at its limit with a free GPU | Draw calls and synchronization, not resolution |
| Fails on only one brand | D3D12 debug layer and GPU validation |

## Check

- First run on a machine without a cache, with no visible stutter.
- One card of each brand promised, with a current driver and an older one.
- The game opens and explains clearly when the card lacks the minimum.
- **Retail** Agility SDK in the build. Preview is for experiments.

## Pitfalls

- **Switching from DX11 to DX12 and expecting speed.** Without jobs and PSO warmup, it can get worse. Measure before and after.
- **Developing on Linux and never testing DX12.** The native editor uses Vulkan. Reserve a Windows machine before beta.
- **Following the announcement, not the support table.** What is new today reaches most players years later.

## Skills to combine

`graphics-upscaling`, `performance-optimization`, `ue-materials-rendering`, `using-unity` (analyze-profiler-captures, validate-urp-render-graph-renderer-feature).
