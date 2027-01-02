---
name: game-architecture
description: "Decides and records the technical foundation of a Unity or Unreal game"
# full-description: Decides and records the technical foundation of a Unity or Unreal game, with systems, data, communication, saving, performance targets and the rules all code follows. Use when the user mentions game architecture, how to organize the code, which packages to use, system structure, technical decisions or project context for the AI. Not for writing the code (partner code skills) or organizing scenes (unity-editor-scene-prefabs, unreal-editor-world).
---

# Game architecture

**Single goal:** make the technical decisions that are expensive to change once, and leave them written for people and the AI to follow.

On the fast track this fits in the technical section of `game.md`, in about 10 lines. The separate document is for the full track.

## Research before writing

Read `loop.md` and `scope.md`. Look for:

1. **How it works:** what does this engine version already provide? Do not build what it brings.
2. **How it is applied:** how do games of this genre solve the hardest system here?
3. **What is expected:** weakest platform, frames per second and worst possible scene (how many enemies, projectiles, lights).

`references/research.md` lists the typical decisions per engine.

**Team:** one question per `game-researcher`, in parallel, and the document with `game-planner`. The experiment in step 7 goes to a `game-programmer`. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Steps

1. **Find the expensive decisions.** Include only those that would take more than a few days to undo. The programmer decides the rest on the spot.
2. **List the systems** the loop needs, one responsibility each, and draw who knows whom. Arrows go one way only.
3. **Separate numbers from logic.** Design data lives in an asset or table, so `gd-balancing` can change it without code.
4. **Define how systems talk:** direct call between neighbors, event for distant ones. Pick a single pattern.
5. **Decide saving early:** what is saved, when, and a version number in the file from day one. Without it, the first update breaks someone's progress.
6. **Set the budget:** frames per second, memory and the worst scene. Create a task to build that scene and measure it.
7. **Test the riskiest part first**, in a small experiment, before writing the decision as settled.
8. **Write the code rules:** 10 at most, only those the AI or a newcomer would get wrong.
9. **Record each decision with its reason and what would change it.**

## Output: `docs/technical/architecture.md`

```markdown
# Architecture
Engine and version: / Weakest platform: / Target:
## Decisions
| # | Decision | Reason | Rejected | Changes if |
## Systems
| System | Responsible for | Knows | Where it lives |
## Game data
## Saving
[what, when, file version]
## Budget
| Measure | Target | Worst scene | Measured on |
## Code rules
1. ...
## Partner skills for this project
```

Copy the code rules into the game's `CLAUDE.md` (`AGENTS.md` in OpenCode and Antigravity) so they apply to every session.

## Check

- Every system in the loop has an owner, and no system exists without use in the loop.
- There is no cycle between systems.
- A balancing number changes without touching code.
- The riskiest decision was tested, or is marked untested with a task.

## Pitfalls

- **Preparing for a future outside the scope.** Multiplayer is the exception: if it will exist, decide now.
- **Enterprise patterns in a small game.** Layers and interfaces for everything slow it down. People from back-end work often slip here: game rules change every week, and code that is easy to delete is worth more than flexible code.
- **Changing engine version midway.** Only with a written reason, on a separate branch.

## Next

`game-milestones`. If players will make content, `game-mods` before fixing the format of the data. Partners: `unity-scriptableobjects`, `save-systems`, `ue-gameplay-framework`, `performance-optimization`.
