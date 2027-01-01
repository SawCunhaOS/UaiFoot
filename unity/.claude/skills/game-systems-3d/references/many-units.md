# Many units

## Contents
- Find out what weighs
- Stages
- Rule, in batches
- Drawing: Unity
- Drawing: Unreal
- Animation of crowds
- Test

## Find out what weighs

It is almost never the triangles. Measure separately (`code-performance`): the rule of each one, search for targets, physics, path, animation, drawing, shadow, effects, health bars. Turn off one at a time in the fullest scene.

## Stages

| At the same time | Usually enough |
|---|---|
| Up to about 100 | Common objects, reused from a pool, no search on every frame |
| Hundreds | One manager that updates all of them in arrays, simple collision, animation by distance, copies grouped in drawing |
| Thousands | Data and systems: DOTS in Unity, Mass in Unreal |

The bands are a starting point. The number that counts is that of your fullest scene. Changing stage is rewriting: test with the planned maximum **before** the game grows.

## Rule, in batches

- **Pool:** create at loading, turn on and off during the game.
- **Searching for targets:** a few times per second, spread over the frames, with a grid of space instead of comparing everyone with everyone.
- **Physics:** units that follow a route do not need a Rigidbody. Shots that always hit do not need collision.
- **Paths:** many to the same goal, calculate once for all (a direction field, or the distance along the route).
- What is off the screen keeps its rule, and loses animation, effects and sound.

## Drawing: Unity

- Same mesh and same material: **GPU Resident Drawer** in URP (Forward+, and Deferred+ in newer versions; SRP Batcher on, *BatchRendererGroup Variants* on *Keep All*), or drawing by code with `Graphics.RenderMeshInstanced`. Ticking *GPU Instancing* in a common URP material changes nothing, because the SRP Batcher comes first. The Resident Drawer leaves out what is under an *Animator* and what uses `MaterialPropertyBlock`.
- **Different color per unit** without leaving the group: a texture palette and UV per variation, or a few shared materials.
- **LOD Group** or Mesh LOD, and shadow off on the far ones.
- Thousands: Entities and Entities Graphics (`unity-ecs-dots`).

## Drawing: Unreal

- **Instanced Static Mesh**, or the hierarchical one, for equal pieces. Color per copy: *Per Instance Custom Data*.
- **Nanite** solves triangles, and not the number of materials.
- **Significance Manager** and animation by budget lower what is far away.
- Thousands: Mass (`ue-mass-entity`).

## Animation of crowds

From the cheapest: turning rigid parts by code (wheels, turret), movement of vertices in the material, animation recorded in a texture, skeleton with a lower update rate far away, full skeleton. Seen from above, the first two are usually enough for vehicles.

## Test

The fullest wave planned, plus 50%, in the built game, on the weakest machine, for five minutes: average time and the worst 1% of the frames. Memory that grows without stopping is a pool that does not return.
