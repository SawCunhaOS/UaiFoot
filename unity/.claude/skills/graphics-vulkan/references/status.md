# State of Vulkan on 2026-12-28

## What is new

| Item | When | What it is |
|---|---|---|
| `VK_EXT_descriptor_heap` | 1.4.340, Jan 2026 | Replaces the old descriptor set model. Also helps DirectX 12 translation in Proton |
| Roadmap 2026 | Jan 2026 | Mandatory features for mid and high-end devices: variable rate shading, host image copies, compute derivatives and others |
| `VK_KHR_opacity_micromap` | 1.4.351, May 2026 | Cheaper foliage and cutouts in ray tracing |
| `VK_EXT_ray_tracing_invocation_reorder` | 2026 | Ray reordering is no longer NVIDIA-only |
| KosmicKrisp | conformant with 1.4 in Sep 2026 | Vulkan driver for Apple silicon, built on Mesa |

Khronos publishes the Vulkan SDK (LunarG) with descriptor heap support since 1.4.341.

## In Unity
- Supports Vulkan on Android, Linux, Embedded Linux and Windows. On Android it is the default in new projects.
- XR with Vulkan on Windows and Android.
- `GraphicsStateCollection` works on Vulkan.

## In Unreal
- Linux uses Vulkan. Ray tracing needs SM6: without it, the log shows it was disabled.
- Ray tracing on Vulkan entered as experimental in 5.4. Check its status in your version.
- PSO caches are not shared between DirectX 12 and Vulkan.
- Forum reports mention `VK_ERROR_DEVICE_LOST` crashes on 5.8 on Linux with NVIDIA. Search for your combination before upgrading the engine.

## Equivalence with DirectX 12

| Idea | DirectX 12 | Vulkan |
|---|---|---|
| Ready state | PSO | Pipeline |
| Compiled shader | DXIL | SPIR-V |
| Reordering rays | Shader Execution Reordering | Invocation reorder |
| Foliage in rays | Opacity Micromaps | Opacity micromap |
| Direct descriptors | Descriptor heap | `VK_EXT_descriptor_heap` |
| Main debugger | PIX | RenderDoc |

## Sources
- https://phoronix.com/news/vulkan-1.4.340-descriptor-heap
- https://phoronix.com/news/vulkan-roadmap-2026
- https://www.igorslab.de/en/vulkan-1-4-351-opacity-micromaps-ray-tracing/
- https://www.vulkan.org/
- https://docs.unity3d.com/Manual/vulkan.html
- https://dev.epicgames.com/documentation/unreal-engine/manually-creating-bundled-pso-caches-in-unreal-engine
- https://forums.unrealengine.com/t/ue-5-8-release-instant-vulkan-crash-vk-error-device-lost-on-linux-with-rtx-3090-ti-nvidia-driver/2729632/9
- The comparison between native and Proton, the Android tips and the Linux tests are general guidance: measure in your game.
