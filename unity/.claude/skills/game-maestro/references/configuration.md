# Project configuration

Two TOML files, in the style of BMAD:

| File | Holds | In git |
|---|---|---|
| `.skills-jogo/config.toml` | What is the same for everyone: documents, code, team | Yes |
| `.skills-jogo/config.user.toml` | What belongs to one person: name, language, how to answer | No |

Order, strongest first: what the user asks in the conversation, `config.user.toml`, `config.toml`, the defaults below. With no files, reply in the user's language and use the defaults for the rest.

## Contents
- How to apply each key
- Languages in practice
- Diagrams
- Changing it

## How to apply each key

| Key | Default | Means |
|---|---|---|
| `core.user_name` | empty | What to call the user. Use it rarely |
| `core.communication_language` | Português (Brasil) | Everything the user reads in the conversation: replies, questions, summaries |
| `core.document_output_language` | Português (Brasil) | Text of the files in `docs/` and `CHANGELOG.md`, headings included. Folder names, file names, keys and states are always in English |
| `core.user_skill_level` | `intermediate` | `beginner`: define each engine term and give every click. `intermediate`: explain only what is unusual. `expert`: decisions and trade-offs, no basics |
| `response.working_language` | English | Reasoning, web searches, briefs to subagents and their reports |
| `response.length` | `short` | `short`: a few lines. `normal`: up to a page. `detailed`: whatever the subject needs |
| `response.show_code` | `excerpt` | `none`: say which file changed. `excerpt`: only the lines that matter. `full`: the whole changed method or file |
| `response.explain_code` | `why` | `none`: no explanation. `why`: the reason behind the choice. `step-by-step`: what each part does |
| `code.identifier_language` | English | Names of classes, methods, variables and new code files |
| `code.comment_language` | English | Comments in code |
| `code.test_language` | English | Test names, messages and test data that is not player text |
| `code.diagram_language` | English | Text inside diagrams, even in a document written in another language |
| `code.comments` | `why` | `none`; `why`: only what the code cannot show; `all-public`: also document every public member |
| `code.diagrams` | `systems` | `none`; `systems`: a diagram when the plan creates a system or changes how parts talk to each other; `always`: in every plan |
| `code.commit_language` | English | Commit messages |
| `code.game_text_language` | project | Text the player reads. `project`: follow the game's own languages (below). A language name forces that one |
| `team.max_programmers` | 4 | Ceiling of programmers per wave, 1 to 4 |
| `team.review_rounds` | 3 | Rounds with the reviewer before going back to the plan |
| `team.test_rounds` | 3 | Test rounds in a row without passing before stopping to talk to the user, 1 to 10 |
| `team.slow_tests_days` | 1 | How many days a slow test may wait after a change, 0 (never waits) to 30. The end of a milestone and the release always run them |
| `team.lean_code` | true | Load the `ponytail` skills, if installed |
| `skills.list` | `short` | Only the installer reads it |
| `skills.partners` | `latest` | Only the installer reads it. `latest`: the newest version each author published. `checked`: the version this set verified. A package with a minimum version (MeshMind, 0.5.0) stays out until that version exists |
| `audio.generative` | `ask` | Sound, music and voice made by an AI generator. `ask`: only after the user decides, with cost, license and store declaration on the table (`audio-generation`). `no`: never. `effects`: only effects and ambience, with music and voice from people. `yes`: all. `audio.py check` refuses what is outside it, and also while it is `ask`. With `effects` or `yes`, the installer brings the ElevenLabs skills |
| `art.models_3d` | empty | Who makes the 3D models: `meshmind`, bought, or an artist. Empty: ask once and write the answer |
| `art.generative_3d` | `ask` | 3D made by AI, with the `neural_*` tools of MeshMind. `ask`: the user decides first, knowing that the store asks for it to be declared. `no`: never. `rig`: only skeleton and movement. `yes`: also a model from pictures |
| `art.draw_2d` | empty | Program for drawing and painting (`art-tools-2d`). Filled: use it, and do not suggest another without a reason. Empty: ask once, when the first piece needs it, and write the answer |
| `art.vector` | empty | The same, for icons and logo |
| `art.textures_3d` | empty | The same, for painting textures on ready models (`art-tools-3d`) |
| `art.materials` | empty | The same, for materials that repeat (`art-tools-3d`) |
| `art.sources` | `art` | Folder of the editable originals. Only exported files go to the engine |
| `art.palette` | `docs/design/art/palette.json` | The approved colors. `textures.py` reads them; without the file, it reads the tables of `docs/design/art.md` |
| `mcp.meshmind` | true | Only the installer reads it: turns on the MeshMind server (modeling with Blender) in each agent |
| `mcp.artcraft` | `texturecraft, materialcraft` | Only the installer reads it: the ArtCraft programs to connect, separated by commas. Each one enters if it is installed on the computer. Empty: none |
| `hooks.resume` | true | When a conversation opens, resumes or is compacted, the project status arrives by itself |
| `hooks.git` | true | Subagents of this set cannot run git commands that change the folder, and a forced push asks the user |
| `hooks.publish` | true | Asks before a release, a version tag or a store upload |
| `hooks.check` | true | At the end of a reply, checks the story and plan files that changed and returns the errors once |
| `hooks.index` | true | Keeps `docs/INDEX.md` up to date, also right before a commit |
| `agents.game-researcher` | Íris | How the subagent is called in the conversation, by role: research. Empty: by the role. The id in tools, files and `work.csv` does not change |
| `agents.game-planner` | Otto | The same, plan |
| `agents.game-programmer` | Bento | The same, code and editor |
| `agents.game-reviewer` | Rita | The same, review of what was built |
| `agents.game-tester` | Téo | The same, test |
| `agents.game-writer` | Lia | The same, story and lines |
| `agents.game-story-editor` | Dora | The same, reading of the story |
| `agents.game-artist` | Nina | The same, art |
| `agents.game-art-reviewer` | Gil | The same, looking at the art |
| `hooks.size` | true | Asks before `git add` or `commit` with a file over 50 MB outside Git LFS |
| `hooks.models` | true | The `neural_*` tools of MeshMind obey `art.generative_3d`, and an AI model for 3D opened in the terminal waits for its turn on the video card |
| `hooks.team` | true | At the end, reminds once when lines, scenes, art or a prototype changed a lot and no subagent made or checked it. Not on Antigravity |

