---
name: audio-tools
description: "Makes, edits and measures game sounds and music with free programs"
# full-description: Makes, edits and measures game sounds and music with free programs, without generative AI, using the SoundCraft and LoopCraft apps from ArtCraft by command line and MCP, plus ffmpeg, Audacity and a phone recorder. Use when the user wants to create or edit a sound effect, clean a recording, compose or loop a track, build engine, wind, rain, impact or radio sounds, split music into layers, make variations, connect ArtCraft's sound programs to the agent, or asks which audio program to use. Not for choosing which sounds the game needs (audio-direction), AI generators (audio-generation), mixing inside the engine (partner audio-design) or image programs (art-tools-2d).
---

# Sound programs

**Single goal:** a finished file, measured, that repeats without a click and entered the list with its origin.

**Team:** one `game-artist` per group of sounds. `game-tester` measures, and a person listens. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

First the list: `audio-direction`. A sound without a line in `sounds.csv` does not have what to say yet. **One sound asked for directly?** Add its line with `says`, ask at most one question, and make it: the identity can wait.

You do not record. Ask the user for a recording of the thing, or make a synthesized draft and say that it is one.

## Which program

| To | Use | Else |
|---|---|---|
| **Record** the thing itself | Phone, close, in a room with clothes and a mattress. Ten takes of each | |
| Cut, clean, layer, equalize | **SoundCraft**, by command, MCP or window | Audacity, in the window |
| **Make an effect** from zero | **LoopCraft**: drum, FM, noise and plucked string synths | |
| **Compose**, with layers and loop | **LoopCraft** | LMMS, or a person |
| Convert, trim many files at once | `ffmpeg` | |
| Measure and compare | `audio.py measure`, of `audio-direction` | |

**SoundCraft and LoopCraft** are open (MIT or Apache-2.0), run on Windows, macOS and Linux and do not use generative AI. They are **not the ArtCraft main application**, which generates by AI (`audio-generation`). LoopCraft calls itself early alpha and SoundCraft, pre-alpha: keep the WAV files, not only the project. Installing, MCP, commands that were tested and recipes: `references/crafts.md`. Read it before the first use.

## Making an effect

1. **Decompose.** Almost every good effect has three layers: **body** (low, weight), **character** (what it is: metal, wood, engine) and **grit** (noise, very short, at the start). Write what each will be.
2. **Origin of each layer:** a recording from home first. A spring, a sheet pan and a zipper become half of a game. Synth for what does not exist.
3. **Start from** something ready, and change it: `assets/strain.jsonl` for what grows, or

   ```bash
   uv run scripts/starters.py list                       # wind, rain, crickets, explosion, metal, wood, glass, interface
   uv run scripts/starters.py make metal_hit --to GAME_FOLDER/audio/starters --loopcraft /path/loopcraft-cli
   uv run scripts/starters.py engine --rpm 850 --load 0 --to GAME_FOLDER/audio/starters
   uv run scripts/starters.py radio voice.wav radio.wav --dirt 0.5
   ```

   The script writes the `.jsonl`, to be changed, and the finished WAV. Each one says its limit.
   **How each kind is built** (vehicles, cables, shots, debris, machines, interface, radio): `references/effects.md`, only the category you need.
4. **Blow, shot, click:** the peak within the first 10 to 20 ms, without silence before it.
   **What grows** (cable, door, engine): it starts low, but at once, and pitch, speed and grit rise with the force. If the game decides how long it lasts, deliver three files: start, loop and release.
5. **Variations:** change the pitch by 1 or 2 semitones, the character layer or the take, and not only the volume. The number the user asked for wins. Without one, 4 for what repeats a lot.
6. **Small speaker:** a low sound disappears on a phone or laptop. Add something between 200 Hz and 2 kHz.
7. Measure, look at the sheet, correct, and only then play it in the game among the others.

## Music with layers

1. From `audio-direction`: which number of the game commands, and how many layers. Three are enough: calm, tension, danger.
2. **All with the same length, tempo and key,** starting together. The engine raises and lowers volumes, and never starts one later.
3. Each layer must work **on top of** the previous one, and the first must work alone for 20 minutes.
4. Start from `assets/layers.jsonl`, and export with `--stems` and `--tail wrap`, which puts the echo of the end into the beginning.
5. Leave space for the effects: with everything on, the peak at -6 dB or less.
6. Making them start together and changing volumes in the engine: `audio-direction`, "Technology".

You can write notes, but you do not hear them. A melody made this way is a **draft** for the user or a composer to judge. Say so.

## Before delivering

```bash
uv run ../audio-direction/scripts/audio.py measure "Assets/Audio/hit_*.wav" --sheet .skills-jogo/evidence/hits.png --root GAME_FOLDER
uv run ../audio-direction/scripts/audio.py measure "Assets/Audio/Music/wave_*.wav" --loop --sheet .skills-jogo/evidence/layers.png --root GAME_FOLDER
```

The files and the sheet start from `GAME_FOLDER`, the full path of the game.

- **WAV, 48 kHz, 24 or 16 bits.** Mono for what has a place in the world, stereo for music and ambience. The engine compresses. Never MP3 for something that repeats.
- Name with the id of the list and the number: `tow_cable_01.wav`.
- Originals and projects in `audio/`, outside the game's folder, in Git LFS. Recordings too.
- Update the line: `files`, `origin: made`, `license: own`, `tool`, `state: ready`. `approved` only after a person listens.

## Pitfalls

- **Normalizing everything to the same peak.** Loudness is what counts, and importance decides who is louder.
- **Too much echo in the file.** The place of the game gives the echo.
- **A free sample inside a preset or pack** without reading its license. LoopCraft's own instruments are synthesized.
- **Overwriting the original.** Always export to another name.

## Next

`game-task` to put it in the game, `optimize-audio` and `route-audio-to-mixer-groups` (inside `using-unity`) or `ue-audio-system`, and `audio-design` for the mix.
