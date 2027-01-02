---
name: gd-playtest
description: "Plans, runs and analyzes playtests, from hypothesis to script"
# full-description: Plans, runs and analyzes playtests, from hypothesis to script, neutral questions, a record of what was seen and the decision on what to change. Use when the user mentions a playtest, testing with players, feedback, a questionnaire, whether the game is fun, game metrics or interpreting comments from people who played. Not for whether the story is understood (gd-validate-story), checking whether the game works or hunting bugs (game-test-rounds) or automated tests (code-tests-unity, code-tests-unreal).
---

# Playtest

**Single goal:** find out whether players live the planned experience and decide what to change. The game's design is the hypothesis and the playtest is the experiment.

**Team:** research goes to `game-researcher` (Haiku), one per question, at the same time. The design decision stays in the conversation with the user. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research before writing

Read the documents of the stretch to be tested and `references/research.md`. Look for:

1. **How it works:** which method answers the question (observe, think aloud, measure, ask)?
2. **How it is applied:** a script used on a similar game.
3. **What is expected:** which result would *change your mind*? Write it first. Without it, any result confirms what was already wanted.

## Plan

0. **Is it the right question?** Compare the `QUESTION` of the prototype's `BRIEF.md` with the killer question in `game.md` or `concept.md`. Then play it: can the player really do what the question is about? A prototype where scrap is collected by itself does not test whether to collect it. Write `KILLER: yes` or `KILLER: no` in the brief. With `no`, the test still serves for its own question, but the killer one needs another prototype first.

1. **One question per test**, with a prediction: "8 of 10 place the first tower within 30 s without help".
2. **Choose who.** The target audience and people who never saw the game. Friends help show where people get stuck, not whether it is good.
3. **Start with 5 people per round.** Big problems appear quickly. To compare numbers (how many pass, which version wins), 5 is too few: gather more or do not conclude.
4. **Prepare the build**, after a test round that passed (`game-test-rounds`): a defect ruins the session. With the right stretch, screen recording and a way to restart.

## Run

- Say: "we are testing the game, not you; I will not be able to help".
- **Stay silent.** Buyers will not have you beside them. If asked, return the question: "what would you try?"
- Help only if they are fully stuck, and note the minute: it is a defect.
- Note what the person **does**, with the time, separate from what you think.
- Ask afterwards, not during, because talking while playing changes how people play.

## Questions

| Avoid | Prefer |
|---|---|
| Did you like it? | What would you tell a friend about the game? |
| Is the blue tower confusing? | What does each tower do? |
| Was it hard? | Tell me about a moment when you almost gave up. |
| What feature do you want? | What did you try to do that did not work? |

## Analyze

1. List facts with counts: "4 of 5 did not see the door".
2. Look for the **cause**. Players are right about *where* it hurts and often wrong about *how* to repair it. "I want more health" may be "I did not see the hit coming".
3. Compare with the prediction: confirmed, refuted or did not answer?
4. Choose **up to 3 changes**, by severity times frequency. Changing ten things hides which one worked.
5. Test again with new people.

## Output: `docs/design/playtests/YYYY-MM-DD.md`

```markdown
# Playtest YYYY-MM-DD
Question: / Prediction: / I change my mind if:
Build: / Participants: [how many, profile, no full names]
## Facts
| Minute | What they did | How many of how many |
## Answer to the question
Confirmed / refuted / did not answer, because ___
## Causes and changes
| Problem | Likely cause | Change | Skill | How I will know it was solved |
## Left for later
```

If the build is a prototype, copy the answer to the `RESULT` line of its `BRIEF.md`: `project.py status` reads it. Approved, fill in the handoff: `game-prototypes`.

Ask permission before recording and do not keep personal data that is not needed. With a child, permission comes from the guardian.

## Check

- Facts and opinions are separate.
- No percentage conclusions with 5 people. Write "3 of 5".
- There is at least one result that contradicts you, or you looked for one and found none.

## Pitfalls

- **Defending the game in the room.** Once you explain, the test is lost.
- **One striking scene erases the rest.** A fit of laughter does not outweigh four bored people. Go back to the notes.
- **A simulated user is not a player.** The AI can review the script and analyze notes, but does not replace people playing. Never invent playtest results.

## Next

Return to the skill for the cause. Each chosen change becomes a task (`game-task`), what was left goes to `docs/improvements.md`, and what overturns a decision becomes `game-change`. Partner for metrics: `game-telemetry` first (consent), and then `instrument-game-telemetry`, inside `using-unity`.
