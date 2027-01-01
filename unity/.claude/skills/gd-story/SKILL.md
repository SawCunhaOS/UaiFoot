---
name: gd-story
description: Builds a game's story step by step with the user, the way film, TV and game teams do, from several options to a chosen idea, synopsis, characters and a scene table that a script checks. Use when the user mentions creating a story, plot, character, villain, script, campaign, side quest, twist or ending, or having the mechanic but not the story. Not for judging a finished story (gd-validate-story), writing the final lines (gd-dialogue) or tying a story to choices and environment (gd-narrative).
---

# Building the story

**Single goal:** a story the user chose and approved, split into scenes that happen while playing.

**Team:** research goes to `game-researcher`. Options and drafts go to `game-writer`, several at once, each alone. Reading goes to `game-story-editor`. The choice stays with the user. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do only what was asked.

**Order.** From cheap to expensive, as in professional development. Do not open a step before the previous one is approved:

| Step | Size | Who decides |
|---|---|---|
| 1. Brief | 5 lines | User |
| 2. Options | One sentence and a paragraph each | User chooses |
| 3. Synopsis, with the ending | One page | User approves |
| 4. Characters and structure | One table | |
| 5. Scenes | One line each | User approves |
| 6. Reading of the summary | `gd-validate-story` | |
| 7. Characters and world in detail | `gd-story-bible` | |
| 8. Complete script of each scene | `gd-scene-script` | User approves the plot |
| 9. Lines | `gd-dialogue` | |
| 10. Drawing the special scenes | `gd-storyboard` | User watches |

"You decide" covers all the approvals, up to the lines: choose, write down the reason and go on. Before the lines, show the sentence, the ending and the scenes once.

## Save at each step

Everything goes in `docs/design/story/`, one subject per file and one file per scene, so that whoever works on scene 6 opens only scene 6. **Write as soon as a step is approved,** not at the end: the conversation may stop, and the next one continues from there: `project.py status` looks at which files exist and says the step that is missing. When nothing else will be written, put `Step: done` at the top of `story.md`.

| Step | File | Who writes the text |
|---|---|---|
| 1 to 5 | `story.md`: brief, options refused, synopsis, characters, scenes, promises | Coordinator, from the writers' versions |
| 6 | `validation.md` | `game-story-editor` reports, coordinator saves |
| 7 | `bible.md`, one section per character | One writer per main character |
| 8 | `scenes/S1.md`, `scenes/S2.md`... | One writer per scene |
| 9 | `lines.csv`, one row per line, filtered by scene | One writer per scene |
| 10 | `storyboards/S6.md`, only the special ones | One writer per storyboard |
| Any | `storybook.html`, generated for people | `book.py build` |

**More than 10 scenes, or a story in parts** (states, chapters, side quests): one folder per episode, before writing the scripts. `story.md` keeps the campaign, and each episode has its own `episode.md`, `scenes/`, `storyboards/` and `lines.csv`, so that whoever writes one does not pay for the others. It also holds stories in which the player chooses the order. How: `references/episodes.md`.

Writers **return** text and the coordinator saves it, so two of them never write to the same file. Do not leave partial files behind. A sheet file over 200 lines: keep in it what is used, and cut the rest before splitting.

## 1. Brief

Read `concept.md` and `loop.md`: what the player does every minute is the story's language. Ask at most three things, all at once:

- What do you already have in your head: a scene, a character, an ending, a feeling?
- What must not be in it?
- How long is the game, and how many people will write, draw and translate?

**Ask before proposing.** Whoever sees an AI idea first drifts toward it, and texts end up alike. What the user brings is a fixed point. A real era, place or people: research with sources before inventing.

How much fits, as a starting point:

| Game | Story | Speaking characters | Words the player reads |
|---|---|---|---|
| Up to 30 min, or little text (tower defense, puzzle, arcade) | One situation and one turn | 1 to 2 | up to 300 |
| 30 min to 3 h | One story | 3 to 5 | 1,500 to 3,000 |
| 3 to 8 h | One story with smaller ones | 5 to 8 | 6,000 to 12,000 |
| Campaign, over 8 h | Main story, 1 or 2 secondary ones and side quests | Count them in `gd-scope` | Measure one finished hour first |

## 2. Options

1. Call **3 or 4 `game-writer`, in the same message**, with the same brief and a different constraint for each: another structure (`references/structures.md`), another side (told by whom loses), another tone, an ending that costs something. Working alone first and comparing later gives more and better ideas than building together from the start.
2. Compare. Two alike? Ask for another in place of the weaker one.
3. Show the user 3 to 5, in one table: the sentence, what the player does, what sets it apart, the risk. Recommend one and say why.
4. The user picks, mixes or refuses. Refusing everything is normal: big studios throw away most of their pitches. Ask what bothered them and do another round.

The sentence: *[Who], who [flaw], must [concrete goal] before [loss], but [obstacle].*

**Without subagents:** write the options yourself, one at a time and each with its constraint, and only reread the earlier ones at the end.

