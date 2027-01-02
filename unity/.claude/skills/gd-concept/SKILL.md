---
name: gd-concept
description: "Turns a loose game idea into a one-page concept with the desired experience"
# full-description: Turns a loose game idea into a one-page concept with the desired experience, the hook, the audience and 3 to 5 pillars that help decide. Use when the idea is already chosen, or when the user mentions pillars, high concept, pitch, player fantasy or what makes the game unique. Not for researching whether something similar exists or finding an idea (gd-idea), detailing mechanics (gd-core-loop) or schedules (gd-scope).
---

# Concept and pillars

**Single goal:** put in writing what experience the game delivers, for whom, and which pillars decide what gets in. The result is one page, not a full design document.

**Team:** research goes to `game-researcher` (Haiku), one per question, at the same time. The design decision stays in the conversation with the user. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research before writing

If `docs/design/idea.md` exists, the research on similar games is done: start from it. If not, and originality matters, do `gd-idea` first.

Read `references/research.md` and search the web for what changes over time:

1. **How it works:** 3 to 5 neighboring games. What is the main verb, and what do reviews praise and criticize?
2. **How it is applied:** how do those games present themselves in one sentence on the store?
3. **What is expected:** what emotion do players report? Is it the one the user wants?

If the user says the idea must be unprecedented, search for real before claiming it. Write "found nothing equal in X searches", never "nobody has done it".

## Steps

1. **Start with the emotion.** Players receive the game in the reverse order of its creator: first they feel, then they understand the rules. Choose 1 or 2 main MDA aesthetics (list in the reference) instead of "fun", which helps decide nothing.
2. **Write the fantasy:** "You are ___ who needs ___, but ___." The conflict lives in the "but". Without it, this is still a theme, not a game.
3. **Find the hook:** what a person would tell a friend in 10 seconds. Prefer a hook that shows while playing, not only in the story.
4. **Write 3 to 5 pillars.** Each is a statement that cuts something. Test: name a good idea this pillar makes you refuse. If it cuts nothing, rewrite it.
5. **Define the audience by behavior:** "plays 10 minutes on the bus" helps more than "men aged 18 to 35".
6. **List what the game is not.** Three items avoid months of discussion.
7. **Find the killer question:** the sentence that, if false, brings the game down. It becomes the prototype's hypothesis.

## Output: `docs/design/concept.md`

On the fast track of `game-maestro`, write only the essentials in the first sections of `docs/design/game.md`, without creating this file.

```markdown
# [Working title]
**One sentence:**
**Fantasy:** You are ___ who needs ___, but ___.
**Main experience:** [1 or 2 aesthetics, with what the player feels and when]
**Hook:**
**Audience:** [behavior, platform, session length]

## Pillars
1. **[Statement]**. So we will not have: ___

## What it is not
## Neighbors
| Game | What we take | How we differ |
## Killer question
If ___ is false, the game does not work. We test it with ___.
```

### Pillar example

- Weak: "Fun and strategic combat". Every game would say that.
- Strong: "The player prepares, then watches". So we will not have: direct control of units during the wave.

## Comparing ideas

Build a table with the 10-second hook, killer question, prototype cost in days and biggest risk. Recommend one and say why. Do not add up scores: a 9 in hook does not make up for an idea that does not fit the team.

## Check before delivering

- Each pillar refuses at least one good idea.
- The single sentence makes sense without citing another game.
- The killer question can be tested in days, without final art.
- Neighbors were researched now, with links.

## Pitfalls

- **A feature list instead of a concept.** "It has crafting, weather and multiplayer" does not say what one feels.
- **Praising out of politeness.** If the idea has a hole, say which and propose a repair. The user is deciding where to spend months.

## Next

Title and descriptions: `gd-naming`. `gd-core-loop` turns the fantasy into actions. Partner: `prototype-fast`.
