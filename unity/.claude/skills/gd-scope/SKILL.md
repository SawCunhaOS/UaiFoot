---
name: gd-scope
description: "Plans a game's scope and production milestones, with what is"
# full-description: Plans a game's scope and production milestones, with what is in, what is out, the cut order and targets for prototype, vertical slice, alpha and beta. Use when the user mentions scope, schedule, roadmap, milestones, MVP, vertical slice, how long it will take, whether one person can do it, or being late and what to cut. Not for a fixed-deadline jam (partner game-jam) or breaking work into tasks (game-milestones).
---

# Scope and production

**Single goal:** make the game fit the time and people that exist, with the cut order decided before the crunch.

**Team:** research goes to `game-researcher` (Haiku), one per question, at the same time. The design decision stays in the conversation with the user. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research before writing

1. **How it works:** read `concept.md`, `loop.md` and `references/research.md`.
2. **How it is applied:** find 2 postmortems of similar games by similar teams. How long did it take and what did they cut?
3. **What is expected:** what does the genre's audience consider complete: hours, levels, languages, platforms?

Ask only what cannot be found out: how many people, how many real hours per week, and whether there is a date that does not move. Someone making a game after work has different math: use real hours, not desired ones.

## Steps

1. **List everything the game needs**, by type: systems, content, interface, sound, tools, build, store. The most commonly forgotten items are menus, options, saving, translation and the store page.
2. **Separate systems from content.** A system costs once, content costs per unit. A game's size almost always explodes in content.
3. **Measure before multiplying.** Make one complete unit (a level, an enemy), note the hours and only then estimate the others. Without a measurement, write the estimate as a range and say it is a guess.
4. **Classify:** *Essential* (without it, it is not this game), *Important*, *Nice to have*. If everything became essential, redo it using the pillars.
5. **Write the cut order now**, from first to last item. Deciding calmly avoids cutting what is easy instead of what is weak.
6. **Distribute across milestones**, each with a done criterion verified by playing.
7. **Reserve slack.** Set aside time for polish and fixes as an item in the plan, not as leftovers.

## Output: `docs/design/scope.md`

On the fast track of `game-maestro`, the "fits the time" lines in `docs/design/game.md` are enough: hours, what is in, what is out and the first cut.

```markdown
# Scope
Real capacity: [people] × [h/week] = ___ h until [date or "no date"]
## Inventory
| Item | Type | Class | Quantity | h per unit | Measured or estimated | Total |
## Milestones
| Milestone | Done criterion | Date or hours |
## Cut order
1. [first to go] saves ___ h, the game loses ___
## Risks
| Risk | Sign that it is happening | Response |
```

If the user wants to track the inventory with sums and filters, offer a spreadsheet.

## Milestones

| Milestone | Done when |
|---|---|
| Prototype | It answers the killer question. The code may be thrown away |
| Vertical slice | A short stretch with final-quality art, sound and interface |
| Alpha | It can be played from start to finish, even ugly and with holes |
| Beta | All content is in, only fixes enter |
| Launch | Store build approved and tested on a clean machine |

## Check

- The sum fits the capacity with slack. Redo the math with a script, not in your head.
- Every row says whether it was measured or estimated.
- After the first three cuts, it is still this game.
- Nobody turned "important" into "essential" to avoid choosing.

## Pitfalls

- **A deadline as a wish.** If the math says 3 years, say 3 years and show the version that fits in 1.
- **A prototype that becomes the product.** Decide in writing whether the code stays.
- **More content to hide a weak loop.** Go back to `gd-core-loop`.

## Next

`game-architecture` and `game-milestones`, which breaks the plan into tasks. What the hours cost, and how many copies pay for them: `game-business`. Another platform besides the first: `game-platforms`. Partners: `game-docs`, `game-jam`.
