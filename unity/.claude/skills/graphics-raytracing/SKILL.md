---
name: graphics-raytracing
description: "Plans, enables and optimizes ray tracing in Unity (HDRP) and Unreal (Lumen"
# full-description: Plans, enables and optimizes ray tracing in Unity (HDRP) and Unreal (Lumen, MegaLights, path tracer), with the choice of effect, cost, noise, limits per platform including Linux, and a fallback for cards without it. Use when the user mentions ray tracing, RTX, path tracing, hardware Lumen, MegaLights, ray-traced reflections, shadows or global illumination, noise in ray tracing, Ray Reconstruction or what an NVIDIA, AMD or Intel card supports. Not for lighting a scene (lighting skills), upscaling (graphics-upscaling) or the graphics API itself (graphics-directx12, graphics-vulkan).
---

# Ray tracing

**Single goal:** use rays where they change what the player sees, within the frame budget, with a good image for whoever cannot run them.

**Team:** version and support research with `game-researcher` (Haiku), plan with `game-planner` (Opus), changes with `game-programmer` (Sonnet). Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research before changing anything

1. **How it works:** `references/status.md` holds a dated snapshot of each engine, and `references/gpus.md` of each card maker (NVIDIA, AMD, Intel, Apple, Qualcomm, Arm). Check again if it is over two months old.
2. **How it is applied:** engine version, render pipeline and graphics API of **this** project.
3. **What is expected:** which cards and platforms, and how many milliseconds are left. Measure before: `code-performance`.

## Is it worth it?

| Game | Answer |
|---|---|
| 2D, mobile, VR, or already at the GPU limit | No |
| Unity with an orthographic camera, common in strategy | No: HDRP's rays do not support it |
| Unity with URP | No ray-traced effects. Its Surface Cache lighting (from 6.7) can use the hardware on its own |
| Dynamic light, interiors, many lamps, wet or metallic surfaces | Yes, start with one effect |
| Still scene with fixed light | Baked light looks better and costs less |
| Trailer, stills, reference | Path tracer, outside the game |

"It looks nice" is not enough: write which screen improves and what the player gains.

## Which effect first

One at a time, in this order of gain per cost for most games. Measure each before adding another.

1. **Global illumination**, if light changes during play. It changes the whole image.
2. **Reflections**, if there are mirrors, water or metal. Limit by roughness: rough surfaces do not need rays.
3. **Shadows from many local lights.** In Unreal, that is MegaLights.
4. **Ambient occlusion**: the smallest gain, and usually already inside global illumination.

## Unity (HDRP)

HDRP is in maintenance: it works and is supported, without new features planned, and Unity recommends URP for new projects. Do not move a project to HDRP only for the rays without the user deciding.

1. *Window > Rendering > HDRP Wizard*, **HDRP + DXR** tab, **Fix All**. It sets DirectX 12 and turns off static batching, which do not go together with ray tracing in Play.
2. In the **HDRP Asset**, *Rendering*: **Realtime Ray Tracing** and **Supported Ray Tracing Mode**. **Performance** for the game, **Quality** for demos.
3. Enable in the same asset the screen-space version of each effect (reflection, shadow, global illumination): ray tracing replaces it.
4. *Frame Settings > Camera > Rendering*: **Ray Tracing**.
5. In a **Volume**, add the effect and switch its tracing mode. **Light Cluster** sets the range in which lights count: as small as the scene allows.
6. *Edit > Render Pipeline > HD Render Pipeline > Check Scene Content for Ray Tracing* lists objects with problems.
7. In each **Mesh Renderer**, decide who enters the rays. Leave out small debris and grass.

For vegetation and terrain trees, use **mixed tracing** in reflections and global illumination, and ordinary shadows.

## Unreal

1. *Project Settings > Rendering > Hardware Ray Tracing*: **Support Hardware Ray Tracing**. It needs **SM6** and Skin Cache.
2. **Lumen:** *Use Hardware Ray Tracing when available*. It falls back to software by itself on cards without support.
3. **Ray Lighting Mode:** **Surface Cache** in the game. *Hit Lighting for Reflections* only if mirrors matter.
4. **MegaLights** for many lights with shadows. The old ray-traced shadows are deprecated since 5.9: do not start with them.
5. **Lumen scalability:** *High* targets 60 frames, *Epic* targets 30.
6. **Meshes:** Nanite enters the rays through a simplified version. If reflections or shadows differ from the object, enable **Generate Ray Tracing Proxies** and check it.
7. **Path tracer:** a separate project setting, for reference and video.

