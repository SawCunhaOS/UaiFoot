---
name: gd-story-bible
description: "Writes the detailed sheets of a game's characters and world in one file"
# full-description: Writes the detailed sheets of a game's characters and world in one file, with past, relationships, look, voice, places, rules, what never happens and who knows what and when. Use when the user asks for character sheets, backstory, lore, worldbuilding, a story bible, relationships, a timeline, or notices the story contradicting itself. Not for the plot (gd-story), the scenes (gd-scene-script) or drawing the characters (art-direction-2d).
---

# Characters and world

**Single goal:** one place with what is true in this world, so that writer, artist and AI do not invent different versions.

**Team:** one `game-writer` per main character, at the same time, all with the same `story.md`. `game-story-editor` looks for contradictions between them. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do only what was asked.

**Before:** synopsis and scene table approved (`gd-story`). A sheet written earlier describes a character the story may not need.

## How much

A sheet exists because a scene, a drawing or a mechanic needs it. Players skip lore: studios as large as Riot and Bungie cut texts kept outside the game because few people read them.

| Who | Sheet | Size |
|---|---|---|
| Player, opponent and whoever changes | Full | 250 to 500 words |
| Speaks in 1 or 2 scenes | Short | 50 to 100 words |
| Never speaks | A line in the place where they are | |
| Place with a scene | One table row, plus 2 to 4 lines if it changes | |

Small game: 5 to 10 pages for everything.

## Full sheet

Under `## Name`, short paragraphs, each with its label:

- **Past:** only what explains how they act today. One concrete event beats ten years of biography.
- **Wants, needs, flaw:** they are in `story.md`. Do not copy them: write **how each appears** in behavior.
- **Relationships:** with each other main character, what they think and what they hide.
- **Voice:** rhythm, words they use and avoid, what they do when cornered, three example lines.
- **Look:** silhouette in one sentence, three colors, one object always with them, how they move. It is what the artist needs.
- **Expressions and poses the scenes require.** Take them from the scenes, not from imagination.
- **Never does, never says.**

Short sheet: function in the game, one trait, one example line, how to recognize them from afar.

## World

- **Rules:** what is possible, what it costs, where the player sees it. A rule without cost solves any scene and kills the tension.
- **What never happens here.** Television bibles have this list, and it decides more than pages of history. Example: nobody ever tells the king he lost.
- **Tone:** two works it resembles and one it does not.
- **Before the story:** a timeline with only the events that a scene reveals.
- **Glossary:** names that are spelled one way only, and whether they are translated.

## Who knows what

Half of plot holes are someone acting on something not yet discovered. List the facts that matter, up to 12, and who knows them from the start. Each scene then says who learns and who uses (`gd-scene-script`), and the script compares:

```bash
uv run ../gd-story/scripts/book.py check --root .
```

`Player` is also someone who learns. A fact that never reaches the player is either useless or missing a scene.

## Output: `docs/design/story/bible.md`

Story divided by episode: here, only what appears in more than one. A place, fact or character of a single episode goes in its `episode.md` (`../gd-story/references/episodes.md`).

Text in `document_output_language`. Table headers in English, because the script reads them. Names equal to those in `story.md`.

```markdown
# Characters and world

## Tomé
**Past:** ___
**Relationships:** ___
...

## Places
| Place | What for | Landmark | Mood | Changes |
|---|---|---|---|---|
| Great hall | Matches and banquets | The chair too tall for the king | Bright, too clean | Emptier each time |

## Rules
| Rule | Cost or limit | Where it is seen |
|---|---|---|

## What never happens

## Facts
| Fact | Truth | Known by | Revealed in |
|---|---|---|---|
| F1 | The king always knew they let him win | King Brás | |

## Glossary
```

`Revealed in` stays empty when the player finds out in one of the scenes already written. Fill it with the episode or place if it is only later, or with `never` if that is on purpose.

## Check

- [ ] Every sheet is used by a scene, a drawing or a mechanic
- [ ] With the names covered, the example lines still have an owner
- [ ] The artist can draw without asking
- [ ] `book.py check` finds nobody knowing too early

## Pitfalls

- **The world before the person.** Kingdoms and wars do not make anyone care.
- **Explaining the mystery in the sheet and forgetting it in the game.** Mark which scene shows it.
- **Two copies.** The character table lives in `story.md`, and the sheet only here.
- **Stale sheet.** Whoever changes the scene changes the sheet in the same commit.

## Next

`gd-scene-script` for each scene, `art-direction-2d` with the look, `gd-dialogue` with the voice.

Sources in `references/research.md`.
