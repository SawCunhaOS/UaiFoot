# Working with subagents

All development goes through subagents. The main conversation **coordinates**: it talks to the user, hands out work, compiles, commits and closes the task file. It does not write game code, prototypes included.

**If you are already a subagent, this file is not for you.** Do your work directly, without calling others.

## Contents
- Who does what
- The workflow
- Work that is not code
- Skills are mandatory
- Lean code with ponytail
- Team size
- How to brief
- Parallel waves
- When things go wrong
- Without the subagents installed

## Who does what

| Subagent | Model | Does | How many |
|---|---|---|---|
| `game-researcher` | Haiku | One question: in the code, the docs or the web | 1 to 4 together |
| `game-planner` | Opus | The detailed document in `docs/versions/v0.1.0/plans/` | 1 per task |
| `game-programmer` | Sonnet, high effort | One package of the plan | 1 per package in the wave, up to 4 together |
| `game-reviewer` | Sonnet, high effort | Looks for defects in the result | 1, or 2 with different focuses |
| `game-tester` | Sonnet, high effort | Plays the running game and records what was seen | 1, because there is one open editor |
| `game-writer` | Sonnet, high effort | One version of the story, a scene or its lines, alone | 3 or 4 for options, 1 per scene for lines |
| `game-story-editor` | Sonnet, high effort | Reads the story without having written it and gives a verdict, or follows one thread looking for holes | 1, or 2 apart for something large. One per thread in `gd-plot-holes` |
| `game-artist` | Sonnet, high effort | One style option, or one group of pieces or sounds, alone | 3 for options, 1 per group after the style is approved |
| `game-art-reviewer` | Sonnet, high effort | Looks at the pictures without having made them, measures and gives a verdict | 1 |

**Names.** Each one has a name in `[agents]` of the configuration (`references/configuration.md`). Use it when talking to the user, with the role the first time. In the tool call, in the files and in `work.csv`, always the id.

**Why only two for art,** and not one per subject (light, interface, effects): what changes from one subject to another is the skill, which the request names. What cannot be the same person is who makes and who judges.

Antigravity does not accept model names, only tiers: the researcher uses `flash`; all the others use `pro`.

The gain comes from two things: research and packages run at the same time, and the main conversation does not fill up with code. Each subagent spends its own tokens, so the total may go up. What goes down is the wait.

## The workflow

For code. Story has its own, in `gd-story`: options, synopsis, scenes, reading, lines.

1. **Research.** Split what is unknown into independent questions. Call one `game-researcher` per question, **all in the same message**. One question is always the same: *what does the project, the engine or an installed package already have for this?* The cheapest code is the code that already exists.
2. **Plan.** Give `game-planner` the task file, the research answers and the path to `plan.py`. It writes **what will be developed, how it will be, how it will be tested and the acceptance criteria**, splits the work into packages and validates.
3. **Check the plan.** Run it yourself too:

   ```bash
   uv run scripts/plan.py check docs/versions/v0.1.0/plans/T012.md
   ```

   Read the design decisions, the acceptance criteria and the questions. Show the user the criteria in a few lines together with the questions, all at once. A bad plan multiplied by four programmers is four mistakes.
4. **Commit** what exists, as a point to return to.
5. **Build by wave.** One `game-programmer` per package in the wave, **all in the same message**, up to `team.max_programmers`. Wait for all of them.
6. **Close the wave.** Read the reports. Check `git status` for edits outside a package. Compile and run **once**, here, what `testruns.py due` lists, then `testruns.py report` with the results file. Nothing it covers changed? Do not run again. Set `status: done` and `used:` on each finished package in the plan. Commit with the id: `T012-P1 P2 Tower and projectile`.
7. **Next wave:** `plan.py check` shows what is left. Repeat.
8. **Review.** Call `game-reviewer` with the plan and the commit from before the first wave. Defects go back to a `game-programmer` with the reviewer's text. At most `team.review_rounds` rounds (3 by default); after that the problem is the plan.
9. **Test live.** `testruns.py due --moment task` says what is worth running. Send `game-tester` the criteria that need playing. For a medium or large task, or several together, open a round (`game-test-rounds`): cases, evidence, fixes between rounds, until one passes. Nothing else touches the editor meanwhile.
10. **Accept.** Tick each acceptance criterion with its evidence. What depends on feel belongs to the user. A criterion that could not be tested stays unticked, and the task stays in `review`.

