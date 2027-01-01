---
name: art-direction-2d
description: "Defines the art direction of a 2D game on one page, with style, palette"
# full-description: Defines the art direction of a 2D game on one page, with style, palette, sprite size, outline, light, view and an asset list with time estimates, and records each asset's license. Use when the user mentions visual style, art direction, palette, style guide, game resolution, drawings that look like they come from different games, an asset list or placeholders. Not for a 3D game (art-direction-3d), drawing (art-pixel, art-painting-2d) or choosing a program (art-tools-2d).
---

# 2D art direction

**Single goal:** decide, before drawing, the rules that make every piece look like the same game.

**Team:** references and program versions with `game-researcher` (Haiku). Independent pieces go to one `game-artist` each, after the style is approved, and `game-art-reviewer` looks at them. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research before deciding

1. **How it works:** read `concept.md` or `game.md`. Art serves the experience, not the other way around. If `docs/design/story/bible.md` exists, the look, colors, object and poses of each character come from its sheets (`gd-story-bible`), and the framing of special scenes from `docs/design/story/storyboards/`.
2. **How it is applied:** 5 games with the desired feeling, beyond the obvious. What repeats: outline, color, proportion?
3. **What is expected:** who draws, with what practice and how many hours per week?

## Choose the style by what can be finished

| Style | Cost per frame | Best for | Watch out |
|---|---|---|---|
| 16×16 pixel art | Low | Prototype, many creatures and items | Little detail: the silhouette does everything |
| 32×32 pixel art | Medium | Most one-person games | Animation already weighs |
| 64×64 pixel art or more | High | Few, very expressive characters | Each frame becomes a painting |
| Simple shapes, vector | Low | Humor, puzzle, UI | Careless use looks like an app |
| Hand painting | High | Mood, still scenery | Animating is expensive: use cutouts with bones |

Run the **one-day test**: a character, an enemy and a piece of scenery **in the style**, inside the engine, with the game running. Liked it and it fit in the day? Multiply by the list and see if it fits the schedule. Only then decide.

## Rules to lock

1. **Internal resolution** and character size. In pixel art the screen is a whole multiple: 320×180 fits exactly in 720p, 1080p, 1440p and 4K. So does 640×360.
2. **Pixels per unit:** a single value for everything. Mixing sprites of different scales is the flaw that most gives away amateur work.
3. **View:** side, top, three-quarter or isometric. Changing later means redoing everything.
4. **Palette:** 16 to 32 colors for the game. If the `color-palette` skill is installed, load it to offer 3 combinations, then `color-game` to build the approved one, with roles, light and shadow. Otherwise pick a ready one (Lospec has hundreds) and adjust. Reserve one color **only** for danger and another **only** for pickups.
5. **Fonts:** with `typography`, if installed: 3 pairs drawn, for the user to choose. A letter of the game's own, `font-maker`.
6. **Outline:** none, black, or the piece's darkest color. One rule for all characters.
7. **Light, painted or real:**
   - **Painted** in the drawing: where it comes from, always the same. Simple, and works everywhere.
   - **Real**, in the engine (Light 2D in Unity's URP, lit sprite material in Unreal): the drawing stays almost without a directional shadow, and a normal map gives the volume. It costs one more image per piece. `unity-2d-lighting`.
   - In both: color of the shadow (never pure black), shadow of contact under what touches the ground, and what may glow.
8. **Separation:** character with more contrast than the scenery. Lighter or duller background.
9. **Reading order:** what is seen first, second and third, and by which channel: color, shape, light, movement.
10. **Camera and zoom:** how many pixels tall the character is on the screen, at each zoom. Up to about 60, only silhouette and two colors exist.
11. **Effects:** in the same style and pixel size, short, with the strongest brightness reserved for danger and big hits. At most three flashes per second, with an option to reduce.
12. **States:** how each piece looks when hurt, disabled, selected, destroyed. Shape or movement changes, not only color.
13. **Budget:** how many large transparent layers over each other, and the size of the sheets. Measure in the fullest scene (`code-performance`).
14. **Target picture:** one picture of the game being played, with interface, enemies and effects. It is the measure for each new piece.

## The tests

- **Silhouette:** paint everything black. Can you still tell who is who?
- **Grayscale:** remove color. Does the character pop from the background?
- **Real size:** 1 meter from the screen, or on the phone, is it readable?

The sheet with gray, blur, three tones and small size comes from a screenshot:

```bash
uv run ../art-direction-3d/scripts/screens.py screen.png --out .skills-jogo/evidence/sheet.png
```

If `color-check` is installed, run it on a screenshot too: it measures contrast and simulates color blindness.

Color is never the only signal: add a shape or icon, for people who do not distinguish colors.

## Options to choose

Show them drawn, from `.skills-jogo/evidence/`. Only the chosen one enters `docs/design/art/` (`../game-maestro/references/templates.md`, "Images").

## Asset list

Count **frames**, not pieces. An enemy with idle (4), walk (6), attack (6) and death (5) is 21 drawings.

```markdown
| Piece | Size | Animations and frames | Priority | State | Author and license | Hours |
```

Start with a **colored rectangle of the right size**. The game is proven without art. Drawing before the prototype is throwing drawings away.

## Origin and license

Every piece that is not yours enters the list with author, address, license and date. Where to get them, site by site: `../art-direction-3d/references/libraries.md`. CC0 allows everything; CC-BY requires credit; NC does **not** work for a sold game; "free" without a written license does not work. The same goes for fonts and sound.

**Generative AI:** this set draws with programs, not image generators. Using one is the user's decision, changes the art direction and must be declared in the store (`store-steam`). Ask beforehand, never midway.

## Output: `docs/design/art.md`

```markdown
# Art
Feeling in three words: / References and what to take from each:
View: / Internal resolution: / Pixels per unit: / Character:
Palette: [.gpl or .hex file, and the combination number if it came from `color-palette`] / Danger color: / Item color:
Fonts: / Outline: / Light, painted or real: / Shadow: / What glows: / Background versus character:
Read first, second, third: / Character on screen: ___ px
Effects: / States: / Budget: / Target picture:
Never:
## Pieces
## Origin and license
```

## Check

- Two pieces made on different days look like the same game.
- The listed hours fit `scope.md`. If not, cut frames, then pieces, and only last change the style.

## Pitfalls

- **Choosing the style you admire** instead of the one you can repeat a hundred times.
- **Mixing ready-made packs** without repainting them to the same palette.

## Next

**Before asking for a piece**, a short sheet: what it is for, silhouette, size, colors by role, animations and what may be invented. `art-tools-2d`, `art-pixel` or `art-painting-2d`, then `art-animation-2d`, `art-background-2d`, `art-ui-2d` and `art-import-2d`. For the colors, `color-palette`, and for the letters, `typography`, if installed.
