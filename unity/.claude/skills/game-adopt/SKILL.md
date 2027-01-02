---
name: game-adopt
description: Detects an existing Unity or Unreal game project that does not use this skill set, analyzes its code, scenes, documents and history, and converts it to the docs, phases and tasks structure. Use when the user mentions a project already under way, taking over a game, not remembering how it was made, migrating from BMAD, documenting what exists or applying these skills to a game in progress. Not for a new game (game-maestro) or investigating a defect (game-fix).
---

# Adopting an existing game

**Single goal:** turn a project without these skills into one `game-maestro` can conduct, without touching anything in the game.

**Team:** reading and research with `game-researcher` (Haiku), one per subject, at the same time. Anything that becomes code follows `game-task`. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

The script gathers facts and builds the base. You do what it cannot: understand the game and separate what matters.

## 1. Analyze (read only)

```bash
uv run scripts/adopt.py analyze --root GAME_FOLDER
```

It detects engine and version, packages or plugins, scenes, code size, saving method, tests, git history, `TODO` and `FIXME` notes, loose documents and BMAD output. At the end it suggests a track and a phase.

Show the user in a few lines: what it is, what state it is in, suggested track and phase. Ask **one thing**: what do they want to do with the game now? That decides where to look deeper.

If there is no git, stop and solve that first (`game-tools`).

## 2. Convert

```bash
uv run scripts/adopt.py apply --root GAME_FOLDER --track fast --phase build
```

A document written by the installer set before 1.2.0 (`docs/ESTADO.md`) is converted, not adopted: commit, then `uv run ../game-maestro/scripts/project.py migrate --root GAME_FOLDER`.

It creates files only in `docs/` and, if missing, `CHANGELOG.md`. It never overwrites.

| From the project | Becomes |
|---|---|
| Detected facts | `docs/technical/survey.md`, with parts marked "To complete" |
| BMAD's `sprint-status.yaml` | Milestones and tasks with translated states; finished ones enter as finished |
| Existing documents | Source list in survey. They stay where they are |
| `TODO` and `FIXME` | List in survey, for you to sort |

## 3. Understand

Read the project and complete survey. Only what was read becomes a statement, with the file it came from.

1. **Follow the running game:** what opens, how a match starts, how it ends, where it saves.
2. **Systems:** name, location, dependencies, state (works, half done, abandoned). Go deep only into those the next work touches.
3. **Game numbers:** in an asset, in a table or spread through code? This decides the cost of balancing.
4. **Rules the code already follows:** names, folders, events. New code imitates the existing code.
5. **Risks:** a file everything depends on, an obsolete package, saves without a version.
6. **"Not looked at":** mandatory. Without it, readers assume everything was checked.

If the `ponytail-audit` skill is installed and the user wants to know the state of the code, one subagent runs it and the findings enter survey as a list, unfixed.

Research the version of the engine and main packages: is any unsupported or obsolete?

## 4. Write the missing design

Create `docs/design/game.md` (template in `../game-maestro/references/templates.md`), **deduced from the game that exists**: loop, likely pillars, what is ready. Mark each deduction as such and ask for confirmation only of those that change the next step.

If a design document exists, compare it with the game. Where they differ, **the game is the fact** and the document is intent: point out the difference and ask which one holds.

On the full track, split into `concept.md`, `loop.md` and `scope.md` when the work calls for it, not on day one.

## 5. Sort

- A `TODO` that is still true and important becomes a task, one feature each. The rest stays in the list or is dropped. Three hundred `TODO`s do not become three hundred tasks.
- `FIXME`s and visible defects become fixes with a severity (`game-fix`).
- Ideas go to `docs/improvements.md`.
- Tasks brought from BMAD: check the "done" ones that the next work relies on.

**Fix nothing during adoption.** A change mixed into the conversion cannot be verified.

## 6. Hand over to the conductor

1. `uv run ../game-maestro/scripts/project.py status --root GAME_FOLDER` runs without errors.
2. If `CLAUDE.md` (Claude Code) or `AGENTS.md` (OpenCode, Antigravity) lacks the `skills-jogo` block, offer to run the installer, which adds it.
3. One commit with only the documents: `docs: adopt the game skill set`.
4. State the next step.

## Track and phase

The script suggests; you confirm.

| Sign | Phase |
|---|---|
| A published version or a `v1` tag exists | `live` |
| Has code and scenes, not released yet | `build` |
| Only a test or prototype | `idea` |
| Stopped for over a year | Ask whether the goal is to resume or to close |

## Check

- `git status` shows changes only in `docs/` and `CHANGELOG.md`.
- Every system cited has a path that exists.
- A newcomer can run the project by reading only survey.

## Pitfalls

- **Documenting everything.** A 40-page survey ages before it is read.
- **The urge to rewrite.** Ugly code that works stays. Propose a replacement only if it unblocks what the owner wants.
- **BMAD and this set together.** After converting, choose who conducts. The BMAD files stay as history.

## Skills to combine

`using-unity` (project-auditor-fixes), `game-tools`, `game-architecture`.
