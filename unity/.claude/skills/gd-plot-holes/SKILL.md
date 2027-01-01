---
name: gd-plot-holes
description: "Hunts plot holes in a game story with a sheet of facts that a script checks"
# full-description: Hunts plot holes in a game story with a sheet of facts that a script checks and narrow readings by one thread at a time, covering contradictions, who knows what, objects, time, world rules, motives, easy ways out and conflicts between story and gameplay, then defends the author, grades each hole and proposes the cheapest repair. Use when the user mentions plot holes, contradictions, "this does not make sense", "why did nobody just...", continuity, a character who knows too much, or checking the story after a change. Not for judging whether the story is good (gd-validate-story), writing it (gd-story) or defects of the program (game-fix).
---

# Plot holes

**Single goal:** a list of proven holes, from the one that breaks the story to the one nobody will notice, each with the cheapest repair.

**Team:** one `game-story-editor` per thread, several at once, none of whom wrote the story. You build the sheet of facts, join the results and talk to the user. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do only what was asked.

**Why not simply ask "is there a hole?":** measured on short stories, the best AI models did little better than chance at that question, and got worse as the text grew. What they do well is follow **one** thing and copy facts. So the reading is split into narrow questions, and the comparison is done by a script. Even then, "nothing found" is not proof.

## When

| Moment | Read |
|---|---|
| Synopsis and scene table ready | Motives, easy ways out, order |
| Scene scripts ready | All |
| Lines ready | Who knows what, names, places, tone of what was already said |
| **After any change** in a scene, rule or character | The threads that touch what changed |
| Before recording voice or translating | All, with fresh readers |

## Steps

1. **Tables first:** `uv run ../gd-story/scripts/story.py check --root GAME_FOLDER` and, if there are any, `lines.py` and `book.py`. A promise without payment shows up there, for free.
2. **Sheet of facts:** `uv run scripts/facts.py create --root GAME_FOLDER` makes `docs/design/story/facts.csv` with what the scene scripts already say. Complete it scene by scene: `references/facts.md`. In a long story, one `game-researcher` per 2 or 3 scenes copies the facts, and you join them. **Copy what is written, without correcting it:** correcting while copying hides the hole.
3. **Check the facts:**

   ```bash
   uv run scripts/facts.py check --root GAME_FOLDER
   ```

   It points out who acts on what they have not learned, what is used in a state it is not in, who appears after dying or leaving, time that goes backwards, and what changed without a reason, on any path the player may take.
4. **Read by thread.** One `game-story-editor` for each, together, with the question ready: `references/threads.md`. Choose 4 to 6 threads: the protagonist, the opponent's plan, the mystery, the most used object or rule, place and route, the gameplay, and what happens off the screen. **This is where the serious ones come from:** the script finds contradiction, and not a lack of sense.
5. **Defend the author.** For each suspicion, look in the text for what solves it. A line of dialogue may be a lie, a mystery may be open on purpose, and people make mistakes under pressure. Only what survives stays.
6. **Grade and repair:** below.
   Repairs written by you or by a writer go to another `game-story-editor`, who tries to knock them down before the user sees them.
7. **Show the user** the serious ones, with the repair recommended. They decide. What was accepted is applied through `gd-story`, `gd-scene-script` or `gd-dialogue`, and then steps 1 to 3 run again: a repair opens new holes.

## What is and is not a hole

| Kind | Example | Is it a hole? |
|---|---|---|
| **Contradiction** | She is an only child in S2 and calls her brother in S5 | Yes |
| **Impossible knowledge** | He mentions the code nobody told him | Yes |
| **Broken rule** | The radio does not reach the mountains, except in the scene that needs it | Yes |
| **Missing cause** | The bridge fell. Nobody says how, and it matters | Yes, if the player asks |
| **Easy way out** | Why not take the other road? | Yes, if the solution was visible to the character |
| **Story against game** | The scene says there is no fuel, and the player drives everywhere | Yes, and only games have it |
| **Convenience** | They meet by chance | Weak, but not a hole. Chance that **creates** trouble is accepted; chance that solves it is not |
| **Open question** | Who sent the letter? | No, if it is planted and will be paid |
| **Character error** | She chose badly, for a reason we know | No |
| **Taste** | "I would have done it another way" | No |

## Grade

| Grade | Means | Do |
|---|---|---|
| **Breaks** | The central question or the ending depends on it | Before anything else |
| **Bothers** | A whole scene does not hold, or many people will notice | Before the lines are final |
| **Detail** | Only whoever looks for it notices | Fix it if it costs one line. Otherwise, record and accept |

## Repair, from the cheapest

1. **Cut** the passage that creates the problem. It is often the best.
2. **Change one fact:** the day, the place, who says it.
3. **Plant before:** a line or an object in a previous scene. An explanation that comes **after** the question sounds like an excuse.
4. **Close the way out:** show, before, why it does not work.
5. **Use the hole:** another character notices and asks. It may be the best scene of the game.
6. **Change the cause.** It is expensive: run everything again.

Do not explain everything. One line that raises a question nobody was asking is worse than the hole.

## Output: `docs/design/story/plot-holes.md`

```markdown
# Plot holes
Version read: / Date: / Threads: / Facts: ___ in ___ scenes
| Id | Grade | Scenes | What does not hold | Proof | Repair recommended | State |
|---|---|---|---|---|---|---|
| H01 | breaks | S3, S6 | | "passage" against "passage" | | open, fixed, accepted (reason) |
## Questions for the author
## Suspicions that did not survive, and why
## Not read
```

Keep the ids: `H01`, because `F1` is a fact of `bible.md`. What was accepted stays, with the reason, so that the next reading does not raise it again.

## Check

- [ ] Every hole has two passages, or a passage and the rule it breaks
- [ ] Every one went through the defense
- [ ] Whoever read did not write
- [ ] The facts script passes, or each warning has a written reason
- [ ] After the repairs, the affected threads were read again

## Pitfalls

- **One reader looking for everything.** They find the first three and get tired of the rest.
- **Repairing with a speech.** The hole closes, and the scene dies.
- **A list of forty details** without an order. The user reads three.
- **Trusting a clean result.** Say what was read, and what was not.

## Next

`gd-validate-story` to know whether it is good, with people. `gd-scene-script` and `gd-dialogue` for the repairs. If a repair changes a rule of the game, `game-change`.

Sources in `references/research.md`.