An existing project wins over `[code]`: if a file already has names or comments in another language, follow the file. Say so once and suggest changing the configuration.

`length` and `show_code` shape the reply, never the content of the work: a risk, a failed test or a question is always told.

## Languages in practice

With the defaults, a bug report in Portuguese goes like this:

1. The user writes in Portuguese.
2. You reason, search and brief the subagents in English. They report back in English.
3. The fix file in `docs/` is written in Portuguese, with file name, keys and states in English. The new method is `ReleaseTarget`, and its comment, its test and the diagram are in English.
4. You answer in Portuguese, in a few lines, with the excerpt that changed and why.

**Player text belongs to the game**, not to whoever is talking to you. With `project`, find its languages in this order: the localization tables or files, the text already on screen, the languages in `docs/design/`. If none of them says, ask once and record the answer in the design document. When the game has localization, add the text to every language through its key, never loose in code.

Never paste a subagent's report untranslated. Error messages, menu names and API names stay as they appear on screen.

## Diagrams

Use Mermaid in a fenced block, because it is text: git shows what changed and GitHub draws it. `flowchart` for a flow, `sequenceDiagram` for who calls whom, `stateDiagram-v2` for states, `classDiagram` for structure. Up to about 12 boxes; beyond that, split it. Names match the code exactly. The plan holds the diagram of the task. When the task closes, a diagram of a system that stays goes to `docs/technical/`, and an outdated one is fixed or removed.

## Changing it

The user can edit the files or just ask (`respostas mais longas`, `comentários em português`, `a revisora se chama Clara`). Change the right file: personal taste goes to `config.user.toml`, project rules to `config.toml`. Then:

```bash
uv run scripts/config.py check --root GAME_FOLDER
```

`show` prints what holds with both files added. `create` makes the missing files, taking name and languages from `_bmad/` if the project used BMAD. After changing a `skills.` key, the user runs the installer again.
