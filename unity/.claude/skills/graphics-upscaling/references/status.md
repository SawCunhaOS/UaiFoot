# State of upscaling on 2026-12-28

## Contents
- Summary by technology
- In Unity
- In Unreal
- On Linux
- Sources

## Summary by technology

| Technology | Version | Cards | API | Frame generation |
|---|---|---|---|---|
| **DLSS** | 4.5 | Super Resolution on every RTX | DirectX 11 and 12; Vulkan with caveats | 40 series: one frame. 50 series: several, up to 6 times |
| **DLSS 5** | Launched 2026-09-03 | RTX 50 only | Streamline | Not applicable: it is neural rendering |
| **FSR** | Upscaling 4.1.2, SDK 2.4 (Oct 2026) | With AI: RX 6000 or newer and some Ryzen. Others: FSR 3.1.6 | DirectX 12 and Vulkan 1.2 | 4.0.2 with AI on RX 9000; analytical alternative on others |
| **XeSS** | 3 | Any card with Shader Model 6.4 | Upscaling on several; frames only on DirectX 12 on Windows | Several frames on Intel cards |
| **TSR** | Unreal's | Any | All the engine's | No |
| **STP** | Unity's | Shader Model 5 | All the engine's | No |
| **MetalFX** | Apple's | Mac and iPhone | Metal | See Apple |

The FSR API chooses by itself: AI on cards that accept it, the analytical version on others. One code path serves both.

DLSS and NVIDIA's latency reduction come through **Streamline**. For frame generation it asks for depth, motion vectors, color **without** interface and the interface separately.

XeSS only generates frames with XeLL integrated.

## In Unity

| Technique | URP on 6.3 | URP on 6.7 | HDRP on 6.7 |
|---|---|---|---|
| STP | Yes | Yes | Yes |
| FSR 1 | Yes | Yes | Yes |
| FSR 2, 3 and 4 | No | Yes, with AMD's built-in package | Yes |
| DLSS 4 Super Resolution | No | Yes, with NVIDIA's built-in package | Yes |
| MetalFX | See version | Yes, with the built-in package | Yes, on macOS |

- On 6.7, the **Upscaler Priority** list replaces the old Upscaling Filter.
- STP does not work with dynamic resolution in URP.
- XeSS and frame generation do not appear in 6.7's official table: they depend on third-party plugins.
- Some URP upscalers rebuild only color. If the alpha channel is needed, see the upscaling page.

## In Unreal

- **TSR** ships with the engine and runs on any card.
- **DLSS 4.5**: NVIDIA plugin, with Super Resolution, Ray Reconstruction, frame generation and Reflex.
- **DLSS 5**: NVIDIA announces integration through Streamline and a UE5 plugin, but developers were still asking for public access to the plugin in September. Check before promising.
- **FSR**: plugin 4.1.2 for UE **5.3 to 5.8**, on DirectX 12. 5.9 was not on AMD's list.
- **XeSS**: Intel plugin. Check the engine version.

## On Linux

- The DLSS SDK includes a Linux library, but the Unreal plugin on Linux is a recurring forum question: test before counting on it.
- XeSS has only a Windows binary.
- FSR 4 has Vulkan parity since SDK 2.4, distributed as signed libraries. Confirm use in a native Linux executable.
- A Windows game running through Proton follows another path and may have more options than the native one.
- Safest on native: TSR or STP.

## Sources
- Unity 6.7: https://docs.unity.com/en-us/engine/6000.7/manual/cameras/resolution-scale/introduction
- FSR: https://gpuopen.com/amd-fsr-sdk/ and https://gpuopen.com/learn/ue-fsr/
- DLSS 4.5: https://developer.nvidia.com/blog/whats-new-for-game-developers-in-nvidia-rtx-dlss-4-5-for-ue5-and-multilingual-ai-characters/
- Streamline: https://developer.nvidia.com/rtx/streamline/get-started
- DLSS 5: https://www.nvidia.com/en-us/geforce/news/dlss-5-3d-guided-neural-rendering/
- XeSS 3: https://www.intel.com/content/www/us/en/developer/topic-technology/gamedev/xess.html and https://phoronix.com/news/intel-xess-3-sdk-github
- The scales per mode, the 60-frame floor and the flaws table come from general knowledge of the field: confirm in each SDK's guide.
