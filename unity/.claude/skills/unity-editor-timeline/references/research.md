# Research: Timeline

Checked on 2026-12-28 in the documentation of Timeline package 1.8.13.

## How it works
- **Timeline asset**: tracks, clips and recorded animations, without knowing which scene objects they use.
- **Timeline instance**: the binding between tracks and objects, stored in the scene by the Playable Director.

That is why one sequence serves another character, and why deleting a track removes it everywhere.

| Track | Does |
|---|---|
| Activation | Turns an object on and off |
| Animation | Animates an object or humanoid |
| Audio | Plays sound |
| Control | Triggers a child Timeline, particles, prefab or a script with ITimeControl |
| Signal | Sends signals to the bound object's Signal Receiver |
| Playable | Custom clips made with the Playables API |
| Cinemachine | Chooses the camera of each shot |

| Update Method | Use |
|---|---|
| Game Time | Follows game time and time scale |
| Unscaled Game Time | Ignores the scale: works while paused |
| DSP | Exact sync with audio |
| Manual | Time controlled by script |

Wrap Mode: **None** plays once, **Hold** keeps the last frame, **Loop** repeats.

Extrapolation in gaps between animation clips: the default is **Hold**. Use **None** for the object to return to what the scene says.

While a Timeline plays, it decides the camera, and the Cinemachine Brain's priority is set aside.

## How it is applied
- Short sequences, with signals where the game must act.
- Child Timelines per character or object, assembled in a main one.

## What to expect
- The player regains control and keeps walking in the direction they expected.
- Changing a shot's timing requires no code change.

## Sources
- https://docs.unity3d.com/Packages/com.unity.timeline@1.8/manual/index.html
- https://docs.unity3d.com/Packages/com.unity.cinemachine@3.1/manual/setup-timeline.html
