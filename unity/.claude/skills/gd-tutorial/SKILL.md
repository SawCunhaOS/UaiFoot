---
name: gd-tutorial
description: "Designs how a game teaches and its first minutes, making the player learn"
# full-description: Designs how a game teaches and its first minutes, making the player learn by playing, with few words and one novelty at a time. Use when the user mentions a tutorial, onboarding, the first level, the first 5 minutes, nobody understanding how to play, people skipping the tutorial or teaching a new mechanic. Not for the challenge curve of the whole game (gd-difficulty) or menu design (partner game-ui-ux).
---

# Tutorial and first minutes

**Single goal:** make the player know what to do without noticing they are being taught.

**Team:** research goes to `game-researcher` (Haiku), one per question, at the same time. The design decision stays in the conversation with the user. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research before writing

Read `loop.md` and `references/research.md`. Look for:

1. **How it works:** what does the audience already know from other games of the genre? That does not need teaching.
2. **How it is applied:** watch the first 5 minutes of a neighboring game and note the second at which each thing is taught.
3. **What is expected:** how soon should the player use the main verb alone?

## Steps

1. **List everything that must be known** and cut what the audience already knows or finds out alone.
2. **Order by need:** teach at the moment of use. An explanation given 3 minutes earlier is already forgotten.
3. **For each item, follow four beats:**
   1. *Meets it*, where failing costs nothing.
   2. *Does it once*, because it is the only way forward.
   3. *Uses it* under light pressure.
   4. *Combines it* with something already known.
4. **Choose the most discreet means that works**, in this order: space (a door, a light), an inviting object, animation, icon, short text, a window that stops the game.
5. **Limit text:** aim for up to 8 words on screen. If it does not fit, the mechanic may be complicated.
6. **Help only those who need it.** The hint appears after some idle time or repeated mistakes, and disappears for those who already did it.
7. **Give something good early.** The first minute should have the main verb and a satisfying response, not story.
8. **Allow reviewing.** Someone returning after a month needs to find the controls.

## Output: `docs/design/tutorial.md`

```markdown
# First minutes
Target: at ___ s the player does ___ without help
## Script
| Time | The player sees | Does | Learns | Means used | If stuck for ___ s |
## What will not be taught (and why)
## Adaptive hints
| Hint (up to 8 words) | Appears when | Disappears when |
```

### Example

- Weak: a window with "Welcome! Use the left mouse button to select towers and then click the space where you want to build them."
- Strong: a single space blinks, the only available tower glows, the enemy is already coming slowly. Text: "Drag the tower to the base."

## Check

- Can it be passed without reading anything? Test with text turned off.
- There is only one novelty at a time.
- Every essential item is *done*, not only shown.
- Someone who already knows how to play gets through in under half the time.

## Pitfalls

- **A tutorial made last.** It changes the design of the first levels, so it must be born with them.
- **Taking control away** to show something. Once is fine; three times irritates.
- **Testing with someone who already played.** For tutorials, each person is useful only once. Save new people.

## Next

`gd-level-design` builds the space and `gd-playtest` measures. Partners: `game-ui-ux`, `using-unity` (create-ui), `ue-ui-umg-slate`.
