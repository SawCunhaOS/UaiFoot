---
name: gd-validate-story
description: "Validates a game story before it becomes art, voice and code"
# full-description: Validates a game story before it becomes art, voice and code, in four layers, namely a script check, a cold reading with coverage and verdict, a retell test with people and a decision to keep, revise or cut. Use when the user asks whether the story is good, works, is clear or has clichés, wants a critique, script coverage, beta readers, or to test the story with players. Not for a dedicated hunt for contradictions (gd-plot-holes), creating it (gd-story), testing fun or controls (gd-playtest) or validating the idea of the game (gd-validate-idea).
---

# Validating the story

**Single goal:** find what does not work in the story while fixing it still costs only text.

**Team:** `game-story-editor` reads, without having written. You coordinate and talk to the user. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do only what was asked.

**What each layer can answer.** Do not use one in place of another:

| Layer | Answers | Cannot answer |
|---|---|---|
| 1. Script | Is something missing, contradictory or unpaid? | Is it good? |
| 2. Cold reading by AI | Is it clear, coherent, original in relation to the brief? | Will people feel it? |
| 3. People | Did they understand, care, want to go on? | What to write instead |
| 4. Decision | Keep, revise or cut | |

An AI's opinion on literary quality did not match that of experts when it was measured. So layer 2 finds defects and **never approves a story by itself**.

## When

| Moment | Material | Layers |
|---|---|---|
| Synopsis ready | One page | 2, then 3 with a few people |
| Scene table ready, before the lines | `story.md` | 1, 2 and 3 |
| Complete scripts, before gray blocks | `scenes/` and `storybook.html` | 1 and 2 |
| Gray-box levels with temporary lines | Playable build | 3 |
| Before recording voice or translating | `lines.csv` and the build | 1, 2 and 3 |

## 1. Script

```bash
uv run ../gd-story/scripts/story.py check --root .
uv run ../gd-dialogue/scripts/lines.py check --root .     # when there are lines
uv run ../gd-story/scripts/book.py check --root .         # when there are scene scripts or storyboards
```

Fix what it finds before spending anyone's reading.

For contradictions, who knows what and "why did nobody just...", `gd-plot-holes`, before the cold reading: this layer reads for the whole, and lets holes through.

## 2. Cold reading

1. Call `game-story-editor` with the path of the story. **Do not explain it, defend it or tell the theme.** For something large, call two, apart, and compare: even professional readers rarely give the same grade. **Long story: 2 or 3 scenes per reader, and one more for the whole.** In long texts AI misses many contradictions, so "found nothing" proves nothing.
2. It returns the retelling, the verdict and the problems, with the criteria of `references/coverage.md`.
3. Read the retelling first. Where it differs from what was meant is the problem, even if the text "says it".
4. Fix in this order: **structure, scene, line, spelling.** Polishing a line of a scene that will be cut is waste.
5. At most 3 rounds. After that, it is the premise: back to `gd-story`, step 2.

Tell the user the verdict and the three main problems, without softening. They decide what to change.

## 3. People

The AI prepares and organizes. **Only people answer.** Never simulate readers and never invent results.

1. **Who:** 5 who fit the audience and did not follow the project. Friends help find confusion, not quality.
2. **With what:** the synopsis read aloud, the scenes on cards or a gray-box build. Without art: people forgive less when it looks finished.
3. **First question, always: "tell me the story you just played".** Without help. Valve did this at the end of every Portal test.
4. Then the others in `references/coverage.md`, neutral. Not "did you like the king?", but "what does the king want?".
5. Note the minute when someone skipped, looked away or got it wrong.

| Result, out of 5 | Means | Do |
|---|---|---|
| 4 or 5 tell who wants what and why it ended that way | Understood | Go on |
| 2 or 3 | The information is there and does not arrive | Repeat it by another channel (place, action, line) |
| 0 or 1 | It is not in the game | Rewrite the scene |
| They tell it right and do not care | Clear, but without weight | Go back to the character: want, price, choice |

These cuts are this set's starting point, not a market rule. With 5 people, write "3 of 5", never a percentage. The session follows `gd-playtest`.

## 4. Decision

- **Keep:** no serious problem in layer 2 and 4 of 5 understood.
- **Revise:** the same place fails twice, with different people. One place at a time, and test again with new people.
- **Cut:** nobody misses the scene or character in the retelling. Cutting is the cheapest improvement there is.

The user can keep something everyone criticized. Record it as a choice, with the reason.

## Output: `docs/design/story/validation.md`

```markdown
# Story validation
Version read: / Date: / Moment:
## Script
Errors: / Warnings accepted and why:
## Cold reading
Verdict: / Retelling: / Problems: | Where | What happens | Causes | Fix or keep |
## People
| Who (no names) | Material | Told right? | Where they got lost | Would go on? |
## Decision
Keep / revise / cut: / Changes: / Test again with:
```

## Check

- [ ] Whoever read did not write, and read before hearing the explanation
- [ ] Every problem has a scene or line
- [ ] At least one person outside the project told the story back
- [ ] The decision is written, with the reason

## Pitfalls

- **Asking whether they liked it.** People are kind. Ask what happened.
- **Accepting the solution along with the complaint.** They are right about where it hurts and often wrong about how to repair it.
- **Explaining the story to whoever did not understand.** The player will not have you beside them.

## Next

Passed on paper: `gd-story-bible` and `gd-scene-script` detail it. With flaws: `gd-story` for structure, `gd-scene-script` for a scene, `gd-dialogue` for lines, `gd-playtest` for the session. What overturns a decision becomes `game-change`.

Sources in `references/research.md`.
