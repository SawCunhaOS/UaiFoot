---
name: gd-balancing
description: "Balances a game's items, weapons, towers, cards, units and classes with a cost"
# full-description: Balances a game's items, weapons, towers, cards, units and classes with a cost curve, option comparison, counters and a script that finds strong, weak and dominated options. Use when the user mentions balancing, overpowered, nerf, buff, damage per second, value for money, an item nobody uses or everyone using the same one. Not for currency flow over time (gd-economy) or the challenge curve of levels (gd-difficulty).
---

# Balancing

**Single goal:** make each option worth what it costs and give it a moment when it is the right choice. Identical options are also a mistake: then there is no choice.

**Team:** research goes to `game-researcher` (Haiku), one per question, at the same time. The design decision stays in the conversation with the user. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research before writing

Read `references/research.md` and look for:

1. **How it works:** how does the genre measure value (damage per second per gold, effective health, range)?
2. **How it is applied:** a neighboring game's patch notes: what changed, by how much and why?
3. **What is expected:** how is variety of choice measured? Set the target before changing anything.

## Steps

1. **Name the type of balance:**
   - *Transitive*: the best costs more. Solved with a cost curve.
   - *Intransitive*: rock, paper, scissors. Solved with a matchup matrix.
   - *Situational*: depends on map, wave or combination. Solved with scenarios.
   Most games mix the three, and the cost curve alone does not see the last two.
2. **Choose an anchor:** the simplest option, declared fair. Everything is measured against it.
3. **Put the data in CSV**, one row per option, with units in the header. Numbers inside code cannot be balanced.
4. **Compute the value** with written, justified weights and run:

   ```bash
   uv run scripts/cost_curve.py towers.csv --cost cost --weight dps=1 --weight range_m=4
   ```

   It fits the curve, shows each option's deviation and lists the dominated ones (they cost the same or more and win at nothing).
5. **Read deviations as questions.** A tower that freezes looks "weak" because the weight does not see the freeze. Give the effect a value or mark the option as situational with `--exclude Gelo`, so it does not bend the curve for the others. Do not raise its damage by reflex.
   Suspect one broken option? Run again with `--exclude` on it: the script says what it should cost by the others' curve.
6. **Build the matchup matrix** when there are types. Each row needs a win and a loss.
7. **Change one thing at a time**, with a reason and a prediction: "cost from 100 to 120; I expect use to fall from 80% to about 50%".
8. **Test and compare with the prediction.** If the direction was wrong, the model is wrong, not only the number.

## Output: `docs/design/balancing.md` and the CSVs

```markdown
# Balancing: [group]
Anchor: ___ | Weights and reason: ___
## Result
| Option | Cost | Value | Deviation | Role (when it is the right one) | Action |
## Matchup matrix
## Changes
| Date | What | From → to | Prediction | What happened |
```

The role column is the most important. An option without a role should be redesigned or cut, not tuned.

## How much to change

With a large deviation, change a lot: doubling or halving shows the direction at once. Refine with smaller steps later. 2% steps at the start spend tests without teaching anything.

## Check

- No dominated option without a written reason.
- The document's numbers match the CSV and the game.
- You tried to break it: which combination always wins?
- What still depends on a playtest is marked as such.

## Pitfalls

- **Only weakening.** If an option is fun and strong, first try raising the others.
- **Averages that hide.** 50% use can be 0% among beginners and 100% among veterans.
- **One-to-one counters.** "Only X beats Y" becomes lock and key. Prefer answers that serve several problems to different degrees.

## Next

`gd-economy` for the pace of income. Data in the editor: partner `unity-scriptableobjects` or `unreal-editor-data`.
