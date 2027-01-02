# Graphics cards by maker

Checked on 2026-12-29. Series names tell what to test, never what to allow in code: ask the API what the card supports.

## Contents
- Summary
- DirectX features by maker
- NVIDIA
- AMD
- Intel
- Qualcomm, Arm and other phones
- Apple
- Consoles and Steam Deck
- Where makers disagree
- Minimum test set
- Sources

## Summary

| Maker | Ray tracing from | AI denoiser | Upscaling and frames | Latency |
|---|---|---|---|---|
| **NVIDIA** | RTX 20 | DLSS Ray Reconstruction, every RTX | DLSS | Reflex |
| **AMD** | RX 6000 | FSR Ray Regeneration, **RX 9000 only** | FSR | Anti-Lag 2 |
| **Intel** | Arc A | None of its own found | XeSS | XeLL |
| **Qualcomm (Windows)** | Snapdragon X2 | None found | The engine's | None found |
| **Apple** | M3, A17 Pro | See MetalFX | MetalFX | None found |
| **Arm** | Immortalis-G715 | None found | The engine's | None found |

In Unreal, Epic asks for RTX 2000, RX 6000 or Arc A or newer on Windows, with SM6, for hardware Lumen and MegaLights.

Versions and requirements of DLSS, FSR and XeSS: skill `graphics-upscaling`.

## DirectX features by maker

| Feature | NVIDIA | AMD | Intel | Qualcomm |
|---|---|---|---|---|
| Ray reordering (SER) | Reorders from RTX 40. Accepted without effect on 20 and 30 | RX 9000 accepts the call but does not reorder | Reorders on Arc B | Not found |
| Opacity micromaps | Every RTX, in hardware from RTX 40 | Not in the February 2026 table | Microsoft's texts differ: Core Ultra (Lunar Lake and Panther Lake) with a recent driver | Not found |
| Ray-traced clusters and partitioned structure, **preview** | Every RTX | RX 9000 | Arc B, Core Ultra 200V and Series 3 | X2 planned for the first half of 2027 |

"Accepts without effect" means the code runs and gives no gain: do not count on it for the frame target. Preview needs Windows developer mode, so it is not for a published game.

## NVIDIA

- Prefers separate hit shaders per material over one giant shader, with small payload and shallow recursion.
- Mark geometry as **opaque** whenever possible: cutouts interrupt the hardware.
- Keep structure building around 2 ms, with simpler meshes for what moves.
- In Unreal, `r.RayTracing.Nanite.Mode 2` (CLAS) depends on a supported NVIDIA card: the look cannot depend on it.
- Ray Reconstruction exists only here. Adjust the scene with the engine's denoiser first.
- Tools: Nsight Graphics. Skill `ue-profile-gpu`, if installed.

## AMD

- **RX 6000 and 7000 are the real test.** They run ray tracing but do not have Ray Regeneration: they see the engine's denoiser.
- Few rays: one per pixel or less, with a good denoiser.
- In custom shaders: rays called inside compute shaders do best, 8x4 groups, only one active query at a time, little shared memory, no recursion.
- Small structures. Rebuild only the detail levels in use.
- FSR Ray Regeneration: DirectX 12, SM 6.6, RX 9000. FSR Radiance Caching is still a technical preview.
- Unreal plugin: AMD's page brings upscaling and frame generation. Do not assume Ray Regeneration comes ready.
- Tools: Radeon GPU Profiler and Radeon Raytracing Analyzer.

## Intel

- Arc has a unit that sorts the rays by itself. It works with **ray pipelines** (`TraceRay`); queries inside compute shaders turn it off. In custom shaders it is the opposite of AMD's advice.
- Small payload, recursion depth 1, no any-hit where it can be avoided.
- Group geometries of the same object into one structure, instead of one instance per material.
- Many players have **integrated** Intel graphics: that is the common minimum, with rays off.
- The guide read is for Arc A. Confirm on Arc B.
- Tools: Intel Graphics Performance Analyzers. Check that it is still maintained.

## Qualcomm, Arm and other phones

