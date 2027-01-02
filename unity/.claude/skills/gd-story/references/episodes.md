# Story divided by episode

For a story with more than 10 scenes, or told in parts. A short one stays in a single `story.md`.

```
docs/design/story/
├── story.md          the campaign: sentence, synopsis, main characters, promises that cross episodes, episode table
├── bible.md          sheets, places, rules and facts used in more than one episode
└── episodes/
    └── E1/
        ├── episode.md     what changes, its scenes and promises, and who and what exists only here
        ├── scenes/        E1-S1.md, E1-S2.md...
        ├── storyboards/   E1-S6.md
        ├── lines.csv
        └── INDEX.md       generated
```

```bash
uv run scripts/story.py episode E1 --title "The arrival" --root .   # creates it, and moves into it the scenes that were loose in story/
uv run scripts/story.py check --root .                               # joins everything, in the order of the table
uv run scripts/book.py check --episode E1 --root .                   # shows only what is about this one
uv run scripts/book.py build --episode E1 --root .                   # its own page
```

## Rules

- **Id:** capital letters, short, starting with a letter: `E1`, `CAP2`. Scene `E1-S1`, promise `E1-P1`. Two equal ids are an error. A line's id has no hyphen: `E1_S1_ANA_010`. Ids of lines already written do not change.
- **The order is the one in the table** of `story.md`, whose first column is `Episode`:

  ```markdown
  | Episode | Title | What changes in the story | Status |
  |---|---|---|---|
  | E1 | The arrival | Ana finds out the letter is false | done |
  | E2 | The harbor | | idea |
  ```

- **The player chooses the order?** Add the column `After`, with what must be finished first. See below.
- **Where a thing lives:** used in one episode, in that `episode.md` (tables `Character`, `Place` and `Fact` work there too). Used in two, in `story.md` or `bible.md`. Never in both.
- **What only that episode uses** (map, faction, unlocks, numbers) goes in its folder too, one file per subject: `map.md`, `faction.md`. One folder answers everything about it, instead of one file per subject with all the episodes inside.
- **Promises that cross episodes** go in `story.md`. `Planted` and `Paid` accept a whole episode while its scenes do not exist: `E1-S1, E2` and `E4`. The script already checks the order.
- **One episode at a time:** steps 5 to 10 for one, `Step: done` in its `episode.md`, and then the next. `project.py status` says which one is open and what it lacks. The first one done, playable and tested, teaches what the others need.
- **Reading:** `story.md`, `bible.md` by section, and one episode folder. Not the neighbors.

## When the player chooses

Without the column `After`, each episode comes after the row above. With it, the table order is only the order of writing, and `After` says what the game guarantees:

```markdown
| Episode | Title | After | What changes in the story | Status |
|---|---|---|---|---|
| E1 | The arrival | | | done |
| E2 | The harbor | E1 | | idea |
| E3 | The mountain | E1 | | idea |
| E4 | The trial | E2 or E3 | | idea |
| E5 | The return | E2, E3, E4 | | idea |
```

| `After` | Means |
|---|---|
| empty | Open from the start. More than one row may be empty |
| `E2, E3` | Both |
| `E2 or E3` | At least one: paths that split and meet again, or a hub |
| `E1, not E3` | After `E1`, and never together with `E3`: doing one closes the other |

**A choice inside an episode** goes in the scene table, in the column `From`, with the same writing. Empty means the scene of the row above, and `start`, the beginning of the episode:

```markdown
| Scene | From | Level | Who | ... |
|---|---|---|---|---|
| E4-S1 | | 4 | Ana | the choice |
| E4-S2 | E4-S1 | 4 | Ana | she tells the truth |
| E4-S3 | E4-S1 | 4 | Ana | she lies |
| E4-S4 | E4-S2 or E4-S3 | 4 | Ana | the two paths meet |
```

The episode ends in any scene that leads to no other. A short story, with all its scenes in `story.md`, may use `From` too.

What the scripts then check, on the **shortest** path to each scene:

- A promise needs to have been planted in something everyone does first, or in each of the alternatives. A twist needs its three clues there.
- Someone who acts on a fact that depends on the order becomes a warning: write in the scene what changes for those who do not know it yet.
- The game state a scene `reads` may come from an optional episode: that is what it is for.
- A scene or episode nobody can reach is an error.
- The day of the story only has to move forward between episodes that always come one after the other.

Different endings: one scene each, or one episode each if they are long. It does not follow choices made line by line inside a scene: for those, `gd-narrative` and the partner `dialogue-systems`.

## A big file with one part per episode

A file with one section per episode (factions, resources) is split without rewriting anything:

```bash
uv run ../game-maestro/scripts/docs.py split design/story/factions.md --level 2 --name "\b(E\d+):" --to "design/story/episodes/{name}/faction.md" --root .
```

`--level` is the heading level of each part, and `--name` takes the episode id from the heading. What does not match stays in the file. Commit first.
