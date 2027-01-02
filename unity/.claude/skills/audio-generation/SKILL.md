---
name: audio-generation
description: "Uses AI generators for game sound effects, music and temporary voices only after"
# full-description: Uses AI generators for game sound effects, music and temporary voices only after the user decides so, choosing among ArtCraft, ElevenLabs, Suno and open models that run on the computer, with license by plan, cost, prompts, treatment, record of origin and store declaration. Use when the user asks to generate a sound, music or voice with AI, mentions ElevenLabs, Suno, Stable Audio, ACE-Step or the ArtCraft generator, an audio generation skill or MCP, or asks whether AI audio can go in a game that is sold. Not for making sound without AI (audio-tools) or deciding which sounds the game needs (audio-direction).
---

# Sound made by an AI generator

**Single goal:** if AI is going to be used, that it is by choice, with a license that allows selling the game, and with everything recorded.

**Team:** `game-researcher` opens the terms of the day. `game-artist` generates and treats. A person listens and chooses. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

This is not legal advice. Terms and prices change several times a year: `references/sources.md` says what was read and when. **Open the official page before paying or publishing.**

## 1. The user decides, once

Read `audio.generative` in the configuration:

| Value | Do |
|---|---|
| `no` | Do not generate. Go to `audio-tools` or a library |
| `ask` | Put the decision to the user, with the table below, and record it in `config.toml` and in `docs/decisions.md` |
| `effects` | Only effects and ambience. Music and voice come from people |
| `yes` | Go ahead within what was decided |

With `effects` or `yes`, running the installer again brings the ElevenLabs skills.

What they need to know, in a few lines:

- **It costs:** money, credits or a computer with a good card.
- **The store asks.** On Steam, sound generated in development is declared in the content survey. Some players avoid games with AI (our reading, without a number).
- **It may not be yours.** The plan gives permission to use; in the United States, what a machine made alone has no copyright. Somebody else could use an equal theme.
- **It can be partial.** A path that many accept better: AI only for temporary sounds, or for effects, with music and voice from people. Offer it: it is the value `effects`.

**Never:** imitate a living artist, singer or voice actor, a known song or a character; clone a voice without a written contract with its owner.

## 2. Which one

| Generator | Serves | To sell the game | How the agent uses it |
|---|---|---|---|
| **ElevenLabs** | Effects, loops of ambience, temporary voice, music | A paid plan. Music has its own terms: a limit of revenue for "indie game", plans for one person or by size of company, and no streaming of the soundtrack on the cheapest one | Its official skills, `elevenlabs-sound-effects`, `elevenlabs-music` and `elevenlabs-text-to-speech`. It has the clearest terms for games |
| **Stable Audio 3** (open weights) | Effects and instrumental music, on the computer | Community license: free under US$ 1 million of yearly revenue, within its acceptable use policy | Python, or a local program |
| **ACE-Step 1.5** (open weights) | Whole music, on the computer | MIT by its page. Open the LICENSE of the version | The same |
| **Suno** | Whole songs | Paid plan, **and only what was downloaded through Suno within the plan's allowance** | By hand, on its site |
| **ArtCraft, main application** | Suno and Seed Audio, with ArtCraft credits | **Not confirmed:** its terms for this use were not found, and Suno requires download through an approved channel. Ask support before using it in the final game | In the window, and export the file. MCP below |

**Installing a model** (Python packages, several GB) needs the user's yes too.

**ArtCraft by MCP.** The generator's server (`artcraft-mcp`) is **from the community, and not from ArtCraft**. Its own test report, of November 2026, says that generating audio charged 3 credits and did not finish in two attempts. It uses the session of the ArtCraft open on the computer, and brings a ready-made program for Windows. So: do not install it by yourself. If the user wants it, they read the code, build it, and start with one cheap test. The **free programs** SoundCraft and LoopCraft have official MCP servers: `audio-tools`.

The key of any service goes in an environment variable, put there by the user. Never in the chat, in a file of the project or in git. **The ElevenLabs skills tell you to run `npx ... onboard init` when the key is missing: do not.** Stop, and ask the user to set `ELEVENLABS_API_KEY` outside the project.

## 3. Generate

1. Only what is in `sounds.csv`, with `says` filled in. One group at a time.
2. **Before the first paid call, and before each batch,** say how many calls and how much, and wait for the yes. Four versions are four calls.
3. The request, in English: **object, action, material, place, distance, duration**, and what it must not have. "Steel tow cable under tension creaking, close, dry, outdoors, no music, no voice, 1.5 seconds."
   - From the identity in `audio.md`, always the same words of material and place: it is what makes one sound look like the other.
   - Music: instruments, tempo, key, energy, "instrumental", "loop". Never the name of an artist or a song.
4. Ask for 4 versions. One layer at a time is better than the whole sound: body, character, grit.
5. **Loop:** use the generator's own option, and check with `measure --loop`.
6. Layers of music that match are rare: generate one track and separate it, or compose in LoopCraft.
7. Lossless format if the plan has it. In `measure`, MP3 for a loop is a defect.

## 4. Treat

Generated sound comes with echo, noise at the end and a late start. Cut, equalize and put it beside the others: `audio-tools`. Mixing it with a recording of your own improves it, and it stays `origin: generated`.

## 5. Record

In `sounds.csv`: `origin: generated`, `tool: "ElevenLabs SFX v3, Starter plan, 2026-12-30"`, `license` with the name of the terms, `note` with the request. Keep in `docs/design/audio/` the PDF of the terms of the day and the proof of the plan.

```bash
uv run ../audio-direction/scripts/audio.py check --root GAME_FOLDER      # refuses it without the tool, or without a decision
uv run ../audio-direction/scripts/audio.py credits --root GAME_FOLDER    # what to declare, temporary ones included
```

## Check

- [ ] The decision is written, and by whom
- [ ] The plan was paid **when the sound was made**
- [ ] Nothing recalls an artist, a song or a known voice. A person listened to it looking for that
- [ ] It does not sound like another game beside the rest
- [ ] Declaration ready for `game-release`

## Pitfalls

- **Free plan "just to test"** that ends up in the final game. Mark it as `temp`: `credits` lists it apart, and it also counts in a demo.
- **Fifty sounds in a night**, and none chosen by listening.
- **AI voice of a character that a person would record.** For the test, yes. For the final one, talk to the user again.

## Next

`audio-tools` to treat, `audio-direction` to approve, `store-steam` to declare.