- Hardware exists: recent high-end Adreno, and Arm's Immortalis since G715. In both engines, treat it as an experiment: Lumen does not support the mobile renderer, and HDRP does not run on phones.
- In custom Vulkan, Qualcomm recommends ray queries over ray pipelines, and building structures on the GPU.
- Heat drops performance after minutes: measure in 20-minute sessions.
- Windows with Snapdragon: X2 has DirectX 12 Ultimate and ray tracing in hardware. The first X does not reach DirectX 12 Ultimate. Test upscalers, copy protection and anti-cheat too.
- PowerVR, Xclipse (Samsung) and others: not researched. Use the fallback.

## Apple

- Hardware from M3 and A17 Pro, through Metal.
- **Unreal on Mac:** hardware Lumen and MegaLights are **experimental**. Epic's table says M2 or newer; other Epic pages ask for M3 for ray tracing on Metal. Plan for software Lumen.
- **Unity on Mac:** HDRP ray tracing is not available: it asks for DirectX 12 or consoles.
- Tools: Metal debugger in Xcode.

## Consoles and Steam Deck

- PS5, Xbox Series and Steam Deck are RDNA 2: what is good for the RX 6000 is a good starting point.
- Steam Deck: the Windows version goes through VKD3D-Proton, which enables ray tracing by itself, except in games marked as a problem. Supporting it does not mean it fits in the frame time.
- Linux with AMD: the Mesa driver improved ray tracing in 2026. Epic asks for RADV 24.2.8 or newer (25.0 recommended) and NVIDIA 570 or newer.

## Where makers disagree

| Decision | NVIDIA | AMD | Intel |
|---|---|---|---|
| Queries in compute or pipelines | Pipelines when there are several materials | Queries in compute | Pipelines |
| Thread group with queries | 8x8 or larger | 8x4 | Avoid shared memory |

In Unity and Unreal, the engine already decides this. It matters only to those who write their own ray shaders: measure on all three before choosing, and prefer one path that is acceptable on all to three paths to maintain.

What all agree on: opaque geometry, small payload, shallow recursion, few rays, compacted static meshes, sky and grass out.

## Minimum test set

| Priority | Card | Why |
|---|---|---|
| 1 | One without ray tracing or integrated | Proves the fallback |
| 2 | One RTX of the middle range | Most common with rays |
| 3 | One RX 6000 or 7000 | Rays without AI denoiser |
| 4 | One Arc | Different driver and hardware |
| 5 | Steam Deck, if on the list | Proton and little power |

To choose the exact cards, use Steam's hardware survey of the month and the game's audience. Without the cards at hand: friends, testers or cloud machines, noting model and driver version in every report.

**In the options menu:** ask the API, hide what does not exist and store the choice per card. When the player changes cards, detect again.

**Maker names in the menu** ("DLSS", "FSR", "XeSS") follow each one's brand rules: read them before publishing.

## Sources
- DirectX support table: https://devblogs.microsoft.com/directx/shader-model-6-9-retail-and-more/ , https://devblogs.microsoft.com/directx/ser/ and https://devblogs.microsoft.com/directx/clas-ptlas-preview/
- NVIDIA: https://developer.nvidia.com/blog/best-practices-for-using-nvidia-rtx-ray-tracing-updated/ and https://developer.nvidia.com/blog/rtx-best-practices/
- AMD: https://gpuopen.com/learn/rdna-performance-guide/ , https://gpuopen.com/amd-fsr-rayregeneration/ and https://gpuopen.com/amd-fsr-sdk/
- Intel: https://www.intel.com/content/www/us/en/developer/articles/guide/real-time-ray-tracing-in-games.html
- Qualcomm: https://docs.qualcomm.com/nav/home/mobile_best_practices.html?product=1601111740035277 (read only as a search excerpt)
- Arm: https://www.arm.com/products/silicon-ip-multimedia/immortalis-gpu/immortalis-g715
- Apple: https://developer.apple.com/videos/play/tech-talks/111375/
- Unreal on Mac and Linux: https://dev.epicgames.com/documentation/unreal-engine/macos-development-requirements-for-unreal-engine and https://dev.epicgames.com/documentation/unreal-engine/linux-development-requirements-for-unreal-engine
- Proton: https://github.com/HansKristian-Work/vkd3d-proton
- General guidance, without a source checked: the tools lists, the test set, integrated graphics as a minimum, heat on phones and the menu advice.
