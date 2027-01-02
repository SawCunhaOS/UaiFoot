---
name: audio-direction
description: "Decides how a game sounds, with sound identity, a list of sounds by importance"
# full-description: Decides how a game sounds, with sound identity, a list of sounds by importance, music that follows the game, silence, voice, where to get or commission each piece, licenses and contracts, and tests with the running game. Use when the user mentions sound, music, soundtrack, ambience, voice acting, a composer, a sound library, which sounds the game needs, a repetitive or tiring sound, the sounds of the story's scenes, or not hearing what matters. Not for the background sound of a place (audio-ambience), making or editing the files (audio-tools), AI generators (audio-generation), mixing, buses and code (partner audio-design), import settings (optimize-audio, inside using-unity), Unreal code (partner ue-audio-system) or writing the lines (gd-dialogue).
---

# Sound and music direction

**Single goal:** with the eyes closed, one knows which game it is and what is happening.

**Team:** `game-researcher` for references and licenses. `game-artist` makes the sounds, `game-programmer` puts them in the game, `game-tester` measures. **No agent hears:** whether it is good is said by a person. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

No generative AI for music, voice or effects without the user having decided so (`audio.generative` in the configuration): `audio-generation`. Without AI: `audio-tools`.

## Research before deciding

1. **How it works:** loop, `art.md` and story. What does the player need to know **without looking**?
2. **How it is applied:** play 3 games of the genre with the screen covered. What did you understand?
3. **What is expected:** device (television, headphones, a noisy bus), and who will make it, with how many hours or how much money.

## 1. Identity, in half a page

- **Materials:** three that sound in everything. "Old sheet metal, diesel, viola."
- **What it does not have:** "no electronic beep, no orchestra".
- **Real or drawn:** a recording of the thing, or an exaggerated gesture. It follows the family of the art.
- **Silence:** when, and what for. It is what gives weight to the next sound.
- **One signature sound:** the action done the most, that must be good a thousand times.

## 2. The list, by importance

The scenes already say what sounds. The script gathers them:

```bash
uv run scripts/audio.py create --root GAME_FOLDER     # docs/design/audio/sounds.csv, from the Sound and Music columns of the scenes and storyboards
uv run scripts/audio.py check --root GAME_FOLDER      # sound of a scene out of the list, license, variations, missing file, AI
```

1. **Join what is the same.** The script shows what looks alike: "cable stretching" and "cable at its limit" may be one sound with two strengths. Put both texts in `names`, separated by `;`, and delete the other row.
2. **Add what no scene says:** menu, building, resource, each type of enemy, ambience of each place.
3. Give each one a `level`, and write in `says` what it has to say to the player. **Without `says`, it does not enter.**
4. **What returns from one scene to another** is a candidate for signature. Show those to the user first.

| Level | What | Rule |
|---|---|---|
| 1. Decides | Danger, damage, lack of resource, allowed or not | Always heard. The others lower |
| 2. Answers | What the player did: place, shoot, collect, menu | On the same frame, short |
| 3. Informs | Enemy by type, state, place | Each type recognized in a second |
| 4. Lives | Ambience, distant voices, wind: `audio-ambience` | Never competes. It may disappear |
| 5. Moves | Music | Makes room for 1 and for voice |

Columns of `sounds.csv`: `kind` (effect, ambience, music, stinger, voice), `variations`, `together` (how many at the same time), `files` (path with `*`, from the root of the project), `origin` (made, library, hired, generated, engine), `author`, `license`, `url`, `tool`, `state` (idea, temp, ready, approved, out). The identity and the music plan go in `docs/design/audio/audio.md`.

- What repeats a lot needs 4 or more variations (lines of voice: `gd-dialogue`, barks), with a little change in pitch and volume.
- **Forty of the same at the same time** are noise: maximum per type, and the closest win.
- Different enemies, different rhythm and pitch, and not only another noise.
- Every important sound has a visible pair, and the reverse: `gd-accessibility`.

## 3. Music that follows

