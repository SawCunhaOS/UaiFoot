# Setting up the ambience in the engine

Read in the official documentation in December 2026: Unity 6.7 and Unreal 5.9. Nothing here was run inside the engines. Look at your version's page before.

## Contents
- Unity
- Unreal
- FMOD or Wwise
- The rule, in any engine

## Unity

1. **Mixer:** a group `Ambience`, with children `Bed` and `Details`. Creating groups and snapshots is done by a person, in the editor: there is no public API for it.
2. **Bed:** one *Audio Source* per loop, *Spatial Blend* 0, loop on, low priority (the number goes from 0, the most important, to 256).
3. **Single sounds, without code:** an *Audio Random Container* with the takes, *Shuffle* mode, automatic trigger by *Offset* (it counts from the end of the sound) with random time, and random volume and pitch. One per kind of sound.
4. **Around the camera:** a small script that, before each play, moves the source to a random point near the listener.
5. **Fixed sources:** *Spatial Blend* 1, mono, *Custom* or linear falloff. With the logarithmic one, *Max Distance* does not silence. *Audio Low Pass Filter* on the same object takes the treble away with distance.
6. **States:** one snapshot per mood (calm, before the wave, combat, indoors), with a slow transition.
7. **Echo of a place:** *Reverb Zone* applies to everything **the listener** hears inside it, and not to the room of the sound. Leave the interface out with *Bypass Reverb Zones*.
8. **Listener:** only one in the scene. For a top-down camera, on an empty object on the ground.

A source beyond its maximum distance goes on counting, with volume 0. Turn off what is far away.

## Unreal

**Soundscape** and **Audio Gameplay Volumes** do this work ready-made, and the documentation of 5.9 still marks both as **Beta**, with a warning about shipping them. Have the simple way as a fallback.

- **Simple way:** beds as *Ambient Sound* or by an actor of its own, and an actor that chooses a point, waits a random time and plays. `ue-audio-system` has an example of an ambience in layers and of voice limits (*Sound Concurrency*).
- **Soundscape:** turn on the plugin, create the table of tags, a *Color* (sound, pitch, repetition, distance), a *Palette* with the condition by tag, register it in the project settings and change the state by a trigger.
- **Indoors:** *Audio Volume* with *Ambient Zones*, or Audio Gameplay Volumes. In both, the *Sound Class* needs *Apply Ambient Volumes*.
- **Distance and walls:** *Sound Attenuation* takes the treble away by distance, sends to the echo and checks for obstacles.
- **Moods:** *Audio Modulation* (plugin off by default), with buses for volume.
- **MetaSounds:** wind and rain by formula, with the intensity as a parameter.

## FMOD or Wwise

They are worth it with a person only for sound, or a lot of music and vehicles in layers. For a small game, the engine is enough. Free, read on their pages in December 2026: **FMOD**, budget under US$ 600 thousand and revenue under US$ 200 thousand a year, with its logo in the game; **Wwise**, budget up to US$ 250 thousand, one license per platform. Read again before deciding.

## The rule, in any engine

```
for each kind of single sound:
    wait = random(min, max) * factor of the state     // danger: do not play
    after the wait, if there is a free voice of the ambience:
        point = random around the listener, off the center
        play a take different from the last, with small changes of pitch and volume
        the next wait begins when it ends
```

Seconds of real time, and not of the game: at double speed, birds do not sing twice as fast. In the pause, the bed stays low, or everything stops: decide.
