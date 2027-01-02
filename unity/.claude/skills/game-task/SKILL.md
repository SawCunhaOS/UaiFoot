---
name: game-task
description: Takes one game task from request to done in a single flow, with a short task file, a plan executed by subagents in the editor or in code, a check in the running game and a record. Use when the user, in any language, asks to create, implement or change one thing in the game, says "do the next task", "add X to my game", cites T001 or has a story ready to build. Not for defects (game-fix), requests that overturn project decisions (game-change) or planning several tasks (game-milestones).
---

# One task, from request to done

**Single goal:** deliver one small thing working in the game, with a record that it works.

## Team

Subagents research, plan, program and review. You coordinate and do not write game code. Read `../game-maestro/references/team.md` before the first task of the conversation: it has the workflow, team size and how to brief. If you are already a subagent, do only what was asked.

## The flow

`backlog` → `ready` → `doing` → `review` → `done`

Update `status` in the file at every step. That is what lets work stop midway and resume another day.

### 1. Prepare (backlog → ready)

1. No task file yet? Create it: `uv run ../game-maestro/scripts/project.py new task "Name" --root .`
2. **One feature only.** A task is the smallest thing that can be tested on its own and makes sense to the player or the project. Split it when any of these is true:

   - The title needs "and", or lists things.
   - Part of it could be delivered and tested without the rest.
   - It needs more than 10 acceptance criteria or more than 3 packages. `plan.py` refuses these.
   - It does not fit one session.

   "Tower shoots, upgrades and can be sold" is three tasks: shoot, upgrade, sell. Create the others in `backlog`, tell the user how you split it and start with the first. A request with several features is never built as one.
3. **If it is a story scene,** cite in the task its script in `docs/design/story/scenes/`, its lines in `lines.csv` and its storyboard, if there is one. What the script says for failing, waiting, skipping and reloading becomes acceptance criteria (a scene that is only watched has just skipping). If the script and the storyboard differ, the storyboard decides framing and seconds, and the script decides what happens and what is known: fix the one that is wrong in the same task.
   **If it is a 3D model,** one piece per task, and a character is several (`../art-tools-3d/references/meshmind.md`). Cite the sheet, and make these acceptance criteria: form approved by the user, triangles agreed, `check_model.py` without failure, seen in the test scene with the game's camera and, with a skeleton, the poses looked at. `game-artist` builds in place of the programmer, and `game-art-reviewer` reviews.
4. **Check the fit.** Does it contradict a pillar, a locked decision or the scope? Stop and use `game-change`.
5. **Research what matters**, in the current version and the code. Look at earlier versions only if the task touches something done there and the design documents do not explain it: `uv run ../game-maestro/scripts/project.py search "words" --root .` answers in a few lines. One `game-researcher` per question, all in the same message: how it works in the project today, how it is done in this engine version, and what players expect to see.
6. **Fill in the file.** "Done when" needs at least one item that can be tested alone, by an automated test or by playing:

   - Weak: "tower working well".
   - Strong: "Given a drone 5 m away, when it enters the range, then the tower shoots within 0.5 s".

7. **Take the tests of this task** from `test-plan.md`, if the version has one: the lines with its id under `Task`. They go into the plan, and `plan.py` rejects a plan that leaves one out.
8. **Choose the skill now** and record it under `skills:`. If it comes from another author: `uv run ../game-maestro/scripts/route.py search "subject" --engine unity`. Whoever builds does not search again.
9. If a decision belongs to the user, ask now, once. Decide and note the rest.
10. **Request the plan** from `game-planner`: `docs/versions/v0.1.0/plans/T012.md`, with what will be developed, how it will be, how it will be tested and the acceptance criteria, split into packages. Validate it with `uv run ../game-maestro/scripts/plan.py check`.

For a minimal change (color, number, text), the task file can have three lines (result, done when, evidence) and serves as the plan for a single programmer.

### 2. Build (doing)

1. **One task at a time**, with its packages in parallel. Small tasks that do not depend on each other can go together, each with its own plan, if the plans were checked in the same command. Ideas that come up go to `docs/improvements.md`, not into this task.
2. **Point of return:** commit before starting.
3. **Build by wave:** one `game-programmer` per package, the whole wave in the same message. The subject skill is under `skills:` in the package, and the programmer loads it.
4. **Close each wave:** read the reports, compile, run **once** what `testruns.py due` lists, record it, mark packages `done` and commit.
5. **First the simplest version that meets the acceptance criteria.** Improve later, if it fits.
6. Automated tests for pure rules (damage, economy, saving). For feel, playing is the test. `code-tests-unity` and `code-tests-unreal` explain which type fits.

### 3. Review (review)

Call `game-reviewer`, which did not see the construction: whoever built it sees what they meant to build. Defects go back to a programmer. Then run `uv run ../game-maestro/scripts/testruns.py due --moment task --root .`: it says which tests are worth repeating and which already passed on these same files. Send `game-tester` to check in the running game. For a medium or large task, or several together, do it as a round with `game-test-rounds`. What depends on feel goes to the user. The task passes when:

- [ ] Each acceptance criterion was tested **in the running game**, one by one.
- [ ] I tried to break it: two actions at once, zero resources, pause, target that vanishes, restarting the match.
- [ ] What worked before still works. One full loop was played, once per round and not per criterion.
- [ ] No new error in the Console or Output Log.
- [ ] No loose design numbers in code and no test leftovers.
- [ ] Only what the task asked for was touched.

Failed? Back to `doing` with the reason written down.

### 4. Close (done)

1. Under evidence: what was tested, how, and the screenshot, video or commit. If something could **not** be tested, for example because the editor was not connected, write that and leave it in `review`.
2. New decisions go to `docs/decisions.md`, one line, under their subject. A design document that no longer matches the game is updated now.
3. If players will notice, add a line to the next version in `CHANGELOG.md`.
4. Commit with the id: `T012 Tower shoots the nearest`.
5. Suggest a new conversation for the next task. The state is in the files, and the context starts clean.

## Reply to the user

What changed in the game, how to check it in one minute, what was left out and which task is next.

## Pitfalls

- **"Done" without running it.** Code that compiles is not a finished task.
- **Fixing something else along the way.** Two changes in one commit, and nobody knows which one broke things.
- **Writing "just this line" yourself.** The context fills up and the next decision gets worse. Send it to a programmer.
- **Stuck?** After three different attempts without progress, stop. Write what you tried, shrink the task or open a change.