| Way | How | Good for |
|---|---|---|
| One track per place or moment | Cross-fade | Small game. Start here |
| **Layers** (vertical, *stems*) | The same music, instruments that enter with the tension | Waves, fights that rise and fall |
| **Segments** (horizontal) | Goes to another segment at the right beat | Clear phases: calm, attack, boss |
| **Stinger**, a short phrase over it | Victory, loss, discovery | Any |

**In the scenes**, the column `Music` of the beats says only what changes: `calm`, `danger enters`, `cut`, `silence`. Same names in all, because each becomes a layer or a segment. The script ignores `cut` and `silence`, and reads "danger enters" as `danger`. Plan, in `audio.md`:

```markdown
| Music | Where | Layers or segments | What commands it | Goes down in | Can it be cut by voice |
|---|---|---|---|---|---|
```

- Say which **number of the game** commands it: enemies alive, life, distance. And how long it takes to go down. **Two limits:** it enters with 1 enemy and leaves after some seconds without any, or it flickers.
- Music that plays for an hour needs little melody and pauses. The memorable theme is for the opening, victory and loss.
- Test the repetition: 20 minutes in the same phase.

## 4. Where it comes from

- **Making it:** recording with a phone and objects at home serves for much more than it seems. Free programs, some by MCP: `audio-tools`.
- **AI generator:** `audio-generation`, only if the user decided so.
- **Library:** each file with author, address, license and date, in the list. **CC0** is free. **CC BY** requires credit for each sound. **CC BY-NC does not serve a sold game.** Freesound has the three mixed: filter before listening. Site by site, and Brazilian sounds: `references/libraries.md`. Packs "without royalties" have their own license: read whether they allow a game and forbid redistributing the loose file.
- **Kit sounds are recognized.** Mix two or three.
- **Composer:** ask for one track as a paid test. In the contract, in writing: what is delivered (tracks, loops, **separate layers**), deadline and corrections, use in the game, trailer, streams and soundtrack, who can sell it, credit, and what happens in the next game. In Brazil, ECAD deals with public performance; putting music in a game is authorized by those who own it. **Known music needs both the song and the recording.** This is not legal advice.
- **Voice:** only after the text passes with people (`gd-validate-story`). Before that, temporary voice, marked. Contract with use in the game and trailer, and a word about AI.

## 5. Technology

Buses, volume, ducking, variation and loudness measurement: `audio-design`. **Layers in Unity:** one `AudioSource` per layer, same length and rate, all with `PlayScheduled` at the **same** `AudioSettings.dspTime + 0.2`. Never stop one: only change its volume. In both engines, thresholds and fades: the adaptive music guide inside the partner `audio-design`. Unity import: `optimize-audio` and `route-audio-to-mixer-groups`, inside `using-unity`. Unreal: `ue-audio-system`. FMOD and Wwise are worth it when there is someone only for sound, or complex music: read the current terms for the budget of the game. A small game lives with what the engine has.

## Check

`audio.py measure FILES --sheet sheet.png --root GAME_FOLDER` says duration, loudness, peak, silence at the start and whether the loop clicks, and draws each sound: with the drawing you compare variations and see mud and overlap. It does not replace listening.

- [ ] Screen covered: whoever plays says what attacked, from where, and whether it was hit
- [ ] Mute: the game is still understood
- [ ] Television, headphones and small speaker
- [ ] The fullest wave: is level 1 still heard?
- [ ] 20 minutes without someone wanting to turn it off
- [ ] Separate volume for music, effects and voice; mono option
- [ ] `audio.py check` passes, and `audio.py credits` gave the credits and what to declare of AI

## Pitfalls

- **Leaving it for the end.** Temporary sound in the first prototype changes what is learned from it.
- **Everything loud.** Without a floor, there is no peak.
- **Music that says what to feel** before the scene.
- **A joke voice repeated.** The third time, it is irritating: `gd-dialogue`, barks.

## Next

`audio-tools` to make, `audio-design` to mix, `game-feel` to combine with movement, `gd-dialogue` for lines. Sources: `references/sources.md`.
