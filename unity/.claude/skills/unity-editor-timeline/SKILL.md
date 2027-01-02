---
name: unity-editor-timeline
description: "Builds cutscenes and gameplay sequences in the Unity 6 Editor with Timeline"
# full-description: Builds cutscenes and gameplay sequences in the Unity 6 Editor with Timeline, Playable Director, tracks, signals and Cinemachine shots. Use when the user mentions Timeline, a cutscene, cinematic, Playable Director, Signal Emitter, opening sequence, timed event or scripted scene camera in Unity. Not for the gameplay camera (unity-editor-camera), writing the story (gd-narrative) or animation states (partner unity-animation).
---

# Sequences in Unity with Timeline

**Single goal:** arrange in time what happens in a scripted scene and return control to the player smoothly.

**Team:** one `game-programmer` (Sonnet) builds, only one at a time in the editor. Scripts the scene uses can go to another, at the same time. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research before changing anything

1. **Version** of `com.unity.timeline` in `Packages/manifest.json`.
2. **How it works and is applied:** `references/research.md`.
3. **What is expected:** read the scene script in `docs/design/story/scenes/`, or the beat in `narrative.md` if there is no script. What must the player know at the end? If it can be shown through play, do not make a cutscene.

## Steps

1. **Sketch on paper**, or follow `docs/design/story/storyboards/` if it exists (`gd-storyboard`): shot, duration, what is seen, sound. Without a storyboard, 3 to 6 shots are enough for most.
2. **Create:** an empty object `TL_SceneName`, *Window > Sequencing > Timeline*, **Create** button. This makes the asset (tracks and clips) and the **Playable Director** (links to scene objects).
3. **Lock the window** with the padlock so it does not switch when something else is clicked.
4. **Cameras first:** create the Cinemachine Cameras for the shots, drag the camera with the Brain into the Timeline, *Create Cinemachine Track*, and drag each camera onto the track. Touching clips cut; overlapping clips blend.
5. **Action:** Animation Track for characters, Activation Track to turn things on and off, Control Track for particles, prefabs and Timelines inside Timelines.
6. **Sound:** Audio Track. Cut on the beat of the sound, not the clock.
7. **Notify the game with signals:** track header menu, **Add Signal Emitter**, create the Signal Asset and handle it in the object's **Signal Receiver**. Use it to open a door, release an enemy or return control.
8. **Define start and end:** turn off **Play On Awake** if it depends on a trigger and choose the **Wrap Mode**.
9. **Skipping:** every scene seen more than once must be skippable, and skipping must leave the world in the same state as watching.

## Taking and returning control

- Disable input before the first cut.
- End with the character where the gameplay camera will pick them up.
- Blend to the gameplay camera instead of cutting.
- Return control by signal, not by time counted in another script.

## Check

- Watched in full and skipped at 3 different moments: the final state is the same.
- Pausing the game pauses the scene, or not, as decided.
- Nothing stays locked: input, camera, music, interface.
- It works if the player arrives from an unexpected side.

## Pitfalls

- **Editing the asset changes all its uses.** The binding belongs to the scene; the tracks are shared.
- **The character returns to the old pose** at the end: see the clip's extrapolation and the Wrap Mode.
- **Skipped signals:** jumping in time may not fire signals. Apply the final state by code when skipping.
- **A Timeline in Game Time stops with the game's time.** To play while paused, use Unscaled Game Time.

## Code skills to combine

`unity-csharp-scripting`, `unity-animation`, `dialogue-systems`.
