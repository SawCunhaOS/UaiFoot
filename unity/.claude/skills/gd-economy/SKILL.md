---
name: gd-economy
description: "Designs a game's internal economy, with sources, drains, converters"
# full-description: Designs a game's internal economy, with sources, drains, converters, stock and feedback loops, and simulates balances over time with a script. Use when the user mentions currency, gold, resources, scrap, energy, shop, crafting, inflation, grind, too much money, too few resources or a Machinations diagram. Not for the fair price of each item (gd-balancing) or charging for the game (its `references/monetization.md` has the ways, limits and laws).
---

# Game economy

**Single goal:** control where resources come from, where they go and how much the player has at each moment, so that spending is a decision.

**Team:** research goes to `game-researcher` (Haiku), one per question, at the same time. The design decision stays in the conversation with the user. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research before writing

Read `loop.md` and `references/research.md`. Look for:

1. **How it works:** how many currencies does a neighboring game use, and which decision does each create?
2. **How it is applied:** how much is earned and spent per minute or per level there (guides and wikis often have it)?
3. **What is expected:** what should the balance feel like in each phase: tight, relieved, plentiful?

## Steps

1. **List the resources** and the decision each creates. A resource without its own decision should be merged into another.
2. **Draw the flow:** sources (create), drains (destroy), converters (swap one for another), stocks (hold, with or without a cap).
3. **Mark feedback.** Positive: having more earns more. Negative: having more costs more. For each loop, write whether it is intentional.
4. **Look for dead ends.** Is there a state in which the player neither earns nor spends? It is the worst economy defect. Guarantee a minimum source or a way out.
5. **Define the target balance curve** per step (wave, day, level): "at wave 5, they can buy one of the three things they want".
6. **Simulate** before implementing:

   ```bash
   uv run scripts/simulate_economy.py assets/example.json --steps 20
   ```

   Copy `assets/example.json` and put in the game's numbers. Run it with the average player, the weak one (earns less) and the excellent one.
7. **Adjust drains before sources.** Cutting income hurts and feels like punishment. A good reason to spend solves the surplus and creates choice.

## Output: `docs/design/economy.md` and the simulation JSON

```markdown
# Economy
## Resources
| Resource | Decision it creates | Cap | Target balance at start, middle and end |
## Flow
| Type | Name | Resource | Amount | When |
## Feedback
| Loop | Positive or negative | Intentional? | Brake |
## Simulation
Profiles tested, result and what changed
```

If there is a diagram, draw it with arrows from source to drain.

## Diagnosis

| Symptom | Likely cause | Try |
|---|---|---|
| Resource left over at the end | Drains stop growing | An optional drain that scales with progress |
| Losing a little means losing everything | Positive loop without a brake | Partial refund, minimum income |
| The leader is never caught | Strong positive loop | Rising cost |
| The match never ends | Strong negative loop | Forced ending, rising pressure |
| Nobody spends | Fear of needing it later | Show what is coming, allow refunds |

## Economies on both sides

If the AI also has resources, simulate both sides in the same file and use `--income-in` with the player's resources, so the weak profile does not weaken the AI too. Check the cross loop: when one side destroys something of the other and earns from it, the effect counts twice (one rises and the other falls). It snowballs easily.

## Check

- No resource goes negative and none locks the match in the simulation.
- The weak profile can still act. The excellent one still has something to want.
- The document's numbers are those in the JSON.

## Pitfalls

- **A new currency to plug a hole.** Each currency charges the player's attention forever.
- **Simulation as truth.** It shows arithmetic errors and trends. People who spend badly only show up in `gd-playtest`.

## Next

`gd-balancing` for prices and `gd-difficulty` to match balance and challenge.
