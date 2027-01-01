---
name: graphics-upscaling
description: "Chooses, enables and tests upscaling and frame generation in Unity or Unreal"
# full-description: Chooses, enables and tests upscaling and frame generation in Unity or Unreal games, with DLSS, FSR, XeSS, TSR, STP and MetalFX, including menus, latency and image flaws. Use when the user mentions DLSS, FSR, XeSS, TSR, STP, MetalFX, frame generation, upscaler, super resolution, trails or ghosting in the image, Reflex or gaining FPS with AI. Not for finding why the game is slow (code-performance) or choosing the graphics API (graphics-directx12, graphics-vulkan).
---

# Upscaling and frame generation

**Single goal:** render fewer pixels and deliver a good image on each card, without hurting the game's readability or response.

**Team:** version and support research with `game-researcher` (Haiku), plan with `game-planner` (Opus), changes with `game-programmer` (Sonnet). Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research before changing anything

This subject changes every few months. `references/status.md` holds a dated snapshot. **Check again** if it is over two months old:

1. **How it works:** current SDK and plugin version, on the maker's page. What each card maker supports: `../graphics-raytracing/references/gpus.md`.
2. **How it is applied:** does the plugin exist for **this** engine version? It usually lags behind.
3. **What is expected:** the audience's cards and the frame target.

And measure first. Upscaling relieves the **GPU**. If the limit is the CPU, it helps nothing: confirm with the Profiler or `stat unit`.

## Choose

| Situation | Start with |
|---|---|
| Small game, one person | Only the engine's: **STP** (Unity) or **TSR** (Unreal). Runs on any card |
| PC with a varied audience | The engine's, plus **DLSS** and **FSR** (in Unity's URP, from 6.7 on) |
| Intel cards matter | Add **XeSS** |
| Native Linux | The engine's. The others only after testing |
| Mac and iPhone | MetalFX |
| 2D or pixel art | None: it spoils the pixel. Use whole-number scaling |

**Always** keep one that works on any card. Frame generation is an extra, never the way to reach the minimum target.

## Steps

1. **Prepare the game.** Every temporal upscaler needs:
   - motion vectors for **everything** that moves, including vegetation and shader animation;
   - depth and camera jitter, which the engine handles if you use its path;
   - **interface drawn after** upscaling, at full resolution;
   - a texture sharpness adjustment (mip bias) of `log2(internal ÷ final resolution)`, for example −0.58 at 67%;
   - history reset on camera cuts and teleports.
2. **Enable the engine's one** and make it good. The others use the same data, so a flaw that shows here will show in all.
3. **Unity, URP from 6.7:** in the URP asset, *Quality* section, the **Upscaler Priority** list. NVIDIA's and AMD's need the built-in package. **URP before 6.7** has only the **Upscaling Filter** field, with FSR 1 and STP: for DLSS and FSR 2 or later, move to 6.7 or HDRP. In HDRP, *Advanced Upscalers By Priority*. The first in the list that the card accepts is used.
4. **Unreal:** *Project Settings > Rendering*, Anti-Aliasing Method on **TSR**; scale with `r.ScreenPercentage`. DLSS, FSR and XeSS come through the maker's plugin, one at a time.
5. **Options menu:** technique, quality, sharpness and frame generation **separate**. Show only what the card accepts. Pick a default automatically.

   | Mode | Scale per axis | From 4K, renders |
   |---|---|---|
   | Native (DLAA and similar) | 100% | 3840×2160 |
   | Quality | 67% | 2560×1440 |
   | Balanced | 58 to 59% | about 2240×1260 |
   | Performance | 50% | 1920×1080 |
   | Ultra performance | 33% | 1280×720 |

   At 1080p, avoid going below Quality: there are too few pixels to rebuild from.
6. **Frame generation, if used:**
   - only with **60 real frames** or more, because it improves fluidity, not control response;
   - together with the maker's latency reduction (Reflex, Anti-Lag 2, XeLL);
   - deliver the interface on a separate layer, otherwise text shakes;
   - show real and generated frames separately when measuring.

## Test

Compare with the native image, in **motion**, not in a still capture:

- [ ] Grids, wires, foliage and hair against the sky
- [ ] Particles, smoke, glass and holograms
- [ ] Fast object over a still background, and camera turning fast
- [ ] A screen inside the game and animated textures
- [ ] Camera cut, menu opening, teleport
- [ ] Interface text sharp in all modes
- [ ] Switching technique during the game, without restarting or freezing
- [ ] Alt+Tab, resolution change, HDR on and off

| Flaw | Likely cause |
|---|---|
| Trail behind the object | Missing motion vector |
| Particles vanish or blur | Transparency without a reactive mask |
| Everything shakes | Jitter applied twice or with the wrong sign |
| Blurry textures | Mip bias not adjusted |
| Trail after a cut | History was not reset |
| Shaking interface | Interface entered frame generation |

## Check

- Frames **and** response time measured on at least one card of each brand promised.
- The game reaches the minimum target **without** frame generation.
- An unsupported card falls back to the engine's one, without errors.
- SDK license and credits checked: each maker has logo and distribution rules.

## Pitfalls

- **Upscaling to hide a heavy game.** If native 1080p already does not run, the problem is elsewhere.
- **DLSS 5 is not upscaling.** It redraws lighting and materials, changes the game's art, costs performance and runs only on RTX 50. It is an art direction decision, through `game-change`.
- **Swapping the DLL on your own** for a newer version may work and may break. Only with full testing.

## Skills to combine

`graphics-directx12`, `graphics-vulkan`, `performance-optimization`, `game-ui-ux`.
