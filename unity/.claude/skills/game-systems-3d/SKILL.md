---
name: game-systems-3d
description: "Chooses the technology of a 3D game in Unity or Unreal and sets up what no other"
# full-description: Chooses the technology of a 3D game in Unity or Unreal and sets up what no other skill covers, such as vehicles, placing pieces on terrain with the pointer or the controller, hundreds of units on screen, visual effects systems, water, wind, decals, destruction, physics and the 3D character, with a map that says which skill handles each of the others. Use when the user mentions cars or vehicle physics, building or placing towers on a slope, a ghost that says whether it fits, crowds, instancing, VFX Graph, Niagara, a river, breaking buildings, ragdoll, cloth, a jittering character, or asks which 3D technology the game needs or what is missing. Not for the look of these things (art-direction-3d), importing models (art-import-3d) or the general architecture (game-architecture).
---

# 3D technology of the game

**Single goal:** the simplest technology that gives what the player notices, on the target machine.

**Team:** one question per `game-researcher`. Each system goes to one `game-programmer`, in its own files, with a test scene. `game-tester` runs the fullest moment. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research before choosing

1. **How it works:** what the player does and notices. "Cars that follow the road and take shots" and "I drive a car" are two different technologies.
2. **How it is applied:** engine version, pipeline, what the project already uses, and the state of the feature in **that** version: finished, preview, experimental.
3. **What is expected:** weakest machine, how many at the same time, and whether it must give the same result every time (replay, network).

## Steps

1. List what the game needs, with the map below. One line for each: who handles it, and which is the simplest option.
2. **Start from the simplest** and go up only when a test shows that it is not enough.
3. Prove the one with the most risk in a separate scene, with the planned number of copies (`prototype-fast`).
4. Record the choice, the reason and what would make it change in `docs/technical/` (`game-architecture`).
5. Build, measure at the fullest moment, and keep the test scene.

**Preview or experimental** does not enter a game that will be sold without a plan B written down.

## Guides of this skill

| Need | Guide |
|---|---|
| Vehicles that follow, chase or are driven | `references/vehicles.md` |
| Pointing at the ground, placing, slope, grid, ghost, selecting many | `references/placement.md` |
| Dozens to thousands of units | `references/many-units.md` |
| Effects, water, wind, decals, destruction | `references/world-effects.md` |
| Physics or not, the character in 3D, jitter, ragdoll, cloth, hair, faces | `references/physics-characters.md` |

## Map: who handles what

| Technology | Unity | Unreal |
|---|---|---|
| Import models, collision, levels of detail | `art-import-3d` | `art-import-3d` |
| Style, light, shadow, reflection, texture | `art-direction-3d` | `art-direction-3d` |
| Light in the editor | `unity-editor-lighting` | `unreal-editor-lighting` |
| Materials and shaders | `shader-programming`, `using-unity` | `ue-materials-rendering` |
| Terrain | `unity-editor-terrain` | `unreal-editor-landscape` |
| Level in gray | `unity-editor-blockout` | `unreal-editor-blockout` |
| Scattering by rule | `procedural-gen` | `unreal-editor-pcg` |
| Large worlds | `unity-editor-scene-prefabs`: additive scenes | `unreal-editor-world` |
| Camera | `unity-editor-camera` | `ue-gameplay-cameras`, `camera-systems` |
| Skeleton and animation | `unity-animation` | `ue-animation-system` |
| Physics | `unity-physics` | `ue-physics-collision` |
| Paths | `unity-navmesh` | `ue-ai-navigation` |
| Interface | `art-ui-3d`, `create-ui` | `art-ui-3d`, `ue-ui-umg-slate` |
| Cutscenes | `unity-editor-timeline` | `unreal-editor-sequencer` |
| Sound in space | `audio-design` | `ue-audio-system` |
| Upscaling, ray tracing | `graphics-upscaling`, `graphics-raytracing` | the same |
| Measuring | `code-performance` | `code-performance`, `ue-profile-gpu` |
| VR and AR | `xr-vr`, `xr-ar` | `xr-vr`, `xr-ar` |

**Only the choice, without the step by step:** cloth, hair and faces. Research with `game-researcher` in the documentation of the version before promising them.

Saving, inventory, missions, settings, pause: `game-systems-common`. What each genre asks for: `gd-genres`. Online: `gd-multiplayer`.

## Check

- [ ] Each need has an owner and the simplest option that serves
- [ ] State of each feature checked in the project's version
- [ ] Fullest moment measured on the weakest machine, in a built game
- [ ] What is experimental has a plan B

## Pitfalls

- **Simulating what nobody drives.** Forty cars with suspension, seen from above.
- **Choosing by the demonstration video.** It runs on another machine, with one car.
- **Mixing rule and picture.** The rule (where it is, how much damage) does not depend on the wheel turning.

## Next

`game-task` to build, `game-feel` for the response, `gd-balancing` for the numbers.
