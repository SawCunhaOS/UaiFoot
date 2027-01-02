---
name: game-change
description: Conducts a change of direction in the game, measuring the impact on design, tasks, code and schedule before deciding, and updates the affected documents. Use when the user mentions changing a decision, a plan that no longer works, course correction, swapping a mechanic, engine or scope, cutting a system, a pivot, M001 or a playtest that killed an idea. Not for a small change within the plan (game-task) or a defect (game-fix).
---

# Change of direction

**Single goal:** decide a big change knowing what it costs, and leave every document saying the same thing.

**Team:** reading and research with `game-researcher` (Haiku), one per subject, at the same time. Anything that becomes code follows `game-task`. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Is it a change or a task?

It is a change if it touches **at least one**: a pillar, a locked decision in `docs/decisions.md`, essential scope, the architecture, or three or more written tasks. Otherwise use `game-task` and save the process.

## Steps

1. **Create it:** `uv run ../game-maestro/scripts/project.py new change "Name" --root .`
2. **Write the reason with evidence:** playtest, measurement, defect, technical limit, deadline. "I had a better idea" is valid, but write what it solves that is bad today.
3. **Research:** did another game make this change? What happened? Can a small version test it in a day?
4. **Map the impact**, actually opening each document:

   | Where | Question |
   |---|---|
   | Concept | Does any pillar stop holding? |
   | Loop, economy, difficulty | Which numbers fall? |
   | Levels | Which level must be redone? |
   | Architecture | Which system changes? Does saving change? |
   | Tasks | Which change, which die, which are born? |
   | Scope | What does it cost and what leaves in exchange? |
   | Players | If already published, what happens to people playing? |

5. **Build up to three options.** One is always **do not change**. The others are usually: adjust within the plan, undo something, or cut scope.
6. **Recommend one**, with the reason. The decision is the user's: present and wait.
7. **If accepted**, in the same session:
   - update every document listed in the change table;
   - cancel and create tasks;
   - replace the decision in `docs/decisions.md`, with date, reason and change id. The old one leaves that file: the change file already tells it;
   - `status: accepted`.
8. **If refused**, `status: refused` with the reason. That avoids the same conversation a month from now.

A change that adds work must say what leaves. Otherwise it is scope growth in disguise.

## Output

`docs/versions/v0.1.0/changes/M001-name.md` filled in and the documents updated. Show the user:

```
Change: ___
Why: ___
Costs: ___ | Throws away: ___ | Leaves the scope: ___
I recommend: ___
```

## Check

- Searching `docs/` for the old term finds no instruction that contradicts the new decision.
- No open task still asks for the old way.
- The old files remain in git history.

## Pitfalls

- **What was already spent is not an argument.** The question is what is left to spend on each path.
- **Changing out of tiredness.** Midway through a project every new idea looks better. Without evidence, run the one-day test first.
- **Three big changes in a row** point to a weak concept. Go back to `gd-concept`.

## Next

`game-maestro` to review the phase, `game-milestones` if the order changed.
