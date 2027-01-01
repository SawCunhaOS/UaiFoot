---
name: art-animation-2d
description: "Animates 2D characters, enemies and effects for games"
# full-description: Animates 2D characters, enemies and effects for games, frame by frame or by parts, defining frame counts, timing, anticipation, impact and return of control, in Pixelorama, Krita, AniCraft or with bones in Unity. Use when the user mentions animating a sprite, a walk cycle, idle, attack, jump, spritesheet, flipbook, 2D bones or stiff animation. Not for drawing the piece (art-pixel, art-painting-2d) or cutscenes (timeline and sequencer skills).
---

# 2D animation

**Single goal:** motion that reads fast and does not delay the player's control.

**Team:** references and program versions with `game-researcher` (Haiku). Independent pieces go to one `game-artist` each, after the style is approved, and `game-art-reviewer` looks at them. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research before animating

1. **How it works:** how long does the action last **in the game**? The number comes from the mechanic, not the drawing.
2. **How it is applied:** the same action in 3 games, frame by frame.
3. **What is expected:** what must the player know at each instant: is it about to attack? can I act again?

## Frame by frame or by parts

| | Frame by frame | By parts (bones) |
|---|---|---|
| Best for | Pixel art, impact, effects | Large character, many animations |
| Cost | Grows with each frame | High for the first, low afterwards |
| Program | Pixelorama, Krita | Unity 2D Animation, AniCraft |

Mix them: body by parts, with hands and face swapped by drawings.

## Starting frame counts

| Action | Frames | Time | What matters |
|---|---|---|---|
| Idle | 2 to 4 | 0.8 to 1.2 s | Breathes, does not dance |
| Walk | 4 to 8 | 0.5 to 0.8 s | The supporting foot does not slide |
| Run | 6 to 8 | 0.4 to 0.6 s | One instant in the air |
| Jump | 1 rising, 1 at the top, 1 falling, 1 landing | Follows physics | Switch by speed, not by time |
| Attack | 1 to 2 windup, 1 hit, 2 to 3 recovery | 0.2 to 0.4 s | See below |
| Hurt | 1 to 2 | 0.1 to 0.2 s | Flashes once and recoils |
| Death | 4 to 6 | up to 1 s | Does not hide the game |

## The game's rule versus the cartoon's rule

- **The player** acts **now**: 0 to 2 windup frames, and the weight goes into the **recovery**.
- **An enemy** warns first: a long, clear windup of 0.3 to 0.8 s with a different silhouette. The warning is what makes it fair.
- Can recovery be cancelled with a dodge? Decide together with the mechanic.

## Steps

1. **Key poses** in silhouette, nothing else. Play them: is it already clear?
2. **Timing before frames.** Hold the strong pose longer instead of drawing in-betweens.
3. **In-betweens** only where it does not read.
4. **Arcs:** weapon tip, hand and foot follow a curve, not a line.
5. **Delay:** hair, cape and tail arrive 1 or 2 frames later.
6. **Squash and stretch** with constant volume, strong in jumps and hits.
7. **Hit trail:** one smear frame beats three frames of arm.
8. **In the engine:** hit stop, shake and particles come from code (`game-feel`). Do not draw what the engine does.

**A 4-frame walk:** contact, passing, opposite contact, opposite passing. The body is lower at contact and higher at passing. A single pixel already gives it life.

**Flashes:** at most three per second, all added up on the screen, and an option to reduce flashes and shake.

## Output

- Frames of the **same size**, with the foot at the **same point** in all. Otherwise the character shakes.
- A sheet with JSON, or the `.aseprite` file with one tag per animation.
- Name: `hero_walk_01.png` (lowercase, no spaces or accents, numbered).
- A timing table in `art.md`: animation, frames, milliseconds, loops or not, hit frame.

```bash
uv run ../art-import-2d/scripts/sheet.py build frames/hero_walk_*.png --output hero_walk.png --ms 100
```

**AniCraft** makes spinning coins, signs, effects and animated UI by command, with the sheet ready: example in `art-tools-2d`.

## Check

- [ ] At normal speed, inside the game, over the scenery
- [ ] The first frame joins the last
- [ ] The hit lands on the frame where it seems to land
- [ ] Pressing the button responds on the same frame

## Pitfalls

- **More frames to look better.** It almost always turns soft. Change the timing.
- **Animating before the mechanic settles.** Use a box with one color per state until the timings stop changing.

## Skills to combine

`pixelorama-animate` and `pixelorama-rig` (Pixelorama), `unity-2d-animation`, `unity-animation`, `game-feel`.