## Work that is not code

Lines, scenes, art, prototypes and research of real places have no plan with packages, and that is where the team gets skipped. The order is short:

1. **Say who does it** before starting. Not using a subagent? One line to the user, with the reason: "I will change these two lines myself: it is only a word".
2. **Whoever makes it does not check it.** For any kind of work, always. The one who made it reads what they meant to write, not what is there.
3. **Scripts first, then someone who reads.** `lines.py` and `book.py` see the form. A name nobody has heard yet, a caption that gives the villain away, or a tip for something the player still cannot do, only a reader sees.
4. **Record it,** with who made and who checked:

   ```bash
   uv run scripts/work.py add "Lines of the harbor" --files docs/design/story/lines.csv --by "game-writer x2" --checked game-story-editor --root .
   ```

| Work | Who makes | Who checks |
|---|---|---|
| Change a color, a text or a number | You | You. No record needed |
| Lines or script of one scene | 1 `game-writer` | 1 `game-story-editor` |
| Of several scenes | 1 `game-writer` per scene, together | 1 `game-story-editor`, who reads everything in order |
| Two versions of the same thing | Whoever made each | 1 reader who receives them as A and B, **without knowing whose they are**, and chooses piece by piece |
| Style options | 3 `game-artist`, each with a different constraint | 1 `game-art-reviewer`, before the user chooses |
| Pieces, characters, icons, screens, mood of a scene | 1 `game-artist` per group, after the style is approved | 1 `game-art-reviewer`, with screenshots and `art.md` |
| Group of sounds, music | 1 `game-artist` per group | `game-tester` measures, and the user listens |
| Looking for plot holes | 1 `game-researcher` per 2 or 3 scenes copies the facts | 1 `game-story-editor` per thread |
| Playable prototype (`game-prototypes`) | 1 `game-programmer` | `game-tester` plays it. Then people do (`gd-playtest`) |
| Real places, history, prices, laws | 1 `game-researcher` per question | You open the source of what will be used |

`project.py status` lists lines, scenes and prototypes without a record, and in Claude Code and OpenCode a hook reminds you when a large change comes out without the team.

## Skills are mandatory

| Who | Uses | How it is checked |
|---|---|---|
| You, coordinating | `game-maestro`, then the skill of the step (`game-task`, `game-fix`...) | `project.py status` warns about work in progress without a chosen skill |
| Researcher | The skill of the subject, before the web | Cites its name as the source |
| Planner | `route.py search` for each package | `plan.py check` rejects an empty `skills:`, `none` without a reason and a name that is not installed |
| Programmer | Those of the package, plus the quality one of the language | `used:` is filled in by you from the report. A `done` package without it is rejected |
| Reviewer | The same as the programmer | Judges the code by their rules |
| Tester | `game-test-rounds` | The round only closes with evidence |
| Writer | `gd-story`, plus the one of the part: `gd-story-bible`, `gd-scene-script`, `gd-dialogue`, `gd-storyboard` | `story.py`, `lines.py` and `book.py check` |
| Story editor | `gd-validate-story`, or `gd-plot-holes` | Every problem names a scene or a line |
| Artist | `art-direction-3d` or `art-direction-2d`, plus the one of the piece. For sound, `audio-direction`, `audio-tools` and `audio-ambience` | The report says which rules of `art.md` were followed |
| Art reviewer | The same as the artist | Every problem names a picture and a place in it |

In Claude Code the installer also puts the fixed ones inside each subagent, so they do not depend on being remembered. In the others, the text of the subagent asks for it.

- **Fill in `used:`** only with what the report shows, with the rule that was applied. The programmer did not open one? Send the package back.
- **Exceptions:** the user said to do without; a question or chat; no skill for the subject, and then `none: reason`. A partner skill that is not installed is not an excuse: look for another.
- **Small change without a plan:** still one skill, in `skills:` of the task or fix file.

## Lean code with ponytail

`ponytail` is a partner skill by another author. It does not reliably start by itself when installed as a file, so the subagents load it by name:

| Who | Loads | For |
|---|---|---|
| Planner | `ponytail` | Refuse in the plan what does not need to exist |
| Programmer | `ponytail` | The smallest code that meets the package |
| Reviewer | `ponytail-review` | Point out what can go |
| You, when adopting or improving a game | `ponytail-audit`, `ponytail-debt` | The whole project, and the shortcuts left behind |

