---
name: unity-editor-lighting
description: "Lights scenes in the Unity 6 Editor with URP or HDRP"
# full-description: Lights scenes in the Unity 6 Editor with URP or HDRP, covering main light, ambient, fog, Volume, probes and the choice between baked and real-time light, to set mood and guide the player. Use when the user mentions lighting, light, shadow, lightmap, bake, Adaptive Probe Volumes, Global Volume, exposure, a dark or washed-out scene, mood or atmosphere in Unity. Not for an isolated post-processing effect (urp-postprocessing, inside using-unity) or shaders.
---

# Lighting in Unity

**Single goal:** make light say where to go, what matters and what mood this is, within the platform's budget.

**Team:** one `game-programmer` (Sonnet) builds, only one at a time in the editor. Scripts the scene uses can go to another, at the same time. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research before changing anything

1. **Version and pipeline:** `ProjectVersion.txt` and *Edit > Project Settings > Graphics*. URP, HDRP and Built-in have different options, and 6.7 changed defaults (see the reference).
2. **How it works and is applied:** `references/research.md`.
3. **What is expected:** read `docs/design/art.md` if it exists (camera, colors by role, light, tone mapping: `art-direction-3d`), and follow it. Then 3 reference images of the mood and the plan with the critical path.

## Choose the strategy first

| Scene | Starting strategy |
|---|---|
| Fixed, mobile or weak machine | Baked, with probes for what moves |
| Fixed with some effects | Mixed: main light in real time, the rest baked |
| Day and night, or scenery that changes | Real time, with few shadow-casting lights |
| 2D in URP | Light 2D |

Switching midway through production redoes the lighting of every level.

## Steps

In **HDRP**, fix the exposure first, and set ambient, sky and fog in the Volume (*Visual Environment*, *Gradient Sky* or *Physically Based Sky*, *Fog*, *Exposure*), not in the Lighting window. HDRP no longer receives new features, and Unity points new projects to URP: do not switch to it without the user deciding.

1. **Reset:** remove loose lights and keep the blockout gray. Good light shows on gray.
2. **Main light:** one directional. Elevation of 35° to 50°, sideways to the path, to give volume. Overhead sun flattens everything.
3. **Ambient:** *Window > Rendering > Lighting*, Environment tab. Use Gradient with a cool sky and warm ground, so shadows are not dead gray.
4. **Guide:** make the goal lighter or differently colored than its surroundings. One idea per screen.
5. **Supporting lights with a visible reason:** window, lamp, fire. Check how many cast shadows.
6. **Fog** to separate planes and hide the end of the map.
7. **Global Volume:** *GameObject > Volume > Global Volume*, with Tonemapping first (the one in `art.md`, if decided), then exposure or Color Adjustments and discreet Bloom. Check that the camera has **Post Processing** on.
8. **If baked:** mark fixed objects as static for GI, ensure lightmap UVs and bake at low quality until the layout freezes.
9. **Moving objects** need probes: Light Probe Group or Adaptive Probe Volumes.

## Check

- **Squint test:** blur the screenshot. Is the lightest point the goal?
- **Gray test:** without color, do enemy and floor still separate?
- The player sees what they need on a bad monitor in a bright room.
- Frames per second measured on the target machine, at the worst point.
- The character does not suddenly change brightness when crossing an area.

## Pitfalls

- **Correcting a dark scene with exposure** before getting the light right: it washes out the rest.
- **Bloom for mood.** If everything glows, nothing draws attention.
- **Geometry changed, so the baked light is old.** Bake again before judging.
- **Old tutorials:** real-time Enlighten and baked Occlusion Culling are marked obsolete in 6.7.

## Code skills to combine

`color-game` (light and shadow colors that match the palette, if installed), `graphics-raytracing`, `using-unity` (urp-postprocessing, craft-game-floors, migrate-birp-to-urp, analyze-profiler-captures), `game-visuals`, `performance-optimization`.
