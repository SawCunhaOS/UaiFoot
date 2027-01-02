---
name: xr-vr
description: "Designs and configures virtual reality games in Unity or Unreal with OpenXR"
# full-description: Designs and configures virtual reality games in Unity or Unreal with OpenXR, for Quest, PC VR, Steam Frame and Android XR, covering comfort, locomotion, reach, text, performance and testing without the device. Use when the user mentions VR, virtual reality, a headset, Quest, SteamVR, OpenXR, XR Interaction Toolkit, motion sickness, teleport, hands or motion controllers. Not for augmented or mixed reality (xr-ar) or ordinary slowness (code-performance).
---

# Virtual reality

**Single goal:** a comfortable VR game that runs at the device's rate and can be played seated or standing.

**Team:** device and SDK research with `game-researcher` (Haiku), plan with `game-planner` (Opus), changes with `game-programmer` (Sonnet). Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research before writing

1. **How it works:** `references/status.md` holds a dated snapshot. Devices, SDKs and package names change every year.
2. **How it is applied:** play 3 VR games of the genre, noticing how players move and grab.
3. **What is expected:** which device is the minimum? It decides everything.

## The question that comes first

**Why in VR?** What do hands, scale or presence do that a screen does not? Without an answer, the game costs double and reaches fewer people. Go back to `gd-concept`.

## Choose

| Situation | Start with |
|---|---|
| Small team, first VR | **Unity + OpenXR**, on a Quest. More guides and official skills |
| Already uses Unreal | VR Template with OpenXR. For Quest, the mobile renderer |
| PC VR | The same project through OpenXR, tested on SteamVR |
| Vision Pro | Only with a strong reason: requires a paid Unity plan and another input model |

**One device until the vertical slice.** OpenXR makes it easier to reach others, but controls, performance and store are tested one by one.

## Configure

**Unity**
1. *XR Plug-in Management* with **OpenXR** and the device's package (Quest: *Unity OpenXR: Meta*). The *Oculus* package is obsolete.
2. **XR Interaction Toolkit** to grab, point and move. **XR Hands** if there are hands.
3. Quest: URP, Vulkan, linear color, single-pass rendering, MSAA 4x, foveation on. No SSAO, and HDR only if needed.
4. Let the Package Manager choose package versions.
5. The official plugin has the `create-xr` guide.

**Unreal**
1. Start from the **VR Template**. The OpenXR plugin serves headsets without per-device code.
2. Quest: *Forward Shading*, MSAA 4x, *Instanced Stereo*, *Mobile Multi-View*, Vulkan. **No Lumen or Nanite.**
3. Input through Enhanced Input.

## Comfort rules

| Rule | Number |
|---|---|
| The head controls the camera | **Never** move, shake or turn the camera by itself |
| Frame rate | Locked. A drop in VR is nausea, not ugliness |
| Default locomotion | Teleport and turning in steps of 30 to 45° |
| Continuous movement | The player's option, with a vignette |
| Interface | 1 to 2 m away, fixed to the world or wrist, never to the head |
| Nothing to touch | Closer than 0.5 m |
| Text | At least 1° of view: 17.5 mm tall at 1 m |
| What matters | Within 30° of the center |
| Target | 48 mm with a controller, 64 mm with hands |

Cutscene: fade out, change place and fade in. The camera is always driven by the player.

## Design for different bodies

- Playable **seated** (reach around 0.6 m), with **one hand** and in a small room.
- A button to recenter and adjust height, always at hand.
- Nothing essential on the floor or above the head without an alternative, such as grabbing from a distance.
- Left and right hand swappable.
- Not every new device ships controllers. If possible, plan hand input.
- Short sessions: a stopping point every 10 to 15 minutes.

## Performance

| Display | Per frame |
|---|---|
| 72 Hz | 13.9 ms |
| 90 Hz | 11.1 ms |
| 120 Hz | 8.3 ms |

That time covers **two eyes**. Transparency and post-processing are the first to cut. Measure on the device after 15 minutes, with `code-performance`.

*Application SpaceWarp* renders half the frames and fills in the rest. It needs correct motion vectors and spoils thin text and fast action. It is a reserve, not a plan.

## Test

| Without the device | On the device |
|---|---|
| Logic, menus, flow | Comfort, scale, text, reach, performance |

- **Meta XR Simulator**: complete on Windows, limited on macOS. Do not count on it on Linux without testing.
- The Interaction Toolkit's **XR Device Simulator**: keyboard and mouse in the editor.

**VR playtest** (`gd-playtest`): at least 3 people who do not play VR. Ask about nausea every 5 minutes and stop at the first sign, without insisting. Developers grow immune and are no measure.

## Check

- [ ] Locked rate on the weakest device, in the worst scene
- [ ] Start to finish seated
- [ ] The menu pauses when the headset comes off
- [ ] Comfort options before the first movement
- [ ] Text read **in the headset**
- [ ] Store requirements (`references/status.md`)

## Pitfalls

- **Porting a screen game.** Interface, pacing and camera must be redone.
- **Validating on the monitor.** Text and scale are misleading there.
- **Grabbing everything.** Each grabbable object must respond well. Ten excellent ones beat a hundred.

## Skills to combine

`create-xr` (Unity), `hz-immersive-designer`, `hz-unity-code-review`, `hz-new-project-creation` (has the Unreal guide), `hz-xr-simulator-install-and-configure`, `hz-store-submit`.