To know whether the premise is worth it before writing more, `gd-validate-idea`.

## 3. Synopsis

One page (up to 500 words), the whole story, **with the ending**. Decide the last image first and work back. Then the test: between each paragraph, is the link "therefore" or "but"? If it is "and then", the events are only in a row.

- **Theme as a question**, without a ready answer: "is it right to lie to protect someone?".
- **The price.** Say what is lost to get the goal.
- **The setbacks are not at the beginning.** AI tends to put the crisis too early, avoid tension and end happily. Check the three.

## 4. Characters and structure

- Names by `gd-naming`: `../gd-naming/scripts/names.py cast` accuses the ones that get confused.
- The protagonist is who the player controls. If another character is the one who changes, say so, and let the player cause that change.
- The protagonist **wants** something outside, **needs** to understand something, and has a **flaw** that keeps them from seeing it.
- The opponent has a point. If they cannot be defended in one sentence, there is work left. Their answer to the theme's question is the opposite one.
- Each character has a function in the game. No function: join two or cut.

Choose the structure for the length and kind of game in `references/structures.md`. It is a lens to find what is missing, not a form to fill in.

## 5. Scenes

Each scene happens **while playing** whenever possible. A scene that is only read is a candidate for cutting.

Write the tables below. How to build a scene, plant and pay, and hide a twist: `references/craft.md`. Then:

```bash
uv run scripts/story.py check --root .       # joins story.md and every episode
```

It finds: a scene where nothing changes, "and then" links, a character without a scene, a setup nobody pays, a payoff before the setup, and a twist with fewer than three clues.

## Output: `docs/design/story/story.md`

Text, titles and labels in `document_output_language`, one label per line. Table headers, kinds and links stay in English, because the script reads them.

```markdown
# Story
Step: / Brief: / Sentence: / Theme question: / Structure: / Price: / First image: / Last image: / Invented by the AI and accepted:
Chosen on: / Options refused and why:

## Synopsis

## Characters
| Character | Wants | Needs | Flaw | Voice | Role in the game | Answer to the theme |
|---|---|---|---|---|---|---|
| Tomé | Win the king's favor | Stop lying | Afraid of being useless | Short, always agrees | Player | Lying is care |
| King Brás | Be the best | Lose once | Never heard no | Long, talks about himself | Opponent | Truth is insult |

## Scenes
| Scene | Level | Who | Wants | Obstacle | Before | After | Link | Promises |
|---|---|---|---|---|---|---|---|---|
| S1 | 1 | Tomé | Lose at chess | The king notices | Ignored | Favorite | start | P1 |
| S2 | 2 | Tomé | Lose at archery | The rival also loses | Safe | Watched | but | P1 |
| S3 | 3 | King Brás | A real match | Tomé is afraid | Proud | Suspicious | therefore | P1 |
| S4 | 4 | Tomé | Keep his head | The king already knew | Liar | Honest | but | P1 |

## Promises
| Promise | Kind | What | Planted | Paid |
|---|---|---|---|---|
| P1 | twist | The king always knew | S1, S2, S3 | S4 |
```

- **The player chooses the path?** Add the column `From`: `references/episodes.md`, "When the player chooses".
- **Link** with the previous scene: `start`, `therefore`, `but` or `meanwhile` (another storyline).
- **Kind:** `setup`, `question` or `twist`.
- **What changes a scene** is a value: safe to hunted, together to alone. It goes up or down. Three in a row in the same direction get monotonous.
- **Planted** lists the scenes with each clue; say in **What** how each appears (seen, heard, done) if it is not obvious. **Paid** accepts more than one scene.

The scene becomes work through `game-milestones`: one task per scene or per level, with "what is understood" as an acceptance criterion.

**The whole in one page.** `scripts/book.py build` joins story, sheets, scenes, lines and storyboards in `docs/design/story/storybook.html`, and `check` accuses what contradicts. `overview` lists one scene per line, with tension and minutes.

How far to go: a game with little text stops at step 6 and writes the lines. Steps 7, 8 and 10 are for a story that is told in scenes.

## Side quests

Ask `game-writer` for many pitches of up to four sentences and keep the few that answer the theme from another angle. If only "fetch and bring back" remains after removing the names, refuse it.

## Pitfalls

- **Starting with the map and the family tree.** Start with a person who has a problem.
- **Saving the best for the sequel.** Put it in this game.
- **Humor pasted on.** The joke comes from the game's rule, with someone who takes an absurd thing seriously.
- **The first idea of the AI.** It is the one everybody else got. That is why there are options.

## Next

`gd-validate-story`, and `gd-plot-holes` when the scenes are ready and after any change in them. Then `gd-story-bible`, `gd-scene-script`, `gd-dialogue` and `gd-storyboard`. Choices, endings and environment: `gd-narrative`. Levels: `gd-levels-2d`, `gd-level-design`. Partner: `visual-novel`.

Sources and how strong each one is: `references/research.md`.
