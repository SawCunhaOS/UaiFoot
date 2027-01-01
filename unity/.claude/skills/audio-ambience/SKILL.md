---
name: audio-ambience
description: "Builds the living background sound of each place in a game, with a bed"
# full-description: Builds the living background sound of each place in a game, with a bed, details, single sounds at random intervals and fixed sources, changing with hour, weather, region, camera height and combat, and sets it up in Unity and Unreal. Use when the user mentions ambience, ambient sound, soundscape, background noise, wind, rain, night insects, birds, city or road noise, sounds of a biome, an empty or repetitive environment, reverb zones, indoor and outdoor sound, or where to put the audio listener in a top-down game. Not for music or the general sound list (audio-direction), making each file (audio-tools) or mix buses (partner audio-design).
---

# Ambience

**Single goal:** with the picture off, one knows where one is, at what time, and that something is about to happen.

**Team:** `game-researcher` checks what sounds in that place, month and hour. `game-artist` makes the files, `game-programmer` sets it up, a person listens. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

An ambience is **not one long file**. It is a system: a bed that almost nobody notices, and events that fall at random over it. A long file repeats, and the ear finds out.

## 1. The line of the place

One line before anything: **place, month, hour, weather, mood.** "Road in Minas, October, 5:30 pm, after the rain, uneasy calm."

Then 6 to 10 sounds that **exist there, in that month and at that hour**. Wrong animals are the mistake that people of the place hear at once: `references/places.md` has Brazil, with what was confirmed and what was not.

## 2. The layers

| Layer | What | File | How it plays |
|---|---|---|---|
| **Bed** | Wind, insects, distant hum. Low, without any event | Loop of 10 to 30 s, stereo. Two of different lengths hide the repetition | Always, 2D |
| **Middle** | Distant road, dogs, a machine | Loop or long takes | Every 15 to 40 s, wide |
| **Single sounds** | Bird, frog, branch, sheet metal | 5 takes of each, mono | At random, around the camera |
| **Fixed sources** | Bar radio, humming lamp, stream | Loop, mono | At the point, by distance. Destroyed, it goes silent |
| **Rare** | Church bell, distant train | 1 to 3 | Minutes apart, or by the story |
| **Weather** | Rain, thunder | Loop and single sounds | By the intensity of the weather |

- **Whatever stands out leaves the bed** and becomes a single sound. A bark at every 20 seconds gives away the loop.
- **Each kind with its own rate.** Common birds more often, large animals rarely.
- Random wait of **5 to 10 s** for the whole group of single sounds is a start used in a published game. The next wait counts from the **end** of the sound.
- Vary pitch up to 2 semitones, less for animals: too much, and it becomes another species.
- **Silence is a layer.** Leave places with only the bed.

## 3. What makes it change

| When | Do |
|---|---|
| **Hour** | Dawn, day, dusk and night, not only two. Cicadas leave, crickets enter |
| **Weather** | Rain covers the insects and quiets the birds. After it, frogs |
| **Region** | The next one enters before the other leaves: 2 to 5 s together |
| **Indoors** | The outside goes down and loses the treble |
| **Danger** | **Take the animals away before the attack.** Those who listen learn that silence is a warning |
| **Combat** | Bed down, single sounds off. After it, the insects come back first |
| **Camera far away** | More wind, less detail |

Tie it to a number the game already has (hour, intensity of rain, enemies), with a slow change.

## 4. Top-down or strategy camera

The listener on a high camera hears everything at the same distance. Put it **on the ground, at the point the camera looks at**, turned like the camera. Bed in 2D, single sounds with light direction. Calculating walls between sound and listener is rarely worth it: one state, "indoors", solves most.

## 5. In the engine

Steps in Unity and Unreal, with what is in beta: `references/engine.md`.

**Budget to start:** 2 or 3 beds, 4 to 6 single sounds and up to 4 fixed sources at once, all with priority below the sounds of the game.

## 6. The files

`audio-tools`: `starters.py make wind`, `rain` and `crickets` give a bed to test the system today. Then a recording, from the user or from a library: `../audio-direction/references/libraries.md`. Each file in `sounds.csv`, with `kind: ambience`.

**Recording:** still phone or recorder, on something and not in the hand; out of the wind; WAV; level a little low; two minutes more than needed; say place, date and hour at the start. No music and no recognizable conversation.

**Closing the loop:** remove the events, and mix the end over the beginning (`starters.py loop`). Then `audio.py measure --loop`.

## Output, in `docs/design/audio/audio.md`

```markdown
### Place: (the line)
| Layer | Sound (id) | Wait or loop | Reacts to |
|---|---|---|---|
States: calm, before the wave, combat, after
```

## Check

- [ ] 10 minutes listening without playing. A sound recognized twice becomes rarer, or leaves
- [ ] A full wave: nothing of the ambience covers a warning
- [ ] Two places of the game, with the picture off: does one know which is which?
- [ ] The species exist in that place and month
- [ ] Leaving and entering a region ten times does not cut or pile up
- [ ] Sound stops when what makes it is destroyed

## Pitfalls

- **Library jungle everywhere.** The cry of the stock forest is of one Amazon bird.
- **Birds at night, cicadas all year,** rain with crickets singing loud.
- **Echo recorded in the file,** plus the echo of the engine.
- **All the places with the same wind.** Two or three different ones, and the same family.

## Next

`audio-direction` for the list and music, `audio-design` to mix, `game-task` to set it up, `game-test-rounds` to test. Sources: `references/sources.md`.
