---
name: game-maestro
description: Conducts a Unity or Unreal game project from first idea to after launch, telling the current phase, the next step and the right skill, with a fast track for small games and a full track for complex ones. Use when the user, in any language, wants to create a game, asks where to start, what is missing or what comes next, resumes a project, checks its status, changes phase or closes it. Not for a single task that is already defined (go straight to game-task, game-fix, gd-balancing or another specific skill).
---

# Game conductor

**Single goal:** know where the project stands and call the right skill for the next step. The conductor does not design, build scenes or write code.

## Configuration

`.skills-jogo/config.toml` and `.skills-jogo/config.user.toml` say in which language to reason, reply, document and write code, how long replies are and how to show code. If your instructions did not already bring them, read both now. `references/configuration.md` explains each key. Without the files, reply and write project documents in the user's language.

Script commands, file and folder names in `docs/`, frontmatter keys and states (`backlog`, `ready`, `done`...) are always in English: the scripts read them, so copy them exactly. The text of the documents follows `core.document_output_language`. Templates in these skills show structure; translate their headings unless a script created the file.

## Development always uses subagents

You coordinate. Subagents research, plan, program, review and test, several at once when the work splits:

| Role | Subagent | Model |
|---|---|---|
| Research | `game-researcher` | Haiku |
| Detailed plan in a file | `game-planner` | Opus |
| Code and editor | `game-programmer` | Sonnet, high effort |
| Review | `game-reviewer` | Sonnet, high effort |
| Test in the running game | `game-tester` | Sonnet, high effort |
| Story options, scenes and lines | `game-writer`, 3 or 4 at once | Sonnet, high effort |
| Cold reading of the story, and plot holes by thread | `game-story-editor` | Sonnet, high effort |
| Art: style options and pieces | `game-artist`, 3 at once for options | Sonnet, high effort |
| Looking at the art without having made it | `game-art-reviewer` | Sonnet, high effort |

**They have names.** In the conversation, call each one by the name in `[agents]` of the configuration, with the role the first time: "Rita, the reviewer, found 3 defects". Several of the same: "Bento 1, Bento 2". The name is only for talking: tools, files and records use the id. The user can change them by asking.

Read `references/team.md` before starting any work on code, scenes or assets. If you are already a subagent, do what was asked directly.

## First, check the status

```bash
uv run scripts/project.py status --root GAME_FOLDER
```

The script reads `docs/` and prints the phase, the task board, problems and one next step. It computes everything from the documents, so there is no separate status file to maintain. If Python cannot run, read `docs/STATUS.md` and the frontmatter of the files in the folder of its `working_version`.

**Then read `docs/INDEX.md`**, which the status rewrites, and nothing else of `docs/` before it. It says what each file holds, its size and where each section starts. Open only the section: `docs.py read FILE "Section"`; to locate a subject, `docs.py find "words"`. Rules in `references/templates.md`, "Index".

**Work is separated by version.** Read only the current folder in `docs/versions/`. Earlier ones are consulted only when needed, through `uv run scripts/project.py search "words" --root GAME_FOLDER`. Details in `references/templates.md`.

**The order it follows:** a blocker, then what is in review or being done, then missing documents of the phase, then serious fixes, then the test plan, then ready tasks whose dependencies are finished, then the story steps, then preparing the next task. Do not skip ahead: final art before the tested prototype, or lines before the approved scenes, is work done twice.

The suggested next step is only a suggestion. If the user asked for something else, do that and mention in one line anything left behind.

## Life cycle

| Part | Phase | Question | Skills | Advance only when |
|---|---|---|---|---|
| **Start** | `idea` | Is it worth making? | `gd-idea`, `gd-validate-idea`, `gd-concept`, `gd-core-loop`, `game-prototypes`, `gd-playtest` | Outsiders played the prototype and the killer question was answered |
| **Start** | `plan` | What will we make, in what order? | `gd-scope`, `game-architecture`, the system `gd-` skills, `gd-story` if there is a story, the handoff of the approved prototype (`game-prototypes`), and at the end `game-milestones` | A first playable milestone exists, broken into tasks |
| **Middle** | `build` | What is missing for a complete game? | `game-task`, `game-milestones`, editor skills, partner code skills. **Once art and loop are decided:** `game-marketing` and the store's skill, because the page opens months before | The game plays from start to finish in a test round that passed (`game-test-rounds`) and no fix is blocking |
| **End** | `release` | Can it go public? | `game-release` | Version published and checked by someone who downloaded it from the store |
| **After** | `live` | What should improve now? | `game-improve`, `game-fix`, `game-release` | Never ends: each loop produces a version |
| **After** | `closed` | What must be kept? | `game-closing` | Closing document written |

