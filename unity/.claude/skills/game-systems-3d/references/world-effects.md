# Effects, water, wind, decals and destruction

The look of each is decided in `../../art-direction-3d/`. Here is the technology.

## Contents
- Particles and effects
- Water
- Wind
- Decals
- Destruction
- Weather
- Test

## Particles and effects

| | Unity | Unreal |
|---|---|---|
| Common | **Particle System:** on the CPU, reads collisions and talks to scripts. Hundreds per effect | **Niagara**, simulated on the CPU |
| Many | **VFX Graph:** on the GPU. Needs compute shaders. In URP, read its requirements page in the project's version and test on the target | **Niagara**, simulated on the GPU |

- **An effect is a prefab from a pool**, with a maximum number at the same time. What repeats a hundred times is born simple.
- Transparency over transparency is what weighs: few large particles cost more than many small ones.
- **Unreal:** every system with an *Effect Type*, that cuts by distance and quality. Fixed bounds. Without warm-up. Even one simulated on the GPU has a cost on the CPU.
- Partners for Unreal: `ue-niagara-effects`, `unreal-niagara`. For timing and hierarchy: `game-feel`.

## Water

- **Does anyone go in it?** If not, it is a plane with a good material: color by depth, moving foam at the border.
- **Unity:** the ready system belongs to HDRP. In URP, a Shader Graph that reads the scene's depth, or a package.
- **Unreal:** *Water* plugin, with rivers by spline that shape the Landscape. *Single Layer Water* is the shading model for a material of your own.
- Rule apart from the picture: where it is shallow, where one cannot pass and where one cannot build come from a mask or an area, and not from the wave.
- Floating: height of the wave calculated by the same formula in the code, at 3 or 4 points of the body.

## Wind

- Movement of vertices in the material, stronger at the tip: painted by vertex or by height.
- **A single source** (direction, strength, gust) as a global parameter: *Shader Globals* in Unity, *Material Parameter Collection* in Unreal. Grass, trees, cloth and smoke read it.
- Unity's Terrain has wind of its own for grass, and *Wind Zone* for trees that support it.
- Turn it off far away: it also redraws the shadow.

## Decals

- **Unity, URP:** *Decal* renderer feature turned on, and a *Decal Projector* with a material of the Decal type. It only appears on opaque things. The parent without crooked scale.
- **Unreal:** *Decal Actor*, or a material with the Deferred Decal domain. With DBuffer, which is on by default, it enters before the light.
- Marks made by the game: pool, maximum number, time and fade.

## Destruction

From the cheapest, and the first two serve almost every game:

1. **Swap:** the whole piece disappears behind smoke and the destroyed one appears.
2. **Loose parts:** the model comes in pieces (door, wheel, hood), and they come off with physics for an instant.
3. **Broken beforehand:** the pieces are made in the modeling program, and are born together. In Unity it is the way: no ready fracture tool was found in the documentation read.
4. **Chaos Destruction** (Unreal, *Geometry Collection*): breaks in levels, by force. Fields are expensive in a finished game, according to Epic. Remove what broke or stopped, and turn on Nanite in the collection.

- The debris disappears, sinks or stays still without physics. Decide the maximum.
- **Rule first:** life, stages and what falls are data. The break is a consequence. In the network and in the replay, only the rule needs to be the same.
- The pieces must not block the way, unless that is the idea.

## Weather

Rain and dust: particles **around the camera**, and not in the whole map. The ground gets wet by a global parameter. It never hides who is coming: lower the density over the lanes.

## Test

The strongest effect, repeated in the fullest wave, in the built game: time of the frame on the GPU, number of effects alive, and whether one still sees who attacks. Flashes: `../../art-direction-3d/references/effects-motion.md`.
