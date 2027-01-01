---
name: art-ui-3d
description: "Designs the interface of a 3D game over a moving scene"
# full-description: Designs the interface of a 3D game over a moving scene, from what stays on screen to health bars, markers and range circles in the world, menus with 3D pieces, icons made from the models, and the way each engine draws them after the image effects, with colors and fonts from the approved palette and pair. Use when the user mentions the HUD or menu of a 3D game, a health bar over enemies, an off-screen arrow, text that vanishes over the scenery, washed out widgets, diegetic interface, a 3D item viewer, or an interface that does not match the 3D art. Not for the flow of screens and focus (partner game-ui-ux), drawing flat icons and panels (art-ui-2d) or widget code (create-ui, ue-ui-umg-slate).
---

# Interface of a 3D game

**Single goal:** an interface that is read over any scene of the game, in the time the fight allows, and looks like the same game.

**Team:** references go to `game-researcher`, one question each. Options and pieces go to `game-artist`, and the widget code to `game-programmer`. `game-art-reviewer` looks at the screenshots without having made them. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Guides

| Decision | Guide |
|---|---|
| What stays on the screen, where, and how it separates from the scene | `references/hud.md` |
| Bars, markers, circles, numbers and arrows in the world | `references/world-marks.md` |
| Menus over a 3D scene, item viewer, icons made from the models, movement | `references/menus-icons.md` |
| How each engine draws it: effects, scale, safe area, cost | `references/engine.md` |
| Where each claim came from | `references/sources.md` |

## Research before drawing

1. **How it works:** `docs/design/art.md` (camera, colors by role, tone mapping), the list of screens, and what the player decides in each second of the fight. Without screens, `game-ui-ux` first.
2. **How it is applied:** 3 games with the same camera and the same number of things on screen. What is always visible? What appears only when it changes?
3. **What is expected:** devices, distance, input (mouse, controller, touch), languages, weakest screen.

## Steps

1. **List the information, and cut.** For each item: which decision does it serve, how often does it change, how fast must it be read? What serves no decision leaves the screen.
2. **Choose the place of each one:** in the thing itself, in the world next to it, on the edge of the screen, or in a menu (`references/hud.md`).
3. **Gray screen first**, over a real screenshot of the fullest moment. Boxes in gray, with the real text in the longest language. No color, no frame.
4. **Colors and letters** from what is already approved (below).
5. **Shape and material** from the 3D art: the same corners, line, angle and wear. One idea taken from the world, not a frame full of screws.
6. **Three options** in the same screenshot, for the user to choose.
7. **In the engine**, drawn after the image effects (`references/engine.md`), with every state.
8. **Test** on screenshots and with the game moving.

## Colors and letters

If the partner skills are installed, load them. Do not choose colors or fonts from memory.

| Moment | Skill | What it gives |
|---|---|---|
| Is anything approved? | read `.skill-cores/config.toml` and `docs/design/art.md` | Approved palette and pair are not discussed again |
| No palette yet | `color-palette`, then `color-game` | Roles scene, player, danger and pickup, for the world **and** the interface |
| Colors of panels and text | `color-site`, dark theme from the same combination | **Only** background, surface, text and border, with contrast already measured. Its primary, secondary and accent are the same colors that `color-game` gives to danger and player |
| No fonts yet | `typography`, mode `game`, with the real platforms | Three pairs drawn, sizes by screen, tables for Unity and Unreal |
| Title or numbers of the game's own | `font-maker` | A font file, with accents |
| Interface ready, game running | `color-check`, commands `vision` and `area` on a screenshot | Pairs that get confused, how much of the screen each role takes |

- **A role has one color in the whole game.** The blue of the ally is the blue of its bar, its icon and its circle. The interface has one accent of its own, that is not any of the four roles: an `extra-N` from `color-game`, or, if there is none, light and shape.
- **The interface does not go through the light.** The same code of color looks different on the piece, which is lit, and on the bar, which is not. Take the color of the bar from a **screenshot of the piece**, and compare side by side.
- Sizes of text are those of `typography`: they come from the platform, not from taste.

## Check

- [ ] Over the lightest, the darkest and the busiest screenshot of the game, everything important is read: text 4.5 to 1, large text and signs 3 to 1, measured at the **worst** point
- [ ] Blurred and in gray (`../art-direction-3d/scripts/screens.py`), the three most important things still stand out in the right order
- [ ] Someone who does not know the game says, in one second, how much life is left and where the danger comes from
- [ ] The interface does not hide where enemies enter
- [ ] 16:9, 16:10, 21:9 and the smallest screen; text at 200%; the longest language
- [ ] Only with the controller, one always knows where the focus is
- [ ] Color is never the only sign
- [ ] Cost measured in the fullest moment

## Output: `docs/design/ui.md`

```markdown
# Interface
What is always visible: / Only when it changes: / Only in a menu:
Where each information lives: | Information | Decision it serves | Place | Appears when |
Colors: role, code, where / Accent of the interface: / Letters: pair and sizes
Shape and material, and what was taken from the world:
Marks in the world: size, distance, what happens behind a wall and off the screen
Icons from models: camera, light, background
Drawn by: [system, camera or layer, after the effects]
Screens and shapes tested:
```

## Pitfalls

- **Designing over a flat background.** The scene is the background: use the worst screenshot.
- **Everything inside the world** because it is elegant. What must be read in half a second stays where the eye can find it.
- **A bar on every enemy, always.** With forty enemies, it is a second layer of enemies.
- **Drawing it before the tone mapping** and correcting the colors by hand.
- **Judging it still.** Over a moving scene, thin letters and lines disappear.

## Next

`create-ui` (Unity) or `ue-ui-umg-slate` (Unreal) to program it, `art-ui-2d` for flat pieces, `game-feel` for the response of buttons, `game-test-rounds` to test on each device.
