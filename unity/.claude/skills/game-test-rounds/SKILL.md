---
name: game-test-rounds
description: Researches testing patterns, writes the test plan of a version (what, who, when, where) and runs live rounds on the running game, by the AI, the user or both, with evidence and defects recorded, until one passes. Use when the user mentions testing the game live, a test plan, a test round, who tests what, QA, noting problems while playing (F8 panel), smoke, regression or exploratory testing, "play it and see if it works", checking acceptance criteria in the running game or testing a build before release. Not for whether the game is fun (gd-playtest), automated test code (code-tests-unity, code-tests-unreal) or repairing one defect (game-fix).
---

# Test rounds on the running game

**Single goal:** know what will be tested and by whom, then find out what breaks while the game runs, round after round, until one passes.

A round is a short list of cases on **one** build. Nothing is repaired during a round: repairs come between rounds, and the next one proves them.

**Team:** you coordinate, `game-researcher` (Haiku) researches, `game-planner` (Opus) writes the test plan and `game-tester` (Sonnet) plays and records, one at a time, because there is a single open editor. Defects go to `game-fix`. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do only what was asked.

## The test plan of the version

One file per version, `docs/versions/v0.1.0/test-plan.md`. Make it as soon as the version is split into tasks (`game-milestones`), and again only when the version's content changes. A small fix does not need one.

1. **Research**, with one `game-researcher` per question, all in the same message: how this project already writes tests, what the engine offers, what usually breaks in this genre and in what this version changes. The questions and the known patterns are in `references/planning.md`.
2. **Create the file.** `uv run ../game-maestro/scripts/rounds.py plan --root .` brings the tests of the previous version.
3. **`game-planner` fills it in**, with the research, the tasks of the version and `references/planning.md`. A story scene brings its tests ready in the "what if the player" table of `docs/design/story/scenes/`. Each test says what, risk, type, **who** executes it, **when**, how, what is expected, **where** it is written down, how fast it is, which files it covers and which task it belongs to.
4. **Check:** `uv run ../game-maestro/scripts/rounds.py check-plan --root .` refuses a test without an owner and shows how many each one has.
5. **Show the user** how much work is theirs and what will not be tested.
6. **Distribute.** `automatic` tests become part of the task under `Task`, written by `game-programmer` with `code-tests-unity` or `code-tests-unreal`. `live` ones enter the rounds. `playtest` ones go to `gd-playtest`.

## Do not repeat in vain

`T` is `../game-maestro/scripts/testruns.py`. It remembers which files each test passed with, and answers before every run:

```bash
uv run T due --moment wave --root .        # wave, task, milestone or release
uv run T report results.xml --root .       # Unity XML or Unreal JSON
uv run T heavy --root .                    # the heaviest, by measured time
```

**Slow is whatever has to run the game, its interface or a screen.** No exception and no guess: every live test, every PlayMode or Functional Test, plus the automated ones marked as slow. Fast is the automated test that does not open the game.

| | Runs | Waits |
|---|---|---|
| **Nothing it covers changed** since it passed | Never, except on the packaged game before release | - |
| **Fast**, and something changed | At every wave | - |
| **Slow**, and something changed | Once per `team.slow_tests_days` (1 day), at the end of a milestone and before release | In between |
| **High risk**, and a file it covers changed | With the task, even if slow | - |
| **Failed last time** | Until it passes | - |

- `auto-fast` and `auto-slow` are the automated tests, recorded by `report`. The first guess is the mark in the code; the measured time corrects it: from 2 seconds up, the script asks for the slow mark. It uses the median of the last 5 runs.
- Live tests are recorded by `rounds.py result`. Pass `--seconds` to know how long the next round will take.
- Opening the game is the expensive part. Gather in one session the live criteria of the small tasks built together.
- `rounds.py new --test-plan` leaves out what does not need repeating and says so. `--all` brings everything.
- **One run serves everyone.** Programmer, reviewer and tester do not run the suite again on the same files.
- A test the user asks for always runs.

## Who tests what

| Who | Good for |
|---|---|
| **`ai`** | Rules, numbers, states, restart, saving, errors in the log, screens that open, repeating the same case many times |
| **`human`** | Feel, timing, sound, readability, control in the hand, headset, fun, and anything the AI could not press |

The user may be playing at the same time, on a packaged build or another machine, never in the editor the AI is using. **An AI round is not a playtest:** it says whether the game works, not whether it is good.

## Kinds of round

| Kind | When | Cases |
|---|---|---|
| `smoke` | New build, before anything else | Only the four basic ones |
| `feature` | A task or a few small ones finished | The acceptance criteria that need playing |
| `regression` | After fixes, or a change in a shared system | Every recent fix and what sits near it |
| `explore` | Nobody knows what may break | One mission and 20 to 30 minutes |
| `release` | Before publishing | Packaged build, start to finish, old save |

A minimal or small task does not need a round file: the tester checks its criteria and the evidence goes into the task file. Open a round for a medium or large task, several tasks together, a milestone or a version.

## The round