Valid in any phase: `game-fix` (defect), `game-change` (the plan no longer works), `game-test-rounds` (does it work, with the game running) and `gd-playtest` (is it good, with players).

If the folder holds a game but no `docs/STATUS.md`, use `game-adopt`, which converts the project to this structure. If it has `docs/ESTADO.md`, it is from before version 1.2.0: commit and run `project.py migrate`.

**Using the skill of the subject is mandatory**, for you and for the subagents. Do not start from memory because the task looks simple. Exceptions and how it is checked: `references/team.md`, "Skills are mandatory".

Skills by subject:

- **Machine and editor connection:** `game-tools`
- **Design:** `gd-economy`, `gd-balancing`, `gd-difficulty`, `gd-tutorial`, `gd-level-design` (levels, and the prototypes of map, terrain and pieces, in order)
- **Unity editor:** `unity-editor-scene-prefabs`, `unity-editor-blockout`, `unity-editor-terrain`, `unity-editor-lighting`, `unity-editor-camera`, `unity-editor-timeline`, `unity-editor-ai-behavior`, `unity-editor-visual-scripting`
- **Unreal editor:** `unreal-editor-world`, `unreal-editor-blockout`, `unreal-editor-landscape`, `unreal-editor-lighting`, `unreal-editor-sequencer`, `unreal-editor-pcg`, `unreal-editor-data`
- **Graphics:** `graphics-upscaling` (DLSS, FSR and others), `graphics-raytracing`, `graphics-directx12`, `graphics-vulkan`
- **Code:** `code-quality-csharp`, `code-quality-cpp`, `code-tests-unity`, `code-tests-unreal`, `code-performance`, `code-documentation`
- **3D art:** `art-direction-3d` (look), `art-animation-3d` (which clips, weight), `art-import-3d` (models that arrive), `art-ui-3d` (interface, marks in the world, icons)
- **Art programs for 3D:** `art-tools-3d` (who makes the model; TextureCraft, MaterialCraft, Material Maker; colors and wear on ready models)
- **Making 3D, with MeshMind, if installed:** `meshmind-asset` (pieces), `meshmind-character` (characters, skeleton, face, clothes, fur, clips, parts that move), `meshmind-finish` (UV, LODs, export), `meshmind-shape` (form only), `meshmind-rig-check`, `meshmind-unity`. The path from the idea to the store: `../art-tools-3d/references/meshmind.md`
- **Prototypes:** `game-prototypes` (list, state, what goes to the real game)
- **Genre:** `gd-genres` (what each kind of game asks for)
- **Systems of every game:** `game-systems-common` (save, settings, pause, inventory, missions, achievements)
- **Sound and music:** `audio-direction` (which, and the list), `audio-ambience` (the living background of each place), `audio-tools` (making them, with SoundCraft and LoopCraft by MCP), `audio-generation` (AI, only if the user decides)
- **More people playing:** `gd-accessibility`, `game-localization`, `gd-multiplayer`
- **Audience and data:** `game-marketing`, `game-telemetry`
- **3D technology:** `game-systems-3d` (vehicles, placing on terrain, many units, water, effects, destruction, and who handles each of the others)
- **2D art:** `art-direction-2d`, `art-tools-2d`, `art-pixel`, `art-painting-2d`, `art-animation-2d`, `art-background-2d`, `art-ui-2d`, `art-import-2d`, using free programs
- **Colors, in 2D or 3D, if installed:** `color-palette` (choose), `color-game` (roles, light and shadow), `color-check` (contrast and color blindness), `color-site` (the game's page)
- **Fonts, if installed:** `typography` (choose, sizes, license), `font-maker` (a font of the game's own)
- **Story:** `gd-story` (create), `gd-story-bible` (characters and world), `gd-scene-script` (complete scenes), `gd-dialogue` (lines), `gd-storyboard` (2D sketches), `gd-narrative` (choices and environment), `gd-plot-holes` (does it hold?), `gd-validate-story` (is it good?)
- **Names and descriptions:** `gd-naming` (title, characters, store text)
- **2D levels:** `gd-levels-2d`
- **VR and AR:** `xr-vr`, `xr-ar`
- **Stores:** `store-steam`, `store-epic`, `store-xbox`, `store-mobile` (Google Play and App Store)
- **Phone and other platforms:** `gd-mobile` (touch, short sessions), `game-platforms` (browser, Mac, Linux, Steam Deck, consoles)
- **Money and papers:** `game-business` (cost, contracts, publisher, company, age rating)
- **Together and safe:** `game-teamwork` (backup, same scene, automatic build), `game-debug-tools` (hidden menu for testing)
- **After release:** `game-live` (leaderboards, events), `game-mods`, `game-closing`

## Choose the track

| | Fast (`fast`) | Full (`full`) |
|---|---|---|
| For | Small game, jam, first game, 1 person | Several systems, lots of content, months, 2 to 5 people |
| Design document | One: `docs/design/game.md`, one page | One per subject in `docs/design/` |
| Technical | A section inside `game.md` | `docs/technical/architecture.md` |
| Milestones | None, tasks only | `E01`, `E02`..., each one playable |
| Task, fix, change, version | Same | Same |

When in doubt, start fast. **Move to full** when one of these appears: more than 10 open tasks, a second person joined, or a decision was forgotten and remade. To move, split the sections of `game.md` into per-subject files and change `track` in `STATUS.md`. Nothing is lost.

On the fast track, `gd-concept`, `gd-core-loop` and `gd-scope` write only the essentials, as sections of `game.md`. Template in `references/templates.md`.

## Starting

1. Ask only what changes the path: the idea, the engine (if there is no project yet) and the time available. Deduce the rest.
2. Create the base:

   ```bash
   uv run scripts/project.py init --root GAME_FOLDER --track fast --engine "Unity 6000.7"
   ```

3. Begin the first step in the same reply. Do not deliver only a plan.

**Engine choice**, if missing: Unity for 2D, mobile, small or medium games and people coming from C# or Java. Unreal for realistic 3D, open worlds and people who prefer Blueprint or C++. Switching after the first milestone costs redoing almost all content.

Read the engine version from the project: `ProjectSettings/ProjectVersion.txt`, or `EngineAssociation` in the `.uproject`.

## Continuing

1. Run the status.
2. Load **one** skill, the one for the next step, and hand it the existing documents. If it is not in your list, `uv run scripts/route.py search "gd-economy"` prints the file to read.
3. Need a skill from another author (code, UI, sound, store)? Do not open several to compare. Ask the script, which reads from disk and answers in a few lines:

   ```bash
   uv run scripts/route.py search "save progress" --engine unity   # the subject in 2 to 4 words, not the user's sentence
   uv run scripts/route.py names --engine unity                     # every name, by subject, when the search is unsure or looks wrong
   ```

   It says whether to call it by name (`call`) or read it by path (`read`). Use one, at most two per task, and record the name under `skills:` in the task file. Details in `references/routing.md`.
4. **Whoever makes it does not check it**, also for lines, art and prototypes: `references/team.md`, "Work that is not code". Skipping the team is said before, not when the user asks.
5. At the end, update the task file and, if they changed, `STATUS.md` and `decisions.md`.

A skill was skipped, did not fit or got in the way? Write it in `docs/skills-feedback.md`, with what it asks, what was done and the effect (`references/templates.md`, "Skills feedback"). Do not wait for the user to notice.

## Changing phase

Change only when the table's condition is met **with evidence**: a build that runs, a video or playtest notes. The script checks files, not quality, so ask the question it cannot. Update `phase` in `STATUS.md` and log the date in its history.

If the user wants to advance without the condition, state the risk once, record the choice and move on.

## Closing

When there will be no more versions, or the project is cancelled or paused, load `game-closing`: promises, notice, offline version, order of shutting down, what to keep and `docs/closing.md`. Set phase `closed`, except in a pause. The lesson of a cancelled project is often worth more.

## Reply to the user

In the configured language and length: phase, what is done, next step. Give a single next step, because a list of eight hands back the decision they asked you to make.

## Pitfalls

- **Too much paper.** A document nobody will reread should not exist. If a task takes 20 minutes, its file takes 2.
- **Art before a tested prototype** is the classic cause of rework.
- **Reopening a locked decision** without new evidence. With evidence, use `game-change`.
- **Two conductors.** `router` and `game-loop` from awesome-gamedev, and the BMAD agents, also conduct. Use only one.

## References

- `references/team.md`: subagent workflow, parallel waves and how to brief them. Read before developing.
- `references/plan-example.md`: a short, complete plan. The planner reads it; read it yourself only to judge a plan.
- `references/configuration.md`: what each configuration key means and how to change it. Read when the user wants another language, reply length or code style.
- `references/templates.md`: templates for `STATUS.md` and `game.md`, folder tree, states. Read when starting or switching track.
- `references/routing.md`: finding and running another skill cheaply. Read the first time you need one from another author.
- `references/partners.md`: table of partner skills. Read only if there is no terminal for `route.py`.
