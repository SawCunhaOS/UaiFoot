---
name: game-milestones
description: "Splits a game into playable milestones and small tasks in the right order"
# full-description: Splits a game into playable milestones and small tasks in the right order, and closes each milestone with what was learned. Use when the user mentions epics, stories, backlog, breaking work into tasks, what to do first, sprints, planning the next stage, closing a stage or a retrospective of the game. Not for deciding what fits the time (gd-scope), doing one task (game-task) or choosing improvements to a published game (game-improve).
---

# Milestones and tasks

**Single goal:** turn the plan into playable pieces, in order, and learn from each one that ends.

- **Milestone** (`E01`): a set that leaves something new to play at the end. It does not exist on the fast track; the whole game is one milestone.
- **Task** (`T001`): **one feature**, small, tested on its own, that fits one work session.

## Research before writing

1. **How it works:** read `game.md`, or `scope.md`, `loop.md` and `architecture.md`. If the game has a story, the `## Scenes` table of `docs/design/story/story.md` too: one task per scene or per level, citing its script in `docs/design/story/scenes/`. A story divided by episode has the table in each `episodes/ID/episode.md`: one milestone per episode. A scene without a script goes through `gd-scene-script` first.
2. **How it is applied:** in finished tasks, see how long this type of thing took.
3. **What is expected:** what will an outsider be able to play when this ends?

## Team

`game-planner` details and the other subagents build (`../game-maestro/references/team.md`). If you are already a subagent, do the work directly. To move a milestone faster:

- Mark the tasks that do not depend on each other. One `game-planner` per task, in the same message.
- Check the plans together: `uv run ../game-maestro/scripts/plan.py check PLAN1 PLAN2`. Waves then mix packages from different tasks, never two on the same file.
- Plan at most the next 3. Plans age when the code changes.

## Plan

1. **First milestone: the whole loop, ugly.** One enemy, one tower, one route, winning and losing. Slicing by layer (all towers, then all enemies) leaves the game unplayable for weeks.
2. **Order the next ones** by risk first, then by value to the player.
3. **Create the files:** `uv run ../game-maestro/scripts/project.py new milestone "Name" --root .`
4. **Detail only the current milestone.** The others get one sentence. A task written months ahead will be rewritten.
5. **Break it into tasks of one feature each**, usually 3 to 10. If the title needs "and", it is two. If part of it can be tested without the rest, it is two. More than 10 means the milestone is too big: split the milestone, never merge tasks.
6. **Cover the three types** in each milestone: game (rules, content), editor (scene, lighting, camera) and base (saving, build).
7. **Mark dependencies** in `depends:` of each task (`depends: T001, T003`). The status does not suggest a task before the ones it waits for. What usually comes first: base and controls, then the rule, then the content with gray boxes, then final art and sound. Story scenes come after their script. A character made here is a row: still body, skeleton, first clips, clothes, other clips (`../art-tools-3d/references/meshmind.md`), and the mechanic is proven before with a gray one.
8. **Write the test plan of the version**, now that the tasks exist: load `game-test-rounds`. It decides what is tested, by whom, how often, and gives each task its tests. With fewer than 3 tasks, their own criteria are enough. `project.py status` asks for it and does not move on to the next task without it.
9. **Last task of every milestone:** make the build and test it with someone.

### Example

Milestone `E01 One playable route`:

| Task | Visible result |
|---|---|
| T001 Drone follows the route | A cube goes from the start to the base |
| T002 Tower shoots the nearest | The drone disappears after a few shots |
| T003 Base with health and defeat | The match ends when the base falls |
| T004 Scrap buys a tower | There is a choice between spending and saving |
| T005 Build and test with 3 people | Playtest notes |

## Check before building

This check avoids discovering a hole midway:

- Every essential item in the scope is in some milestone.
- Every task serves an item in the scope. If not, it leaves.
- Each milestone ends playable on its own.
- No task depends on one that comes later.
- Every task says how it is tested alone.
- Technical risks are in the first ones.

## Close a milestone

1. Run a `regression` round with `game-test-rounds`: the tasks passed one by one, and together they break. This is when the slow tests run: `uv run ../game-maestro/scripts/testruns.py due --moment milestone --root .`
2. Unfinished task: move it to another milestone or cancel it, with a reason. Do not leave it open in a closed milestone.
3. Fill in the closing section in three lines: what worked, what got in the way, what the next one changes.
4. Choose **one** process change to try. A list of ten lessons changes nothing.
5. What became a rule goes to `architecture.md`, `CLAUDE.md` or `AGENTS.md`. A lesson left only in the closing is lost.
6. Compare planned with actual and adjust `scope.md` if the gap is large.
7. If something learned breaks the plan, open a `game-change`.

## Pitfalls

- **Pure infrastructure milestone.** If nobody can play anything new, join it with something visible.
- **Meetings and ceremony.** For one person, closing a milestone takes 15 minutes.
- **A task called "improve the game".** Without a visible result, it never ends.

## Next

Approved prototype? Its handoff table becomes tasks: `game-prototypes`.

`game-task` for the first in line. When testing a point of the game starts to take more than a minute of playing, a small task with `game-debug-tools`.