## Cost

Rays cost in three places. Find out which one before touching settings:

| Where | Sign | What to do |
|---|---|---|
| **Building the structure** of what moves | High cost with many characters | Simpler mesh for the rays (*Ray Tracing Min LOD*), fewer updates per frame |
| **Number of objects** | Cost grows with the scene, even looking at a wall | Remove grass, sky dome and debris from the rays; cull by distance |
| **Walking the rays** | Cost in one place of the map | Overlapping meshes, too many rays, cutout transparency |

In Unreal: `stat gpu`, `stat SceneRendering`, `stat D3D12RayTracing`, and the traversal view. Commands and numbers in `references/status.md`. With an NVIDIA card on Windows, `ue-profile-gpu`, if installed.

Reducing resolution also reduces rays: combine with `graphics-upscaling` **after** each effect is within its own budget.

## Noise

Few rays per pixel make noise, and the denoiser hides it by mixing past frames.

1. **Fix the source first:** very small and very bright emissive surfaces, lights inside meshes, light range larger than needed, very low roughness.
2. **Motion vectors** right for everything that moves. Without them, any denoiser leaves trails.
3. **One denoiser at a time.** DLSS Ray Reconstruction **replaces** the engine's: it does not go on top. It works only on NVIDIA cards, and AMD's Ray Regeneration only on the RX 9000, so the engine's must also look good.
4. Judge in motion and on video, never on a still screenshot.

## Whoever cannot run it

- Detect support, do not guess by card name: `SystemInfo.supportsRayTracing` in Unity; in Unreal, Lumen falls back by itself.
- The game must be **playable and well lit without rays**. Nothing essential may depend on a reflection: an enemy seen only in the mirror, a puzzle solved by shadow.
- Options menu: off, on, high. Separate from upscaling. Off by default on cards at the limit.
- Light the scene with rays off first, then on. The opposite leaves the ordinary version dark.

## By card maker

| Player has | Expect |
|---|---|
| NVIDIA RTX | Every feature. RTX 20 and 30 have less room |
| AMD RX 6000 or 7000 | Rays with the engine's denoiser |
| AMD RX 9000 | Rays with AMD's AI denoiser, if the game integrates it |
| Intel Arc | Rays. Test apart: another driver, another hardware |
| Integrated graphics, older cards | No rays: this is the version that must look good |
| Mac, phones, Windows on Snapdragon | Check in `references/gpus.md` before promising |

Before writing your own ray shaders, read "Where makers disagree" there: AMD's and Intel's advice is opposite.

## Linux, Mac and Steam Deck

- **Unity:** HDRP ray tracing does not exist on native Linux.
- **Unreal:** ray tracing on Vulkan is marked experimental. Test the exact card and driver before promising.
- **Windows build through Proton:** often the simplest path. Test it as a separate platform.
- **Mac:** in Unreal, experimental; in Unity, not available.
- **Steam Deck:** consider rays off.

## Check

- Each effect has a written gain, a cost in milliseconds and a way to turn it off.
- Measured at the worst point of the map, with the maximum number of characters, on a build.
- With rays off, the critical path reads just as well.
- Tested on the minimum set of `references/gpus.md`: at least one card without rays, one NVIDIA and one AMD.
- Checked in motion: no trails, no boiling light, no blinking on camera cuts.

## Pitfalls

- **Turning on everything at once.** Nobody finds out who costs what.
- **Vegetation.** Wind, cutout leaves and thousands of copies are the worst case for rays.
- **Mixing baked and dynamic light without a plan.** Light is counted twice.
- **Trusting the editor.** It has different resolution, culling and quality.
- **Comparing with a video of another game** made on the best card on the market.

## Skills to combine

`unity-editor-lighting`, `unreal-editor-lighting`, `graphics-upscaling`, `graphics-directx12`, `graphics-vulkan`, `code-performance`. For a renderer of your own or a modified engine: `integrate-dlss-rr`, if installed.
