---
name: gd-dialogue
description: "Writes and reviews the lines of a game, from voice sheets to dialogue"
# full-description: Writes and reviews the lines of a game, from voice sheets to dialogue, barks and subtitles, in one table with fixed ids that a script checks and exports to Unity and Unreal, ready to translate and record. Use when the user mentions dialogue, lines, barks, subtitles, script for voice acting, characters who all talk alike, stiff text, translation or localization of the story. Not for the plot (gd-story), the logic of branching dialogue in code (partner dialogue-systems) or interface text.
---

# Lines

**Single goal:** few lines, each with its owner, in a table that the game, the translator and the actor can use.

**Team:** one `game-writer` per scene drafts, at the same time. `game-story-editor` reads. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do only what was asked.

**Before:** the scene table approved in `docs/design/story/story.md` (`gd-story`) and read (`gd-validate-story`). Lines come last: a scene that changes throws them away.

## 1. Voice of each character

Four lines per character, agreed with the user on **one** short conversation before writing the rest. They go in the character sheet of `bible.md` (`gd-story-bible`), or in `story.md`, under a "Voices" section, if there is no sheet:

- sentence length and rhythm; words they always use and never use
- what they do when cornered: joke, order, silence, ask back
- what they hide, which the player notices by what they avoid
- one example line

No accent written letter by letter and no stereotype. Region appears in the choice and order of words.

**Test:** cover the names. Whoever reads must know who is speaking. If two get mixed up, change one.

## 2. Write

- **Each line does something:** asks, denies, provokes, hides. A line that only informs becomes scenery or action.
- **Nobody says what they feel outright.** They talk about the cup, not about the divorce.
- **Nobody explains what both know.**
- Enter late and leave early: cut the first and last line and see if it is missed.
- With a scene script (`gd-scene-script`), follow its moments and write the ids in the `Lines` column.
- One idea per balloon. Up to 3 balloons in a row before the player does something.
- **During action, nothing essential.** The player is busy. Up to about 10 words.
- **Barks** (short repeated lines): at least 3 variations for the frequent ones, each telling something useful to the player.
- Always a button to advance and to skip.
- Write in the game's language, not this skill's.

**Signs of AI text, to cut:** everyone polite and complete; a metaphor per line; three adjectives in a row; "it is not X, it is Y"; the scene ending with a moral; names such as Elias, Elara and Mara.

Read aloud. The user reading one conversation aloud finds more than ten reviews.

**Who checks is not who wrote.** One `game-writer` per scene, then `game-story-editor` reads all of them in order, as a player who knows nothing. Record it with `../game-maestro/scripts/work.py add`.

## 3. The table: `docs/design/story/lines.csv`

Story divided by episode: one table in each, `episodes/E1/lines.csv`, with ids like `E1_S3_KING_010` and scene `E1-S3`. `lines.py` joins all of them.

One line per balloon. Headers in English, in this order:

| Column | Holds |
|---|---|
| `id` | `S3_KING_010`: scene, one word for who (always the same one) and number, from 10 to 10 per scene. **Never changes and is never reused** |
| `scene` | `S3`, the one in `story.md`, or `BARK` |
| `speaker` | The name in the character table |
| `text` | The line. Variables as `{name}` |
| `context` | To whom, situation, tone. The translator and the actor see only this |
| `max` | Maximum characters, if there is a limit on screen. Empty: 80. In action, about 60 |
| `status` | `draft`, `approved`, `recorded` |

The id ties the text to translation and audio. Changed the text? Same id. Another line in that place? New id.

```bash
uv run scripts/lines.py check --root .                          # repeated or lost id, too long, no context, unknown speaker
uv run scripts/lines.py stats --root .                          # lines and words per character and scene
uv run scripts/lines.py export unity --lang "Portuguese (Brazil)(pt-BR)" --root . --output Localization/lines.csv
uv run scripts/lines.py export unreal --root . --output Content/Localization/ST_Lines.csv
```

`check` compares with the last commit: it says which texts changed, so translation and audio can be redone, and accuses an id that vanished or was swapped. Importing in each engine, translation and recording: `references/production.md`.

**Few lines without branches:** the table is enough. **Many branches and variables:** use a tool such as Yarn Spinner or ink, keeping the same id and context rules (`dialogue-systems`).

## 4. Subtitles

Up to 40 characters per line and 2 lines at a time; name of who speaks; size adjustable up to 200%; background with adjustable opacity; between 5/6 of a second and 7 seconds on screen. Numbers from the Xbox guidelines and Netflix's, in `references/production.md`.

## Check

- [ ] `lines.py check` without errors
- [ ] Names covered, you can still tell who speaks
- [ ] Every line has context for someone who did not play
- [ ] Someone read it aloud
- [ ] Skipping everything, the player still knows what to do

## Pitfalls

- **Sentence built in pieces** (`"You have " + n + " towers"`): it breaks in other languages. One whole text with a variable, and a plural rule from the engine.
- **Recording before testing.** Text is cheap, studio is not. Test with text or a temporary voice. An AI voice only if the user decided so: `audio-generation`.
- **Synthetic voice of a real person.** Only with written permission.

## Next

`gd-storyboard` for the special scenes, `gd-validate-story` before recording, `game-task` to put it in the game, `game-test-rounds` to see subtitles on screen. Cutscene: `unity-editor-timeline`, `unreal-editor-sequencer`.
