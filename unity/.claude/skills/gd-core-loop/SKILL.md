---
name: gd-core-loop
description: "Designs a game's core loop and the mechanics that sustain it, with verbs"
# full-description: Designs a game's core loop and the mechanics that sustain it, with verbs, goals, rewards, interesting decisions and the smallest testable version. Use when the user mentions core loop, gameplay loop, main mechanic, what the player does, a repetitive game, lack of depth or asks to specify a mechanic. Not for tuning numbers (gd-balancing), currencies (gd-economy) or the challenge curve (gd-difficulty).
---

# Loop and mechanics

**Single goal:** define what the player does repeatedly, why they repeat it and which rules make that happen.

**Team:** research goes to `game-researcher` (Haiku), one per question, at the same time. The design decision stays in the conversation with the user. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research before writing

Read `docs/design/concept.md`, if it exists, and `references/research.md`. Then look for:

1. **How it works:** the loop of 2 neighboring games, measured on gameplay video or a guide: how many seconds does each cycle last?
2. **How it is applied:** what variation keeps the tenth cycle from equaling the first?
3. **What is expected:** at what moment does the player decide to continue or stop?

## Steps

1. **Choose the main verb** and at most two supporting ones. Test: does the verb alone, on gray cubes, hold for 5 minutes?
2. **Write the loop at three scales:**
   - Seconds: action, game response, new action.
   - Minutes: goal, challenge, reward.
   - Sessions: what changes for next time.
3. **Tie each cycle to the next.** The reward must open a new action or decision. A reward that only raises a counter disconnects the loop.
4. **Look for the decision.** A choice is interesting when the player understands the options, none is always best and the result matters. With an obvious right answer, it is a chore. Without information, it is a lottery.
5. **Specify each mechanic** with the sheet below, including the odd cases.
6. **Predict the dynamics, including the ugly ones.** Ask: "if I only wanted to win, not have fun, what would I do?" The answer is the dull strategy players will find.
7. **Cut to the smallest testable version:** what can be removed while still answering the killer question?

## Output: `docs/design/loop.md`

On the fast track of `game-maestro`, use the Loop section of `docs/design/game.md`: the sentence, the mechanics with numbers and the smallest testable version.

```markdown
# Loop
**In one sentence:** The player ___ to ___, which allows ___.
## Three scales
| Scale | Duration | Action | Response | What it opens |
## Mechanics
### [Name]
- **Serves:** [pillar and aesthetic]
- **Player input:**
- **Rule:** [with units: seconds, meters, points]
- **Visible and audible response:**
- **Failure:** [what happens and how to recover]
- **Combines with:** [another mechanic and what emerges]
- **Odd cases:** [two actions at once, target vanishes midway, resource at zero, pause]
- **Expected abuse and response:**
## Smallest testable version
Includes: / Does not include: / Answers the question:
```

## Diagnosis: "it is repetitive"

| Symptom | Likely cause | Change |
|---|---|---|
| Tiring in 5 min | Verb without variation | Terrain, enemy or rule that changes how the verb is used |
| Tiring in 1 h | Minutes loop without novelty | Rate of new things, combinations between mechanics |
| Played only once | Nothing changes between sessions | Session loop |
| Everyone plays the same way | Dominant option | `gd-balancing` |

Adding a mechanic is the last resort. A new combination between two existing ones costs less and goes deeper.

## Check

- The loop closes: the last stage feeds the first.
- Every mechanic serves a pillar.
- Each sheet has failure and odd cases.
- A programmer could implement it without asking what happens in case X.

## Pitfalls

- **Degrading is not disabling.** When a system loses capacity, say whether it gets worse or stops. Those are different games, and the sheet must make it explicit.
- **Mechanics by fashion.** If no pillar asks for it, it stays out.

## Next

Prototype the killer question first, with `prototype-fast`, or `unity-editor-visual-scripting` or the partner `unreal-blueprints`, then `gd-playtest`. The sheet, the state and what goes to the real game: `game-prototypes`. Partners: `prototype-fast`, `game-feel` and the genre's skill (for example `tower-defense`).
