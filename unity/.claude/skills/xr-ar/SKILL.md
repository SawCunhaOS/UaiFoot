---
name: xr-ar
description: "Designs and configures augmented reality games on phones and mixed reality games"
# full-description: Designs and configures augmented reality games on phones and mixed reality games on headsets, with AR Foundation, ARCore, ARKit, passthrough, scanned rooms, anchors, occlusion, permissions and privacy, in Unity or Unreal. Use when the user mentions AR, augmented reality, mixed reality, MR, passthrough, AR Foundation, ARCore, ARKit, MRUK, anchors or Vision Pro. Not for closed virtual reality (xr-vr).
---

# Augmented and mixed reality

**Single goal:** a game that uses the player's real place, works in bad places and respects other people's presence on camera.

**Team:** device and SDK research with `game-researcher` (Haiku), plan with `game-planner` (Opus), changes with `game-programmer` (Sonnet). Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research before writing

1. **How it works:** `references/status.md` (a dated snapshot) and AR Foundation's feature table per device.
2. **How it is applied:** 3 games of the type, played at home **and** outdoors.
3. **What is expected:** phone or headset? They are different games.

| | Phone (AR) | Headset (mixed) |
|---|---|---|
| Hands | Busy holding the device | Free |
| Session | 1 to 5 minutes, the arm tires | 15 to 30 minutes |
| Audience | Huge | Small |
| Good for | Table, floor, object, street | The whole room |

**Testing the idea:** if the game stays the same with the camera off, AR is decoration. Remove it and gain battery, audience and simplicity.

## Choose

- **Unity with AR Foundation**: one project for Android, iPhone, Quest and Android XR. The shortest path.
- **Unreal**: phones through the *Handheld AR Template*, with ARKit and ARCore. In Unreal, OpenXR is only for headsets: phone and headset are separate paths.
- **Vision Pro**: PolySpatial, with a paid Unity plan.

## Configure in Unity

1. AR Foundation, ARCore and ARKit at the **same version**.
2. *XR Plug-in Management*: enable each platform's provider.
3. *ARCore > Requirement*:
   - **Required**: the store shows the game only to compatible devices.
   - **Optional**: installs on all. The game must work without AR.
4. At startup, check support and install the missing service. Applies to both modes.
5. Quest: *Unity OpenXR: Meta* and, for rooms and furniture, MRUK.

## Design for the real world

The player's place is dark, small, messy and has people walking by.

1. **Finding the surface is the tutorial.** Show what to do ("move the phone slowly") and what was already found. No surface in 10 seconds: offer help and another way.
2. **Adjustable scale.** The board fits in 40 cm. Give a reposition button.
3. **Looks in place:** shadow on the floor, light estimated from the environment, occlusion when available.
4. **Anchor** everything that stays still. A sliding object breaks the illusion.
5. **Tracking lost?** Pause, say why and resume from where it stopped.
6. **Do not ask players to walk backwards** or stare only at the screen while walking. Remind them to look around, and never place a goal on a street, stairs or someone else's property.
7. **A mode without AR** when possible, for whoever is on the bus.

On headsets:
- Read the room, but have a plan for an **unscanned** one.
- Keep the center of view free: a large opaque object hides real furniture.
- Doors, windows and people stay visible always.

## Camera and privacy

It is a store requirement and a matter of respect.

1. Ask for permission **at the moment of use**, saying what for. Denied? The game explains and continues without AR.
2. iPhone: camera usage text filled in, in plain language.
3. ARCore: state prominently that the game uses Google's service and how it handles data. Cloud anchors and location need their own notice.
4. Quest: access to the camera image has a separate permission. Ordinary passthrough does not need it: **do not ask if you only want to show the room**.
5. Do not record or send images without a clear request. The camera catches people who agreed to nothing.
6. Games for children have extra rules in every store: check before designing.

## Performance

Camera, tracking and game together heat the phone. Target 30 stable frames, measured **after 10 minutes**. Turn off surface detection once the player has placed the game.

## Test

- AR Foundation's **XR Simulation**: virtual rooms in the editor, without a build. It does not replace the device.
- MRUK loads a room from a prefab or file, to test several without leaving the chair.
- **Mandatory test places:** bedroom at night, smooth white table, reflective ceramic floor, crowded room, strong sun.

## Check

- [ ] From the icon to the first object in place in under 30 seconds
- [ ] Works in the five places, or explains why not
- [ ] Denied permission does not lock the game
- [ ] A call, screen lock and return do not lose the match
- [ ] A mid-range Android, not only your own phone
- [ ] The privacy policy mentions the camera

## Pitfalls

- **A demo that only runs in the office.**
- **A mechanic that requires a large room.** Few people have one.
- **Assuming every device does everything.** Occlusion, mesh and body tracking vary: query at startup.

## Skills to combine

`hz-unity-meta-mixed-reality-utility-kit`, `hz-unity-passthrough-camera-access`, `hz-immersive-designer`, `create-xr` (project base; does not cover mixed reality).
