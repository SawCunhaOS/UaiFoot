# Templates and folders

## Contents
- Folder tree
- Index
- Dividing
- Suggestions
- Images
- Versions
- STATUS.md
- game.md (fast track)
- Frontmatter and states
- Skills feedback

## Folder tree

```
docs/
├── INDEX.md                  generated: what each file holds, its size and sections. Read first
├── STATUS.md                 phase, track, current version, open questions
├── decisions.md              locked decisions still in force, by subject
├── skills-feedback.md        what in these skills did not work here
├── improvements.md           ideas and requests not chosen yet
├── design/                   what the game is today
│   ├── game.md               fast track: everything on one page
│   ├── concept.md, loop.md, scope.md, ...   full track
│   ├── naming.md             title, names and descriptions
│   ├── story/                story.md, bible.md, narrative.md, lines.csv, validation.md, scenes/, storyboards/, or episodes/ID/ with those
│   │                         also facts.csv and plot-holes.md
│   ├── places.md, factions.md, unlocks.md   what holds for the whole campaign: real places and their rights, each side, what is released and when
│   ├── art.md, animation.md, ui.md, accessibility.md, marketing.md   one page each, when the time comes
│   ├── business.md, mobile.md, live.md, mods.md   only if the game needs them. business.md stays out of a public repository
│   ├── art/                  approved images only
│   ├── audio/                audio.md (identity and music), sounds.csv (list, origin and license)
│   ├── levels/, maps/        one file per level or region, with the step of the prototype
│   └── playtests/
├── technical/                how it is made today
│   ├── architecture.md       full track
│   ├── decisions/
│   ├── teamwork.md, debug.md   who does what with the files; commands of the debug menu
│   ├── resume.md, reopen.md  paused, or closed: how to open it again
│   └── survey.md             project that already existed
├── versions/                 the work, one folder per version
│   ├── v1.0.0/               closed: read only if needed
│   │   ├── summary.md        one line per thing done
│   │   └── tasks/, fixes/, ...
│   └── v1.1.0/               current: the only one read
│       ├── milestones/       E01-name.md (full track)
│       ├── tasks/            T001-name.md
│       ├── fixes/            C001-name.md
│       ├── changes/          M001-name.md
│       ├── test-plan.md      what is tested, by whom, when and where
│       ├── rounds/           R01-name.md, live test rounds
│       ├── work.csv          who made and who checked lines, art and prototypes (`work.py`)
│       ├── plans/            T001.md, the subagents' plan
│       └── release.md
└── closing.md
CHANGELOG.md                  what changed, for players
```

Folder names, file names, frontmatter keys and states are always in English. The text follows `core.document_output_language`.

## Index

`docs/INDEX.md` exists so that nobody reads the whole folder. It is written for you, not for people: one line per file, with size in tokens, what it is about and the line where each section starts. A big section also shows, between braces, the ones inside it. `project.py status` rewrites it by itself, and so does `docs.py index`. Do not edit it.

1. Read `INDEX.md`, and nothing else in `docs/` before it.
2. Open only what the task needs. In a file over 1,000 tokens, only the section: `docs.py read design/story/bible.md "King Brás"`, or the lines the index gives.
3. Do not know where it is? `docs.py find "burned fingers"` returns file, section and line.
4. When calling a subagent, pass the files **and sections**, not "read docs".
5. To make the index say more, write a `summary:` line at the top of the file. Otherwise it uses the title and the first sentence.

## Dividing

**One file, one reason to open it.** What is always read stays small (`INDEX.md`, `STATUS.md`). What is read together stays together, and what is read one at a time is one file each.

- **Many equal parts** (40 enemies, 30 items) over 3,500 tokens: one file per part. The status warns, and `docs.py split` does it without rewriting: `docs.py split design/enemies.md --level 2 --to "design/enemies/{name}.md"`.
- **Story with more than 10 scenes, or in parts:** one folder per episode, each with its own index: `../gd-story/references/episodes.md`.
- **A fact lives in one place.** Two files that need it: one has it, the other cites it.
- **Do not split** what is always read together, or a file under 1,000 tokens: each file also costs a line in the index.
- `docs.py tidy` moves what older versions left elsewhere: story files loose in `design/`, and the decisions in `STATUS.md`.

## Suggestions