`P` is `../game-maestro/scripts/rounds.py`, called with `uv run`. The files stay in `docs/versions/v0.1.0/rounds/`.

1. **Prepare.** Commit, compile and confirm that the automated tests pass, running only what `testruns.py due` lists. A round on code that does not compile is wasted. Write down the commit: it is the build under test.
2. **Protect the saves.** Copy the user's save folder and use a separate test save. Never use real accounts, purchases or online services in production.
3. **Create.** The four basic cases come in by themselves, and `--plan` brings the acceptance criteria that are not automatic:

   ```bash
   uv run P new "Tower shoots" --kind feature --build a1b2c3d --plan T012 --root .
   uv run P add R01 --who human --from explore --steps "Play three waves with sound" --expected "The shot and the hit are easy to tell apart" --root .
   ```

   `--test-plan` brings the live tests that the version's plan marks for this kind of round. At most 15 cases. Ideas in `references/cases.md`. Fill in the goal and the setup.
4. **Show the user** in a few lines: the goal, the cases, which ones are theirs and whether you will take over the editor. Wait only if something is theirs or the editor is in use.
5. **Run the `ai` cases.** Call `game-tester` with the round path, the case numbers, the engine guide (`references/unity.md` or `references/unreal.md`) and the full path of `P`. Basic cases first: if one fails, stop the round.
6. **Run the `human` cases** with the user, one at a time: what to do, what to observe, then wait. Record what they say they saw, in their words. Do not suggest the answer.
7. **Record every result** right away, with what was seen:

   ```bash
   uv run P result R01 K5 pass --evidence "HP 100 to 80 at 0.4 s, .skills-jogo/evidence/R01/K5.png" --root .
   uv run P result R01 K6 fail --evidence "Log line 212: NullReferenceException in Tower.Sell" --fix C004 --root .
   ```

   `blocked` means it could not be tested. Say why. It never counts as passed.
8. **Sort the failures.** Is it already recorded? Otherwise create the file with `project.py new fix`, with severity and the steps. Repeat the failing case once before recording: a defect that happens 1 time in 5 is written "1 of 5".
9. **Repair between rounds** with `game-fix`, blocker and high first. Leave the fix in `review`: it closes when it passes in the next round.
10. **Next round:** `uv run P next R01 --build b2c3d4e --root .` repeats what did not pass and the quick basic cases. Playing to the end comes back only after a `blocker` or `high` fix, or in a `release` round. **Add what sits near the repair**, because that is where a fix breaks something else.
11. **Close:** `uv run P close R02 --root .` accepts only if the round passed.

`uv run P check R01 --root .` shows at any time what is missing and the next step. `project.py status` shows it too.

## When it passes

- Every case passed, or failed only with a `medium` or `low` defect recorded for later.
- No case missing and none `blocked`.
- After 3 rounds in a row without passing (`team.test_rounds`), stop and talk to the user: the plan or the scope may be the problem. `--more` only with their yes.

## Notes while playing, in the editor or in the compiled game

In Unity, the user can press **F8** in the running game and write the problem. It becomes a fix in `docs/`, with image, scene, commit and log, without the AI open. Offer it when the user is going to play: `references/notes-panel.md` has the installation and what to do with the notes. In Unreal it does not exist yet: the user tells you in the conversation and you record it.

## Without a connected editor

If there is no connection (`game-tools` sets it up), do not pretend. Change the `ai` cases to `human` and guide the user through them, or mark them `blocked`. Reading the code is a review, not a live test.

## Reply to the user

How many passed, failed and were blocked, the most serious failure with its evidence, and the next step. Say clearly what was **not** tested.

## Check

- Every `pass` says what was seen, not "ok".
- The build recorded is the one that was tested. If the code changed midway, it is another round.
- The editor is as it was: Play stopped, settings restored, the user's save back.
- Evidence files are in `.skills-jogo/evidence/`, outside git. Copy only what matters into the task or the fix.

## Pitfalls

- **A frozen game looks alive in a screenshot.** First prove that time is moving.
- **Repairing in the middle of the round.** The cases before the repair were tested on another game.
- **Calling the function instead of pressing the button.** It proves the rule and hides that the button is covered.
- **Testing only the editor.** Packaged games drop code, change quality and speed. Release rounds use the package.
- **Changing the expected result to match what happened.** If the expectation was wrong, correct the plan and say so.

## References

- `references/planning.md`: research questions, testing patterns, who does what and an example of a plan. Read before the test plan.
- `references/notes-panel.md`: the F8 panel for Unity.
- `references/unity.md`: entering Play, proving that it runs, input, capture, log and packaged build in Unity.
- `references/unreal.md`: the same in Unreal.
- `references/cases.md`: case ideas by genre, exploration missions and test commands inside the game.

## Skills to combine

`game-task`, `game-fix`, `game-release`, `gd-playtest`, `code-tests-unity`, `code-tests-unreal`. In Unity, `using-unity` (unity-cli, unity-pipeline). In Unreal, `unreal-mcp` and, on Windows, `ue-run`.
