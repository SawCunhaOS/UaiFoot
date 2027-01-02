---
name: art-ui-2d
description: "Draws the flat pieces of a game's interface, with icons, buttons"
# full-description: Draws the flat pieces of a game's interface, with icons, buttons, panels that stretch without distortion (nine-slice), bars, cursor, font and controller buttons. Use when the user mentions HUD art, icons, buttons, frames, panels, nine-slice, the game font or a cursor. Not for deciding screens and navigation (partner game-ui-ux), interface over a 3D scene, marks in the world and icons from models (art-ui-3d) or programming the interface (create-ui, ue-ui-umg-slate).
---

# Interface art

**Single goal:** readable interface pieces that stretch and belong to the game's world.

**Team:** references and program versions with `game-researcher` (Haiku). Independent pieces go to one `game-artist` each, after the style is approved, and `game-art-reviewer` looks at them. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research before drawing

1. **How it works:** does the list of screens and states exist? Without it, use `game-ui-ux`.
2. **How it is applied:** 3 games of the genre. What stays on screen all the time?
3. **What is expected:** smallest screen and greatest distance: phone in hand, console on the couch.

## Steps

1. **Icons** on a single grid (16, 24 or 32), with the same line weight and light. One idea per icon. Test at 1× and in grayscale.
2. **Nine-slice panel:** fixed corner, repeating side, filling middle. Draw small: a 24×24 panel with 8-pixel corners becomes any size. No detail on the side that stretches. Setting it up in each engine: `art-import-2d`.
3. **Buttons with every state:** normal, focused, pressed, disabled. Focus is the most forgotten, and with a controller it matters most.
4. **Bars:** frame, background and fill as separate pieces. Change shape or number together with color.
5. **Font:** must include `ã ç é õ Ü` and punctuation. Long text in a pixel font is tiring: use it for titles. Check the license for **games**.
6. **Controller buttons:** one set per device (keyboard, Xbox, PlayStation, Switch). Kenney's pack is CC0. Other icons and images: `../art-direction-3d/references/libraries.md`. Stores require showing the right one.
7. **Text stays out of images.** Drawn text cannot be translated.

## Starting sizes

These are heights of the **drawn letter**, not the font size typed in the engine. `typography` converts for each font.

| Where | Text | Touch target |
|---|---|---|
| PC, 1080p | 18 px, from the top of `b` to the bottom of `p` | |
| TV | 26 px, measured the same way | |
| Phone | 11 pt at least, 17 to read | 9 mm |
| Steam Deck | Letters of 9 px at least, 12 advised, at 1280×800 | |

German takes about 30% more space: leave slack.

## Check

- [ ] Panel stretched to 3 sizes without distorting corners
- [ ] Readable over the lightest and darkest scenes
- [ ] Health, danger and items understood in grayscale
- [ ] The focus can be located without reading
- [ ] 5% margin at the edges, for TV

## Pitfalls

- **A frame prettier than the game.** The interface stays quiet until needed.
- **A new icon for each thing.** If it needs a caption, use the word.

## Skills to combine

If installed: `color-game` (the same roles in the game and in the interface), `color-check` (contrast and color blindness), `typography` (fonts and text sizes) and `font-maker` (title or numbers of the game's own). Read `.skill-cores/config.toml` first: what is approved there is not chosen again. Also `art-ui-3d`, `game-ui-ux`, `create-ui` (Unity), `ue-ui-umg-slate` (Unreal), `art-import-2d`.

Text sizes come from Xbox guideline 101, Valve and Apple, through `typography`; the touch target is a common starting point. Check the guidelines of the store where the game will be published.
