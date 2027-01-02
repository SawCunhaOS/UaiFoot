---
name: gd-scene-script
description: "Writes the complete script of each game scene in three layers, plot"
# full-description: Writes the complete script of each game scene in three layers, plot, what the player does and lines, with place, time, sound, map seen from above, knowledge and what happens when the player fails, waits, explores or skips. Use when the user asks for the detailed script, scene by scene, a cutscene or playable scene, triggers, the whole story in detail, or to turn the scene table into something that can be built. Not for creating the plot (gd-story), polishing lines (gd-dialogue) or framing shots (gd-storyboard).
---

# Scene script

**Single goal:** a scene written so completely that someone who did not write it can build it without asking.

**Team:** one `game-writer` for every one or two scenes, up to 4 at the same time, each with `story.md`, `bible.md` and the scenes before theirs. You join, run the script and fix the seams. `game-story-editor` reads the whole at the end. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do only what was asked.

**Before:** scene table approved (`gd-story`) and, if there are main characters with secrets, `gd-story-bible`.

## Three layers, in this order

Do not mix them. Changing the plot after the lines are ready throws the lines away. At CD Projekt, the first script of a famous quest had about 40 pages and no line of dialogue.

1. **Plot.** What happens and why, in prose, like telling it to a friend: where, light, who arrives how, what each one wants, what changes, how it feels. 150 to 400 words per scene. Nobody speaks in quotes.
2. **What the player does.** Split into moments (beats). For each, in two columns: what the player does and what the story shows. An empty "player does" column in several moments in a row means a cutscene in disguise: turn it into play or shorten it.
3. **Lines**, last, with `gd-dialogue`, in `lines.csv`. The scene only cites the ids.

The user approves layer 1 of all scenes before layer 3 of any.

## Level of each scene

Not every scene deserves the same work. Decide before writing:

| `tier` | What it is | How many | Has storyboard |
|---|---|---|---|
| `simple` | Lines while playing, a note, a change in the place | Most | No |
| `medium` | A scene in the engine reusing the characters' animations | Some | Only if the staging is confusing |
| `special` | Own camera, poses or drawings. The turns people remember | 1 to 3 in a small game | Yes, `gd-storyboard` |

`control`: `play` (free), `mixed` (plays or chooses with someone acting along, such as a match or a conversation), `watch` (only watches).

A stealth or puzzle level is `simple` if the story in it is only lines and objects.

## The file: `docs/design/story/scenes/S3.md`

Story divided by episode: `episodes/E1/scenes/E1-S3.md` (`../gd-story/references/episodes.md`).

```bash
uv run ../gd-story/scripts/book.py new scene S3 --root .
```

Text and section titles in `document_output_language`. Keys and table headers in English.

- **Top:** `tier`, `control`, `place` (from `bible.md`), `when` (story day first: `2 night`), `who` (whoever is seen, speaking or not), `tension` from 1 to 5, `minutes`, `trigger` (what starts it), `exit` (what ends it), `reads` and `writes` (what the game remembers, such as `kept_key`), `status`: `draft`, `review`, `graybox`, `locked`.
- **Plot:** layer 1.
- **Beats:** `Beat`, `Player does`, `Story shows`, `Lines`, `Sound`, `Seconds`, and `Music` if it changes. In `Sound`, one thing per comma, and the **same words** for the same sound in every scene: `audio-direction` turns this column into the game's list of sounds. In `Music`, only what changes: `calm`, `danger enters`, `cut`.
- **What if the player:** the six situations below.
- **Knowledge:** `Fact`, `Learned by`, `Used by`. Only what is new or used in this scene. Learned in an earlier one and used here: only `Used by`. `Player` can learn too.
- **Map:** for played scenes.

A complete example of a played scene and of a watched one: `references/examples.md`. Read it before the first scene.

## What if the player

A film does not need this, and a game breaks without it. Answer in one line each, in played and mixed scenes. In a watched one, only `skips`:

| When | Decide |
|---|---|
| `fails` | Where they return to, and which lines change so as not to repeat |
| `waits` | After how many seconds someone calls them, and what is said the second time |
| `explores` | What they find off the path, and whether it can be missed |
| `leaves` | Can they leave in the middle? What waits for them |
| `skips` | Which state the world is in: **the same** as for those who watched |
| `reloads` | Where a save made in the middle comes back |

Lines of these situations: write the ids inside the text, and they count as used.

Never put essential information only in an optional place or in a line that can be interrupted.

## Map seen from above

Table with `Mark`, `Kind`, `X`, `Y`, `W`, `H`, `Note`. X and Y go from 0 to 100, from the top left corner. `W` and `H` only for areas.

- `start`, `path`, `exit`: the path, in the order of the rows
- `trigger`: area that fires something. Say what in `Note`
- `person`, `item`, `danger`, `block` (wall, table)

Ask of the map: where is the player looking when the important thing happens? If they can be facing the other way, close the space, call them with sound or light, or wait until they look. The map goes to `gd-levels-2d` or to blockout. It is not the level yet.

## Join and check

```bash
uv run ../gd-story/scripts/book.py check --root .      # contradictions between scenes, sheets, lines and storyboards
uv run ../gd-story/scripts/book.py overview --root .   # one line per scene: tension, minutes, lines, places
uv run ../gd-story/scripts/book.py build --root .      # docs/design/story/storybook.html, to read and show
```

It accuses someone knowing too early, a person in two places, time going backwards, a line without an owner, a state nobody wrote, and tension that peaks too early or stays flat. Then `gd-validate-story`: in long stories, AI finds few plot holes, so give the reader **a few scenes at a time** and then the whole.

## Then

1. Temporary lines in gray blocks, before art. Time it: the scene is usually longer than on paper.
2. People play and tell it back (`gd-validate-story`, `gd-playtest`).
3. `status: locked` only after that. Voice and final animation come after locking.
4. Each scene becomes a task (`game-milestones`), with "what is understood" as a criterion. Places, poses, sounds and lines of the scene are the asset list.

## Pitfalls

- **Writing everything in detail before approving the plot.** Work thrown away.
- **Every scene is special.** Then none is, and the game does not get finished.
- **Changing the structure late.** Telltale threw away an episode already recorded.
- **Describing feelings** ("he is sad"). Write what is seen: he sets two plates.

## Next

`gd-storyboard` for the special ones, `gd-dialogue`, `gd-validate-story`, `game-milestones`.

Sources in `references/research.md`.
