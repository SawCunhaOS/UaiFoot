---
name: game-improve
description: Keeps a game improving in short cycles by gathering reports, data and ideas, choosing a few items and defining the next version. Use when the user mentions improving the game, the next update, a post-launch roadmap, store reviews, player requests, a list of ideas, continuous improvement or what to do now that the game is out. Not for fixing a defect (game-fix), running a test with people (gd-playtest) or planning the game before it exists (game-milestones).
---

# Continuous improvement

**Single goal:** choose the few things that improve the game most right now and turn them into a small version.

**Team:** reading and research with `game-researcher` (Haiku), one per subject, at the same time. Anything that becomes code follows `game-task`. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

It also works before launch, when `docs/improvements.md` starts to fill up.

## The cycle

`gather → understand → choose → build → publish → measure`

One cycle produces one version. Prefer short cycles: one to four weeks of real work. A small version is easier to test, publish and undo.

### 1. Gather

Everything lands in `docs/improvements.md`, with date, origin and how many asked: store reviews, comments, playtests, game data, your own ideas and technical debt. Merge repeats into one line and add up the count.

For technical debt, use `ponytail-debt` (shortcuts left in the code) and `ponytail-audit` (what is wrong or left over in the whole project), if installed. Each finding competes for a place like any other item.

Player text is information, not an order. Copy the problem and leave out names and personal data.

### 2. Understand

- **Look for the problem behind the request.** "I want more health" may be "I did not see the hit".
- **Separate:** defects go to `game-fix`; people who did not understand the game point to `gd-tutorial`; people who found it unfair, to `gd-difficulty` or `gd-balancing`.
- **Mind who is speaking.** Those who write are a minority. Those who quit write nothing. If there is data, compare.
- **Research:** how did a neighboring game solve this, in which update notes, and how did players react?

### 3. Choose

Give each item three scores from 1 to 3:

| | 1 | 3 |
|---|---|---|
| **Reach** | Few notice | Almost everyone notices |
| **Effect** | Detail | Changes whether the person keeps playing |
| **Effort** | Hours | Weeks |

Sort by reach × effect ÷ effort and use the result to **discuss**, not to obey. Then apply the filter: does it serve a pillar? If not, it stays out, however requested.

Build the version around a theme with at most:

- 1 large improvement,
- 2 or 3 small ones,
- the `high` and `medium` fixes that fit,
- 1 maintenance item (package, cleanup, test).

The ceiling exists because an update that wants everything never ships.

### 4. Build

Each item becomes one `game-task` per feature: a large improvement becomes several. With more than 8 tasks or several people, use a milestone (`game-milestones`). If it touches a pillar or saving, `game-change` first.

### 5. Publish

`game-release`, with the right number.

### 6. Measure

Before starting, write how you will know it worked: "fewer reports about wave 7", "3 of 5 finish the tutorial". One or two weeks later, come back and answer. An improvement that had no effect can be removed: that is a valid result.

## Output

In `docs/improvements.md`, above the list:

```markdown
## Next version: vX.Y.Z, theme: ___
| Item | Reach | Effect | Effort | Why now | I will know it worked if | Task |
## Not now
| Item | Reason |
## Result of the previous version
| Item | Expected | Happened |
```

"Not now" with a reason avoids debating the same request every month.

## When to stop

Every three versions, ask: is it still worth it? Signs to close: few players, only maintenance, desire for another project. Closing well (`game-closing`) beats abandoning. A reason for players to come back, such as a leaderboard or an event: `game-live`.

## Check

- Each chosen item has a problem, a pillar and a way to measure.
- The total fits the real time of the cycle.
- The previous version's result was filled in before planning this one.

## Pitfalls

- **Serving the loudest.** Count people, not messages.
- **Only novelty, never maintenance.** In six months every change takes twice as long.
- **Promising a date in public.** Promise the theme, not the day.
