# Third-person action, souls-like, 3D platforming

**The promise:** I control this body well, and what I see is what hits.

## What makes or breaks it

1. **Movement alone in an empty room.** If running, turning and jumping are not good there, no enemy saves it.
2. **Camera.** Usual problems: enters walls, hides behind leaves, aims off-center, causes nausea when it shakes. Usual answers: go around obstacles, make what is between fade, recenter in combat, delay a little. A fixed camera avoids most of them and helps to judge jumps, but each place has to be built and tested for it, and going from one camera to another is work. Prototype two places with the change between them before choosing it.
3. **Reading the enemy.** Warning, hit, recovery. The window to react is born from the animation, and not from a table.
4. **Commitment.** How much can an action be cancelled? Little: weight, caution, souls-like. A lot: fluid, combos. Choose one.

## Forgiveness

Jump shortly after the edge, button pressed a little early, correction at the corner, generous hit on the enemy and strict on the player. The developer of Celeste described these as widening what the player meant to do. In 3D, add: snapping to ledges, and a shadow right below the character.

## Souls-like, in particular

- The way back after dying is part of the difficulty: each repetition of a long walk punishes twice. Put the return point near the boss.
- Stamina is optional. What cannot be missing is the readable enemy.

## Camera and controls

Left stick moves relative to the camera, right one looks. Lock on the enemy only if there is melee combat: it changes camera, movement and dodging, so prototype it early. Technology: `camera-systems`, `unity-editor-camera`, `ue-gameplay-cameras`, `../../game-systems-3d/references/physics-characters.md`.

## Prototype and killer question

One room, one enemy with two attacks, one dodge or block, one hit. **Does whoever died know why, and want to try again at once?**

## Scope traps

Number of different enemies (each asks for animation), long combos, transitions between everything, several weapons, climbing. A single weapon with three moves and four enemies sustains hours.

## Test

Time until the first dodge on purpose; deaths that the player calls unfair; camera touched by hand during a fight; nausea after 20 minutes.
