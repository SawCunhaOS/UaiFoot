---
name: game-fix
description: Handles a game defect from report to proven fix, with severity, reproduction, cause, correction and a check that keeps it from returning. Use when the user, in any language, mentions a bug, error, freeze, crash, "stopped working", exception, a problem reported by a player, C001 or a hotfix. Not for an unbalanced or boring game (gd-balancing, gd-difficulty), a new request (game-task) or a general slowdown without a defect (code-performance).
---

# Fixing a defect

**Single goal:** stop the defect at its cause, and prove it.

## Team

Subagents do the work, you coordinate (`../game-maestro/references/team.md`). If you are already a subagent, follow the steps directly.

- **Unknown cause:** one `game-researcher` per hypothesis, all in the same message. Each looks for evidence for and against, changing nothing.
- **Cause found, small fix:** one `game-programmer`, with the fix file as the plan: cause, correction, a test that fails without it.
- **Fix that touches several systems:** `game-planner` first, in `docs/versions/v0.1.0/plans/C003.md`.
- **Before closing:** `game-reviewer`, with the question "does this treat the cause or hide the symptom?".

One defect per file. A report with three defects becomes three fixes, each reproduced and tested alone.

## Steps

1. **Record it:** `uv run ../game-maestro/scripts/project.py new fix "Name" --root . --severity high`. The name says what happens ("Drone goes through the wall"), not the guessed cause.
2. **Classify it:**

   | Severity | When | Response |
   |---|---|---|
   | `blocker` | Cannot play, freezes, loses progress | Everything stops |
   | `high` | Hurts many people, no workaround | Before the next task |
   | `medium` | Hurts, but has a workaround | Next version |
   | `low` | Detail | Join it to a nearby change |

3. **Reproduce the defect.** Note version, platform and steps. Without reproducing it, there is no way to know it was fixed. Cannot? Ask for a recording, log or save file, and add logging at the suspect point.
4. **Reduce:** smaller scene, fewer objects, fewer steps. What remains points to the cause.
5. **Ask what changed.** If the suspect part was built in an earlier version, `uv run ../game-maestro/scripts/project.py search "words" --root .` finds its file without opening the rest. Did it work before? Find the commit with `git bisect`.
6. **Crash, or only in the packaged game?** Unreal: `../code-quality-cpp/references/crashes.md`. Unity: `../code-quality-csharp/references/il2cpp.md`.
7. **Research:** the exact error message, the engine version and the official issue record (Unity Issue Tracker, Unreal forums). It may be an engine defect.
8. **Choose the skill** of the subject with `route.py search` and write it in `skills:`. It is mandatory: whoever repairs follows its rules.
9. **Find the cause, with proof.** Separate what you saw from what you think. One test that should fail if the hypothesis is right is worth more than three changes in the dark.
10. **Fix the cause with the smallest change.** A null check that hides the error is not a fix; sometimes it is an acceptable patch, and then record it as a patch.
11. **Look for siblings:** the same mistake elsewhere in the code.
12. **Prove it:** repeat the original steps and what sits near the fix. Play one full loop only for `blocker` and `high`: the others wait for the next round. For a pure rule, create a test that fails without the fix.
13. **Came from a test round?** Leave it in `review`. The next round (`game-test-rounds`) repeats the case, and passing there is the evidence.
14. **Close it:** cause, fix and evidence in the file, a line in `CHANGELOG.md`, commit with the id.

States are the same as a task's: `backlog`, `ready`, `doing`, `review`, `done`.

## Notes from the F8 panel

Fixes with `source: panel` were written by the user in the middle of the game. Before starting, merge repeats and fill in what is missing: `../game-test-rounds/references/notes-panel.md`.

## Urgent fix in a published game

1. Start from the **published version**, not from work in progress. The fix file goes to the current version, and the release gets its own folder: `docs/versions/v1.2.1/release.md`, listing the fix id.
2. Only the fix, nothing else.
3. Tell players where they already talk: what it is, the workaround, when it ships.
4. Test with a **real save file** from the published version.
5. Publish with `game-release`, raising the last number (1.2.0 to 1.2.1).
6. Bring the fix into the work in progress. This is the most forgotten step, and the defect returns in the next version.

If the fix will take long, going back to the previous version may be better. First check that the new save opens in the old version.

## Check

- The reported steps no longer show the defect, in the build and not only in the editor.
- The cause is written in one sentence that explains **all** symptoms.
- No new error in the Console or Output Log.

## Pitfalls

- **It went away by itself.** It did not. Leave it in `backlog` with what is known.
- **Fixing five things together.** One fix, one commit.
- **The defect is in the design.** If the rule works as written and the result is bad, the path is a `gd-` skill or `game-change`.

## Code skills to combine

`using-unity` (fix-3d-physics-collisions, unity-pipeline, analyze-profiler-captures), `ue-testing-debugging`, `physics-tuning`.
