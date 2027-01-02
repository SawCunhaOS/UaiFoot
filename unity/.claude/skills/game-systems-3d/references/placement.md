# Pointing, placing and selecting

## Contents
- From the pointer to the ground
- Does it fit?
- Grid or free
- Follow the slope or not
- The ghost
- Controller and touch
- Selecting
- Range on uneven ground
- Test

## From the pointer to the ground

1. A ray from the camera through the pointer, **only against the layer of the ground**. Hitting towers, enemies or interface moves the ghost to strange places.
2. Unity: `Camera.ScreenPointToRay` and `Physics.Raycast` with a *LayerMask*. The terrain needs its *Terrain Collider*. Unreal: *Get Hit Result Under Cursor by Channel*, or a line trace on a channel created for the ground.
3. If the pointer is over the interface, nothing happens in the world.
4. **On flat ground, use a mathematical plane:** simpler, and it never misses.
5. The ray gives the point and the normal. Keep the last valid one for when it goes out of the map.

## Does it fit?

Ask in this order, from the cheapest, and stop at the first no. **Each no has a name**, that the interface shows:

| Question | How |
|---|---|
| Enough money? | Rule |
| Inside the build area? | A mask painted by the designer, a layer or an area. Do not leave it to physics |
| Too steep? | Angle between the normal and up. In Unity, `TerrainData.GetSteepness`, with coordinates from 0 to 1 |
| Is the ground level under the whole base? | Height at the four corners: difference below a limit |
| Is it on top of something? | Overlap test with the shape of the base, with a small margin |
| Does it block the way? | If the game does not allow it, look for the path **before** confirming |

- **The rule decides again on confirming**, and not the picture of the ghost: the wave may have changed the state.
- The same function serves the ghost, the click, the AI and the tests.

## Grid or free

| | Grid | Free |
|---|---|---|
| Good for | Mazes, precise fitting, controller, saving | Real places, organic look |
| Problem | It fights with diagonal roads and reliefs | Tiny gaps, comparing positions, the controller |

**The middle path:** free position that snaps to things near it: edge of the road, side of another tower, preferred points. And a minimum distance between bases.

## Follow the slope or not

- Turrets and buildings stay **upright**, with a base that goes down into the ground. Tilted, they look like a mistake.
- Spikes, tapes, marks and low barriers follow the normal.
- Flattening the ground under the building changes terrain, vegetation and paths: only if building is the center of the game.

## The ghost

- The real model with a material of its own, without collision, shadow or logic.
- It answers on the same frame. The test of the path, which is slower, may arrive a little later: until then, "checking".
- Rotation by key or wheel, in fixed steps.
- Marks, colors and reasons: `../../art-ui-3d/references/world-marks.md`.
- Cancel is always the same button. Placing several in a row: a key held down.

## Controller and touch

- **Controller:** the center of the screen is the pointer and the camera moves; or the ghost jumps between suggested places. The second is faster when the valid places are few.
- **Touch:** drag, with the ghost above the finger, and confirm with a separate button.

## Selecting

- Click: a larger target than the model, at least on small things. If several are under it, the closest to the point.
- **Rectangle:** project the center of each unit on the screen and see whether it is inside. There is no need for physics.
- Double click: all of the same type on the screen.
- Highlight of the one under the pointer before the click.

## Range on uneven ground

Decide one and write it down: distance on the plane (simple, equal at any height) or in space (being high up lowers the reach on the ground). If height gives an advantage, make it an explicit rule, shown in the ghost, and not a consequence of geometry. Line of sight: a ray from the muzzle to the center of the target, a few times per second and not on every frame.

## Test

1. On each kind of ground: flat, slope, edge of the map, border between two terrains, on top of a road.
2. Each reason for "no", one by one.
3. Click on the interface, over the map: nothing is placed.
4. With the controller, from beginning to end.
5. Place during the fullest wave.
