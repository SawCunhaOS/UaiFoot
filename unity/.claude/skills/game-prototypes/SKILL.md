---
name: game-prototypes
description: "Manages a game's prototypes from the question to the real game"
# full-description: Manages a game's prototypes from the question to the real game, with one sheet each, a list of all with their state, versions, what was replaced or closed, evidence of who played, and the handoff of approved numbers, rules and open problems to the tasks in the engine. Use when the user mentions managing or listing prototypes, which prototype to make next, closing, approving or discarding one, comparing versions, what a prototype taught, or moving a prototype to Unity or Unreal. Not for building one quickly (partner prototype-fast), planning the test with people (gd-playtest), or maps and terrain in gray (gd-level-design).
---

# Managing prototypes

**Single goal:** no prototype without a question, no answer lost on the way to the real game.

**Team:** one `game-programmer` per prototype, `game-tester` plays it, people decide. Two prototypes at the same time only if one does not depend on the answer of the other. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

```bash
uv run ../game-maestro/scripts/project.py prototypes --root .
```

It lists each one with question, state and what is still missing. The status warns in every phase.

## 1. Which one next

List the doubts of the project, and order by: **what kills the game if the answer is no**, times how little we know, divided by the days it costs. The first of the list is the next prototype. A doubt that a conversation, a sheet or a similar game answers does not deserve a prototype.

| Kind | Answers | Made in |
|---|---|---|
| **Rule** | Is it fun? Is there a choice? | Paper, browser, engine with boxes (`prototype-fast`) |
| **Balance** | Is there a play that always wins? | Rules without a screen, thousands of matches (`gd-balancing`) |
| **Space** | Does the map work? | Boxes in the engine (`../gd-level-design/references/map-prototype.md`) |
| **Look** | Does this style work, seen from the game's camera? | Test scene (`art-direction-3d`, `art-direction-2d`) |
| **Technology** | Does it hold 200 cars? Does the route recalculate in time? | Always in the final engine, on the weakest machine |

**Everything that is only for choosing is a prototype,** the scene of styles included. It gets a sheet too.

## 2. The sheet

`prototypes/NAME/BRIEF.md`; in Unity, `Assets/Prototypes/NAME/`; in Unreal, `Content/Prototypes/NAME/`. Written **before** the first line of code, and up to a page:

```markdown
# Name
QUESTION:   one, that can be answered with yes or no
KILLER:     yes | no
CORE VERB:  what the player does all the time
THROWAWAY:  yes | no, and why
TIMEBOX:    days
KEEP IF:    a number of people, or of matches
KILL IF:    the same
RESULT:     pending
REPLACED BY:

## Tests
| Date | Version | Who | What happened | What changed |
|---|---|---|---|---|

## Handoff
| What | Value | Where it goes |
|---|---|---|
```

The words in capitals and the title `## Handoff` stay in English, because the script reads them. The rest in the language of the documents.

## 3. While it lives

- **One change at a time**, with a line in the table. Three at once teach nothing.
- **Numbers all together** at the top of the file, with a name. It is what moves later.
- Each version somebody played gets a commit. For comparing two, a copy with another name lives until the choice, and then the loser leaves.
- **The time is over and there is no answer?** The question is bad, or there are two. Rewrite it and begin another. Never "just one more week".
- After three adjustments without passing, the rule is discarded.

## 4. States

| State | `RESULT` | What to do |
|---|---|---|
| **open** | `pending`, or provisional | Say what is missing: who, how many |
| **keep** | date, `keep`, evidence | Handoff, and it freezes |
| **kill** | date, `kill`, why | The lesson in one line, also in `docs/decisions.md`. The folder may leave: git keeps it |
| **retune** | date, `retune`, what changes | Back to 3 |
| **replaced** | `REPLACED BY: prototypes/OTHER` | When another came to answer the same question. Without it, the old one stays open forever |

The **user** closes, never the agent. Simulation and an agent playing prove that it works, and not that it is good: with only them, the result is provisional.

## 5. Handoff to the real game

The code is discarded, **what was learned is not**. As soon as it is `keep`, go through the sheet, the numbers in the file and the table of tests, and write one line for each:

| What | Value | Where it goes |
|---|---|---|
| Price of the upgrade | 45 | T004 |
| Rule: selling between waves returns everything | Approved in two matches | T004 |
| Standing at the junction wins without moving | **Open problem** | docs/design/maps/mg.md |
| Color of the panel | Only for the test | dropped |

- **Four things to look for:** numbers, rules decided while playing, problems left for later, and what people did not understand.
- **Where it goes:** a task (`T004`), an existing document, or `dropped`. The status charges the line that has none, or that points to something that does not exist.
- The task copies the value into its acceptance criteria, and the number becomes data of the game (ScriptableObject, table), not a constant.
- **What does not come along by itself:** the speed of the time, the size of the screen and the unit of distance. 100 pixels per second in the browser are not 100 meters. Convert by **what the player feels**: seconds to cross, shots to destroy.
- Simulations of the prototype become the first automated tests of the real one: the same case, the same result.
- **Compare afterwards:** when the task is ready, the same person plays both. If it got worse, the difference is in what nobody wrote.

## Pitfalls

- **Prototype that becomes the game** because it is almost ready. Only with `THROWAWAY: no` from the first day.
- **Beautiful prototype.** Nobody says that it is bad.
- **Approving because of the simulation.** It finds the breach, and not the fun.
- **Not freezing.** Changing what was approved erases the reference.

## Next

`gd-playtest`, `game-milestones` to create the tasks of the handoff, `gd-balancing`.

Sources: Project Horseshoe's report on prototypes (2008) and articles of 2026 on preproduction, for one question per prototype, throwaway code and the document of what was learned. States and handoff table are this set's, made after a real project lost information in this passage.
