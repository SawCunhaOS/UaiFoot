---
name: graphics-vulkan
description: "Uses Vulkan in Unity or Unreal games for Linux, Android"
# full-description: Uses Vulkan in Unity or Unreal games for Linux, Android, Steam Deck and Windows, with current features (Vulkan 1.4, descriptor heap, ray tracing), validation, device profiles and the choice between a native build and Proton. Use when the user mentions Vulkan, Linux, Steam Deck, Proton, Android, SPIR-V, validation layers, VK_ERROR_DEVICE_LOST or RenderDoc. Not for DirectX (graphics-directx12), ray-traced effects (graphics-raytracing), upscalers (graphics-upscaling) or making the build (partners unity-build-pipeline, unreal-packaging).
---

# Vulkan

**Single goal:** make the game run well on Vulkan on the promised platforms, above all Linux and Android.

**Team:** version and support research with `game-researcher` (Haiku), plan with `game-planner` (Opus), changes with `game-programmer` (Sonnet). Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research before changing anything

1. **How it works:** `references/status.md` (a dated snapshot) and the notes of this engine version. What each card maker supports: `../graphics-raytracing/references/gpus.md`.
2. **How it is applied:** does the feature exist in the engine **on Vulkan**? Many arrive on DirectX first.
3. **What is expected:** which devices? Steam Deck, desktop Linux and Android are three different games in performance.

## First decision: native Linux or Proton?

| | Native build with Vulkan | Windows build through Proton |
|---|---|---|
| Work | One more build to test and maintain | Almost none |
| Performance | Depends on the engine | Usually close |
| DLSS, FSR, DirectX 12 | Fewer options | More options, translated |
| Serves | Whoever develops on Linux or makes it a selling point | A small team focused on Windows |

For one person, the cheapest path is usually: **develop wherever preferred, sell the Windows build and test on Proton**. Native comes in if there is time to test both. Measure in this game before deciding.

## Enable

**Unity**
1. *Project Settings > Player*: on the platform, turn off **Auto Graphics API** and put **Vulkan** first. On recent Android it is already the default.
2. Warm up states with `GraphicsStateCollection`, recorded **on Vulkan**.
3. On Android, use the device filter to send problematic GPUs to OpenGL ES.

**Unreal**
1. *Project Settings > Platforms > Linux*: Vulkan with **SM6**. Without SM6, ray tracing on Vulkan is disabled, and the log says so.
2. PSO Precaching on. A cache recorded on DirectX 12 does **not** work here: record another.
3. To test on Windows: launch with `-vulkan`.

## Newer features

| Feature | For whom |
|---|---|
| Vulkan 1.4 as a base | Current PC targets |
| Descriptor heap | People writing their own renderer; in an engine, wait for it to adopt it |
| Ray reordering and opacity micromap | Custom ray tracing |
| Host image copy, variable rate shading | Required by Roadmap 2026, which targets mid and high-end devices |

In Unity and Unreal, the engine decides most of it. The work left is version, validation and device testing.

## Android

- Tile-based GPUs: avoid reading back what was just drawn, and merge passes.
- Test on **two** GPU makers at minimum (Adreno and Mali). A defect often shows on only one.
- Measure after 15 minutes. The device heats up and slows down.
- Keep a list of problem devices and a plan for them.

## Diagnosis

1. **Validation layers** (Vulkan SDK) on during development. Fix errors even when the image looks right: on another card it will not.
2. **`vulkaninfo`**: version, extensions and driver of the machine. Ask for its output from whoever reports a defect.
3. **RenderDoc**: single-frame capture, on Linux and Windows.
4. **`VK_ERROR_DEVICE_LOST`**: the GPU stopped. Remove features by halves until found (ray tracing, async compute, one effect), test another driver and search the error with the exact engine version: there are reports tied to specific Unreal versions on Linux.
5. On Linux, note the distribution, driver (Mesa or proprietary, with version) and session (X11 or Wayland).

## Check

- Start to finish on the weakest real device promised.
- No validation layer errors in a full match.
- First run without a shader cache.
- Alt+Tab, resolution change and two monitors, on X11 and Wayland.
- On Steam Deck: 1280×800, readable text, controller without a mouse, power draw measured.

## Pitfalls

- **"Works on my machine" with a new driver.** Players use their distribution's.
- **Letter case in file names.** Works on Windows and fails on Linux.
- **Promising native Linux without testing each update.** A broken build draws more complaints than having none.

## Skills to combine

`graphics-upscaling`, `game-tools`, `performance-optimization`, `unreal-packaging`.
