---
name: unity-editor-camera
description: "Configures game cameras in the Unity 6 Editor with Cinemachine 3"
# full-description: Configures game cameras in the Unity 6 Editor with Cinemachine 3, such as following a character, 2D with limits, third person, free orbit, top-down, group and shake. Use when the user mentions Cinemachine, CinemachineCamera, a follow camera, dead zone, a camera going through walls, confiner, Virtual Camera or Cinemachine Brain. Not for cutscene sequences (unity-editor-timeline) or programming a custom camera (partner camera-systems).
---

# Camera in Unity with Cinemachine

**Single goal:** make the camera show what the player needs to see to decide, without drawing attention.

**Team:** one `game-programmer` (Sonnet) builds, only one at a time in the editor. Scripts the scene uses can go to another, at the same time. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research before changing anything

1. **Version:** `com.unity.cinemachine` in `Packages/manifest.json`. Version 3 renamed parts of 2: *Virtual Camera* became **Cinemachine Camera**. Do not mix tutorials.
2. **How it works and is applied:** `references/research.md`.
3. **What is expected:** `docs/design/art.md` locks angle, distance and field of view of a 3D game: follow it. In `docs/design/`, what must the player see at the worst moment (enemy behind, next platform, whole map)?

## Steps

1. **Ensure the trio:** a single Unity Camera, with **Cinemachine Brain**, and one or more **Cinemachine Cameras** on separate objects. Never one inside the other.
2. **Start from a ready-made camera:** right-click the target, *Cinemachine*, and choose. The target already enters **Tracking Target**.

   | Game | Menu | Main piece |
   |---|---|---|
   | 2D | Targeted Cameras > 2D Camera | Position Composer |
   | 3D character | Targeted Cameras > Follow Camera | Follow and Rotation Composer |
   | Orbit with mouse or stick | Targeted Cameras > FreeLook Camera | Orbital Follow |
   | Over-the-shoulder aim | Targeted Cameras > Third Person Aim Camera | Third Person Follow |
   | Several targets | Targeted Cameras > Target Group Camera | Group Framing |
   | Rail | Dolly Camera with Spline | Spline Dolly |
   | Strategy, seen from above | A plain Cinemachine Camera on an empty pivot | Position Composer or Follow |
   | Vehicle being driven | Targeted Cameras > Follow Camera | Follow and Rotation Composer |

3. **Adjust in this order:** distance and lens, position on screen, **Dead Zone**, **Damping**, and only then **Lookahead**. Each depends on the previous.
4. **Avoid obstacles and set limits:**
   - 3D: **Deoccluder** extension. Obstacles need a collider and their own layer.
   - 2D: **Confiner 2D** extension with a polygon.
5. **Transitions:** one camera per situation; the active one with the highest **Priority** takes over. Adjust the blend in **Default Blend** on the Brain.
6. **Shake:** **Impulse Source** on the cause and **Impulse Listener** on the camera. Offer an option to turn it off.
7. **Tune while playing:** tick **Save During Play** on any Cinemachine Camera. What changes in Play stays saved.

## Seen from above, strategy

1. The camera follows an **empty pivot on the ground**, and the input moves the pivot: keys, edge of the screen, dragging, stick. Speed grows with the zoom.
2. **Zoom** changes the distance (perspective) or the orthographic size, between two limits, toward the pointer. Steps with smoothing.
3. **Limits** on the pivot, so that the map never leaves the screen. Clamp the position by code, or *Confiner 3D* with a box.
4. Rotation: none, or in steps of 90 or 45 degrees, with a key that goes back. Free rotation makes people lost.
5. A key goes to the point of danger, and another to the base.
6. Shake is weak and never moves the pivot: whoever is aiming loses the point.

**Vehicle:** follow the position and only the horizontal direction, without the roll. Lookahead and field of view grow a little with speed.

## Starting points

| Situation | Dead Zone | Damping | Note |
|---|---|---|---|
| 2D platformer | small horizontally, larger vertically | low horizontally | camera does not jump on each jump |
| Still top-down view | no following | not applicable | show the whole map, if it fits |
| Third-person action | small | low to medium | high damping feels like lag |

These are directions, not values: tune with the character at top speed.

## Check

- At top speed, danger is visible with time to react. Measure the seconds.
- Against a wall, the camera does not enter the geometry.
- Switching cameras while in control does not reverse the player's direction.
- Tested at 16:9 and at the narrowest ratio the game accepts.
- **Show Debug Text** on the Brain confirms which camera is active.

## Pitfalls

- **Jitter:** target moved by physics and camera updated at another rate. Review **Update Method** on the Brain and the Rigidbody's interpolation. High Lookahead also amplifies noise.
- **A straight-down view spins by itself:** use **World Up Override** on the Brain.
- **Confiner 2D does not update** when polygon points or zoom change: clear the cache on the component or by script. For several areas, use one camera per area and blend.
- **Timeline outranks Priority** while playing.

## Code skills to combine

`camera-systems`, `game-feel`, `unity-input-system`.
