---
name: gd-storyboard
description: "Turns a game scene into a storyboard, shot by shot"
# full-description: Turns a game scene into a storyboard, shot by shot, with a simple 2D sketch, framing, camera, action, lines, sound and duration, in a page that can be leafed through and watched with timing. Use when the user mentions storyboard, animatic, cutscene, shots, framing, camera of a scene, or wants to see the story drawn before making the art. Not for the scene script (gd-scene-script), final art (art- skills), anime production or building it in the editor (unity-editor-timeline, unreal-editor-sequencer).
---

# Storyboard

**Single goal:** see whether the scene works, with drawings cheap enough to throw away.

**Team:** one `game-writer` per scene drafts. You render, look at the page and correct. `game-story-editor` reads. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do only what was asked.

**The script comes first.** The storyboard shows the same events in the same order, and does not reveal earlier what the script reveals later. Changed your mind while drawing? Update the script, with its seconds, at the same time.

**Sketches only, in 2D.** People made of simple shapes, boxes and arrows, drawn by the script from a line of text. No generated image and no 3D. The final art belongs to whoever draws.

## Is it worth it?

| Scene | Do |
|---|---|
| `special`, or `watch` with camera | Storyboard |
| Drawn cutscene, comic panels | Storyboard: every angle costs a drawing |
| The player walks and talks | Map in the scene script, and straight to gray blocks |
| Two characters talking, standing | Two or three shots, or none |

It is not a rule of the industry: Blizzard, the studio of Arcane and Final Fantasy XVI depend on it; Uncharted 2 skipped it because it was slow and tied the actors down. Draw what is hard to imagine.

**Before:** script of the scene with plot and moments approved, and temporary lines in `lines.csv`.

## Three passes

1. **What must be seen.** List one fact per line, in order: "the pot is on the fire", "it is the king who is cooking". The eye takes one thing at a time. Each shot shows one or two.
2. **Rough.** Fill in the table. For the most important shot, try three framings and choose.
3. **Time.** Build the page and press "Assistir". Read the lines aloud with it. What drags, cut; what cannot be read, lengthen.

```bash
uv run ../gd-story/scripts/book.py new storyboard S6 --root .
uv run ../gd-story/scripts/book.py check --root .
uv run ../gd-story/scripts/book.py build --root .      # docs/design/story/storybook.html
```

**Look at the result.** Open the page or take an image of it before showing it: a sketch can be valid and still show nothing. Correct people cut in half, names on top of each other and shots that look the same.

Show the user the page, not the table. Three questions: did you understand without the text? Where did you want to skip? What is missing?

## The table: `docs/design/story/storyboards/S6.md`

Story divided by episode: `episodes/E1/storyboards/E1-S6.md` (`../gd-story/references/episodes.md`).

At the top, `- look: King crown beard; Cook bun apron` (how to tell each one apart in every shot: `crown`, `hat`, `bun`, `long`, `beard`, `apron`, `dress`, `glasses`), `- fps: 24` and `- speech: 2.5` (words per second: measure by reading aloud and adjust). Text in `document_output_language`, headers and values in English:

| Column | Holds |
|---|---|
| `Cut` | 1, 2, 3... without skipping |
| `Size` | `wide` (place), `full` (whole body), `medium` (waist up), `close` (face), `insert` (object) |
| `Angle` | `eye`, `high` (from above, makes small), `low` (from below, makes big), `top`, `shoulder`, `pov` |
| `Camera` | `fix`, `pan-left`, `pan-right`, `tilt-up`, `tilt-down`, `in`, `out`, `follow`, `shake`. When in doubt, `fix` |
| `Draw` | The sketch, below |
| `Action` | What happens, in one or two sentences |
| `Lines` | Ids from `lines.csv` |
| `Sound` | Effect and silence, one per comma, with the same words of the scene script |
| `Music` | Optional: what enters, changes or stops |
| `Time` | Seconds and frames: `4+12` is 4 seconds and 12 frames |
| `Out` | `cut`, `dissolve`, `fade` or `gameplay`, which returns control |

They are the five columns of the Japanese storyboard sheet (shot, drawing, content, lines with sound, duration), with camera separated.

## Drawing

Pieces separated by `;`. Numbers from 0 to 100, from the top left corner. What comes later covers what came before:

- `line 0 70 100 70`: horizon, floor or wall
- `box Table 20 55 60 20` and `oval Pot 45 40 12 14`: name, x, y, width, height
- `person King 70 92 60 left bend sad`: name, x and y **of the feet**, height, then side (`left`, `right`, `front`, `back`), pose (`stand`, `walk`, `sit`, `bend`, `reach`, `up`, `kneel`, `lie`) and face (`happy`, `sad`, `angry`, `scared`). Each one has a color of their own
- `arrow 30 80 55 80`: who moves. Black for people; the white one, of the camera, comes from the `Camera` column
- `shade 0 0 30 100`: dark area

How to frame: `wide`, people with height 25 to 40; `full`, 60 to 80; `medium`, 130 to 160 with feet at about 150; `close`, 330 to 450 with the feet far below, so that the face stays in the middle (feet = 45 + 0.89 × height). Six pieces are enough for almost any shot.

## Grammar, in short

- **First a wide shot**, or the viewer does not know where they are. Unless getting lost is the point.
- **Who is on the left stays on the left** while the conversation lasts. Going to the other side of the line between them needs a shot in the middle.
- **Changing shots, change a lot:** size or angle. Similar ones look like a mistake.
- **Close is for the turn.** If everything is close, nothing is.
- **Moving the camera means something.** If you cannot say what, `fix`.
- **After the cut, the eye must find one thing.**
- **The last shot hands over the game:** same side and place where the player will be. Use `gameplay`.

## Then

1. Approved? The scene goes to `unity-editor-timeline` or `unreal-editor-sequencer`, shot by shot. In Unity, export the image of each shot and use Cinemachine Storyboard as a guide over the camera.
2. In comic panels, `art-direction-2d` takes the page as a base.
3. Poses and expressions in the table are the list for whoever animates (`art-animation-2d`).

## Pitfalls

- **Beautiful drawing.** Nobody wants to throw it away, and the scene stays bad.
- **Everything explained in the lines.** Cover them: is the scene still understood?
- **Storyboard of the whole game.** It is for the scenes that need it.

## Next

`gd-validate-story` with people watching the page, then the editor.

Sources in `references/research.md`.