It does not count toward the two-skill limit. It does nothing for research, which is why the fixed question in step 1 exists. If it is not installed or `team.lean_code` is false, carry on without it. The user can turn it off by saying so.

## Team size

| Work | Research | Plan | Build | Review |
|---|---|---|---|---|
| **Minimal:** a number, a text, a color | None | The task file itself | 1 programmer | You check |
| **Small:** one or two files | 1, if in doubt | Planner, 1 package | 1 programmer | 1 reviewer |
| **Medium:** one feature with several parts | 2 or 3 | Planner, 2 or 3 packages | One wave or two | 1 reviewer |
| **Large:** a system or a milestone, always split into one-feature tasks | 2 to 4 | One planner per task, together | Waves mixing packages from several tasks | 1 per task |

A task holds one feature, so the parallel work comes from doing several small tasks at once. Check the plans together so the script finds conflicts between tasks and mixes their packages in the same wave:

```bash
uv run scripts/plan.py check docs/versions/v0.1.0/plans/T012.md docs/versions/v0.1.0/plans/T013.md
```

## How to brief

**Point to the source instead of retelling it.** A fact retold from memory goes wrong to several at once: in a real case, two writers received an ending that the script contradicted. Give the file and the section, and ask them to say so when the request and the file disagree.

Pass the exact files **and sections** of `docs/`, taken from `docs/INDEX.md`. "Read the design" makes each subagent pay for everything.

Brief and receive reports in `response.working_language` (English by default), then tell the user in theirs. A subagent starts from zero: it has not seen the conversation. Always send:

- **Researcher:** the question, the engine and version, where to look first and what is already known.
- **Planner, for a test plan:** the paths of `test-plan.md`, `planning.md` and `rounds.py`, the research and the task files of the version.
- **Planner:** the path to the task file, the full research answers, decisions the user already made, the full paths of `plan.py` and `plan-example.md`, and the document language.
- **Programmer:** the plan path, the package number and whether it is alone. *"Do package P2 of docs/versions/v0.1.0/plans/T012.md. Two others are working now, on P1 and P3."* Do not summarize the plan in the request: summary and plan can diverge.
- **Reviewer:** the plan path, the earlier commit, the result of the tests already run and whether it may compile.
- **Tester:** the round file or the criteria, the commit under test, the engine guide and the full path of `rounds.py`, which save to use and whether the user is in the editor.

In Claude Code, names carry a prefix when they come from the plugin: `game:game-planner`.

## Parallel waves

A wave is a group of packages that can run at the same time. `plan.py` computes it: it respects dependencies, separates packages that touch the same file and puts at most one editor package per wave.

- **Only one touches the editor.** An open Unity or Unreal is a single window, and scenes, prefabs and `.uasset` files cannot be merged later. Code can run alongside if that package does not depend on it.
- **An open editor recompiles on every saved file.** If a package is building a scene and recompiling gets in the way, move code packages to another wave.
- **Everyone works in the same folder.** A separate copy (worktree) forces Unity and Unreal to reimport everything and, in Claude Code, branches from the default branch instead of your work. Use one only if the user asks.

## When things go wrong

| Sign | Do |
|---|---|
| A programmer stopped: needs another file | Adjust ownership in the plan, validate again and resend |
| Wrong contract | Return to the planner with only that point. Do not let each one solve it their own way |
| Does not compile at the end of the wave | One programmer, alone, with the full error and the wave's file list |
| Edited outside the package | See what changed. If it affects someone else, undo only that part |
| Two reports contradict each other | Open the code. A report is what the author believes they did |
| The conversation dropped midway | Packages with `status: done` count. Run `check` and continue |

## Without the subagents installed

The installer puts them in `.claude/agents/`, `.opencode/agents/` or `.agents/agents/`. If they are missing:

- **There is a subagent tool:** use the general type, pick the model in the request (`haiku`, `opus`, `sonnet`), high effort if the tool accepts it, and include the role's rules from above.
- **There is none** (Claude on the web, for example): play the roles in sequence, in the same order. The plan file still pays off, and the review works better in a new conversation.
- **The model is not available on the account:** tell the user and continue with what exists. Do not switch silently.
