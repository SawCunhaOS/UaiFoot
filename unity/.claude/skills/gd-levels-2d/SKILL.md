---
name: gd-levels-2d
description: "Creates 2D game levels, side-view or top-down, with jump metrics"
# full-description: Creates 2D game levels, side-view or top-down, with jump metrics, one idea per level, screen pacing, camera, secrets and a text map checked by a script that simulates the jump and says whether the level can be finished. Use when the user mentions a 2D level, platformer, metroidvania, tile map, LDtk, Tiled, whether a jump is possible, checkpoints or a sequence of levels. Not for 3D levels (gd-level-design), tile art (art-background-2d) or plot (gd-story).
---

# 2D levels

**Single goal:** levels that teach, press and surprise with one idea, and that are proven to be finishable.

**Team:** research goes to `game-researcher` (Haiku), one per question, at the same time. The design decision stays in the conversation with the user. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research before drawing

1. **How it works:** are the controls already good? Levels are designed for the jump that exists, not the reverse. If the jump changes, check them all again.
2. **How it is applied:** the first and fifth level of 2 games of the genre, screen by screen.
3. **What is expected:** what is new here? If the answer is nothing, the level does not need to exist.

## 1. Measure the jump

```bash
uv run scripts/level2d.py jump --speed 6 --height 3 --rise 0.35
```

It gives the distance in tiles, the gravity to put in the engine and the gap table:

| Gap | Use |
|---|---|
| up to 60% of the maximum | Mandatory path, comfortable |
| 60 to 80% | Challenge |
| 80 to 95% | Secrets and optional only |

Shovel Knight's creators say the knight in *Specter of Torment* jumps 5 tiles, and that levels rarely ask for more than 3 or 4. Difficulty comes from what is **around** the jump: enemy, timing, spikes.

Forgiveness in the controls, invisible to the player: jumping up to 0.1 s after leaving the edge, accepting a button pressed slightly before landing, danger collision smaller than its drawing.

## 2. One idea, four beats

| Beat | What happens | If the player fails |
|---|---|---|
| **Introduce** | The new idea, alone, without danger | Loses nothing |
| **Develop** | Again, with risk | Goes back a few seconds |
| **Twist** | Combined with something known, or reversed | Has to think |
| **Conclude** | The final test, short and showy | Already knows what to do |

**Sequence across the game:** a new idea in one level, a combination two levels later, a rest every three or four. Keep an `idea × level` table and look for gaps.

## 3. Think in screens

The screen is the sentence of a 2D level. For each one:

- **What is seen first**, and what it promises.
- **Everything deadly shows before** it reaches the player: at least 0.7 s in view. A blind fall onto spikes is unfair.
- **One decision per screen.** Upper or lower path, coin or safety.
- **The camera** shows more of where the player is running, ignores small jumps and locks at the edges.

A coin is an arrow: an arc of coins teaches the jump without text.

## 4. Draw in text

Fast to change, and the script checks it:

```
..............................
................o.............
..........o....-----..........
.S.......###...............E..
#####^^#####..################
#####^^#####..################
```

| Sign | Is | Sign | Is |
|---|---|---|---|
| `#` | Solid | `S` | Start |
| `-` | One-way platform | `E` | Exit |
| `^` | Danger | `o` | Collectible |
| `H` | Ladder | `K` | Key |
| `C` | Checkpoint | `D` | Door |

```bash
uv run scripts/level2d.py check assets/example-level.txt --speed 6 --height 3 --rise 0.35
```

It **simulates** the jump and answers: can it be finished? Which collectible is unreachable? Where does the player get stuck? Does the path require a jump at the limit? For top-down games, `--view top`.

The script's character occupies 1 tile and has no wall jump, double jump or dash. If yours does, "impossible" may be possible: use it for the early game, before those abilities.

## 5. Build and play

1. Gray tiles in the engine, or LDtk and Tiled, **without art**.
2. Play 10 times. Mark where you died.
3. Someone else plays and you stay **silent** (`gd-playtest`).
4. Art only after the level stops changing (`art-background-2d`).

## Top-down and metroidvania

- **Top-down:** the jump becomes **line of sight and distance**. Rooms with 2 exits, cover and one corner that does not kill. A visible landmark in each region.
- **Metroidvania:** draw the **graph** before the map: room, connection, ability that opens it. Every ability opens at least 3 places already seen. No return trip over 2 minutes without something new or a shortcut.

## Checkpoints

After each challenge that cost effort, never before a scene that cannot be skipped. Back to the point of death within 20 seconds normally. Restart in under 1 second.

## Output: `docs/design/levels/[name].md`

```markdown
# Level: [name]
Idea: / Teaches: / Uses what is known: / Length: / Story turn:
Jump used (speed, height, rise):
## Screens
| # | Beat (introduce, develop, twist, conclude) | What is seen | Decision | Danger | Reward |
## Map
## Secrets
| Where | Visible clue | Reward |
## Script and playtest result
```

## Check

- [ ] The script says it can be finished, and every warning has an answer
- [ ] The new idea first appears without danger
- [ ] Nobody dies from something they could not see
- [ ] Every secret has a clue
- [ ] The end of the level differs from its start

## Pitfalls

- **Hard for you is impossible for others.** You played it 200 times.
- **A long level.** 2 to 4 minutes on the first try is plenty. Cut the middle.
- **Empty space** because the map is large. Compress it.

## Skills to combine

`gd-level-design` (pacing, with a script), `gd-difficulty`, `platformer`, `unity-tilemap-2d`, `create-tile-palette-or-rule-tiles`.

Sources in `references/research.md`.