What you propose and the user has not approved goes in the document marked **(sugestão)**, or **(suggestion)** in English, right after the item. Whoever reads later knows what is still open. Approved: remove the mark and, if it locks something, add a line to `decisions.md`. Refused: remove the item. `docs.py pending` lists what waits, and the status counts it. Ask at most three at a time, the ones that block the next step first.

## Images

`docs/` holds text and the few images that say what was decided.

- **Options for the user to choose:** save them in `.skills-jogo/evidence/`, which git ignores, and show them from there. After the choice, only the chosen one enters `docs/design/art/`, in JPG or WebP, up to 300 KB.
- **Refused options:** one line in `decisions.md` saying what was refused and why. The picture goes away.
- **Originals and what the game uses** (PSD, KRA, TTF, WAV) do not live in `docs/`: they go to the project's art folder, or to the engine's.

What was already committed stays in the history even after being deleted. Do not rewrite the history because of size without the user asking.

## Versions

Work is separated by version to spend fewer tokens: `working_version` in `STATUS.md` says which folder is current, and every script reads only that one.

- **Do not open or search an earlier version by default.** Exclude `docs/versions/` from wide searches, except the current folder. `design/` and `technical/` already describe the game as it is.
- **When you need the past** (why something was done, a defect in an old part), search first, then open only the file it points to:

  ```bash
  uv run scripts/project.py search "drone route" --root .
  ```

  The next step, if that is not enough, is the `summary.md` of the likely version.
- **Changing version:** `project.py version v1.1.0` closes the current one, writes its `summary.md` and moves what is still open. Ids never restart.

The script warns when a file read all the time passes 200 lines, and says what to move.

## STATUS.md

`project.py init` creates it. The frontmatter is fixed:

```markdown
---
track: fast
phase: idea
engine: Unity 6000.7
working_version: v0.1.0
published_version: none
---
```

Sections: open questions, phase log (date, phase or track change, evidence). Locked decisions are in `decisions.md` (date, decision, reason). The log goes to the summary when the version closes.

## game.md (fast track)

```markdown
# [Working title]
**In one sentence:**
**The player:** is ___ who needs ___, but ___.
**Should feel:**
**Pillars:** 1. ___ (so we will not have ___) 2. ___ 3. ___

## Loop
The player ___ to ___, which allows ___.
Mechanics: [name, rule with numbers, how it fails]

## Killer question
If ___ is false, the game does not work. I test it with ___.
Test answer (date):

## Fits the time
I have ___ h until ___. In: ___. Out: ___. If late, I cut first: ___.

## Technical
Engine, platform, languages of the game's text, packages, where the numbers live, code rules.

## Done when
[3 to 5 sentences checked by playing]
```

## Frontmatter and states

Every file in a version folder starts with frontmatter that the script reads.

| Type | Fields | States |
|---|---|---|
| Milestone (`milestone`) | id, status | `backlog`, `doing`, `done`, `cancelled` |
| Task (`task`) | id, status, milestone, skills | `backlog`, `ready`, `doing`, `review`, `done`, `cancelled` |
| Fix (`fix`) | id, status, severity, skills | same as task |
| Change (`change`) | id, status | `proposed`, `accepted`, `refused` |
| Test round | id, status, kind, build, after, result | `doing`, `done`, `cancelled`. Only `rounds.py` creates and closes it |

- `backlog`: only the idea. `ready`: file complete, ready to start. `doing`: in progress. `review`: built, still to be checked in the game. `done`: done with evidence.
- Severity (`severity`): `blocker` (cannot play, or loses progress), `high`, `medium`, `low`.

Create files with the script, which numbers them:

```bash
uv run scripts/project.py new task "Tower shoots the nearest" --root . --milestone E01
uv run scripts/project.py new fix "Drone goes through the wall" --root . --severity high
uv run scripts/project.py new change "Swap fixed routes for a maze" --root .
uv run scripts/project.py new milestone "One playable route" --root .
```

## Skills feedback

`docs/skills-feedback.md`, one section per finding. Ideas for the game stay in `improvements.md`. The user takes it to the skills' repository. The id is `K01`, because `F` is a fact of the story, `H` a plot hole and `C` a fix.

```markdown
## K01. Short title
State: open, sent or refused / Version used:
**How it appeared.**
**What the skill asks and what was done.**
**Effect.**
**Causes.** Separate what was checked from what is likely
**Suggestion.**
**How to know it was solved.**
```
