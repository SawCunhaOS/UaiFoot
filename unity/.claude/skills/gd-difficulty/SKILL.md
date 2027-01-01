---
name: gd-difficulty
description: "Designs a game's difficulty curve and progression, with peaks and rests"
# full-description: Designs a game's difficulty curve and progression, with peaks and rests, waves, bosses, difficulty options and dynamic adjustment. Use when the user mentions a game that is too hard or too easy, difficulty curve, flow, enemy waves, bosses, level progression, everyone getting stuck at the same level or easy and hard modes. Not for teaching controls (gd-tutorial), map layout (gd-level-design) or item prices (gd-balancing).
---

# Difficulty and progression

**Single goal:** make the challenge grow together with the player's skill, with rests, so that losing teaches and winning satisfies.

**Team:** research goes to `game-researcher` (Haiku), one per question, at the same time. The design decision stays in the conversation with the user. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research before writing

Read `loop.md`, the balancing CSVs and `references/research.md`. Look for:

1. **How it works:** what type of difficulty does the genre use (reflex, planning, memory, management)?
2. **How it is applied:** how does a neighboring game introduce and combine threats in the first levels?
3. **What is expected:** how many attempts does the audience accept before quitting? Set the target per stretch.

## Steps

1. **Separate the two forces:** character power (numbers that rise) and player skill (what was learned). If only the number rises on both sides, the difficulty did not change.
2. **List the levers** of this game: quantity, speed, variety, combination, thinking time, cost of a mistake, available information. Health and damage are the poorest lever: they lengthen without changing the decision.
3. **Draw a sawtooth curve:** it rises, peaks, falls to a rest that sits above the previous valley. A straight line is tiring.
4. **Introduce one threat at a time:** alone and safe, then under pressure, then combined with another.
5. **Write the table** per level or wave, with one measure of threat and one of player power.
6. **Design the defeat.** Within 5 seconds the player must know why they lost and be playing again. A long restart makes the game feel harder than it is.
7. **Decide the difficulty options.** Say what each mode changes. Prefer separate options (speed, damage taken, time) over a single label, because they serve more people, including for accessibility.
8. **Dynamic adjustment only with care.** If used, limit the range and do not let it reward playing badly on purpose.

## Output: `docs/design/difficulty.md`

```markdown
# Difficulty
Main type: ___ | Target: [attempts or % who pass] per stretch
## Curve
| Stretch | Novelty | Combination | Threat | Player power | Ratio | Rest? |
## Bosses or peaks
| Peak | What it demands | Where it was taught |
## Modes
| Option | What changes | Range |
## Defeat
How the player learns the cause: / Time until playing again:
```

**Ratio** is threat divided by power. Use the same unit for both, for example total wave health ÷ damage the towers deal during the crossing. Above 1, the player loses by only repeating what they already do. That is what the peaks need, not every stretch.

## Diagnosis

| What is seen | Reading | Try |
|---|---|---|
| Many stop at the same point | A wall: it demands something not taught | Teach earlier or lower only that peak |
| They lose and do not know why | Missing information, not skill | A signal before the hit, a defeat summary |
| They win and find it dull | Missing decisions, not damage | Combine threats |
| Hard at the start, easy at the end | Power grows faster than threat | Review the ratio per stretch |

## Check

- Each peak demands something that already appeared in a safe place.
- There are never two novelties in the same stretch.
- The ratio was computed, not eyeballed.
- The target per stretch can be measured in a playtest.

## Pitfalls

- **The author is the worst judge.** Whoever made the game plays better than any buyer. If it feels right to the author, it is hard for everyone else.
- **Difficulty that is really a camera, control or readability flaw.** Fix that before touching numbers.

## Next

`gd-playtest` to measure. Partner: `game-telemetry` first (consent), and then `instrument-game-telemetry`, inside `using-unity`.
