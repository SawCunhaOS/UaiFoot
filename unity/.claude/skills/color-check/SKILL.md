---
name: color-check
description: "Tests colors that already exist, as a list of hex codes or a screenshot"
# full-description: Tests colors that already exist, as a list of hex codes or a screenshot, for contrast, separation and color blindness, and measures how much of the screen each color takes. Use when someone asks if colors are readable or accessible, if a game or site works for color blind people, if two things look too alike, or if there is too much of one color on the screen. Also use when they say "atende daltonismo", "contraste" or "dá para distinguir". Not for choosing new colors (color-palette) or for a full accessibility audit.
---

# Color check

**Single goal:** say, with measurements, whether these colors work and which pair fails.

**Script.** `wada.py` below is `../color-palette/scripts/wada.py`, counted from this skill's folder. Run it with `uv run` or `python3`; it needs no packages.

Reply in the user's language. Do not swap the palette here: point out the pair and the smallest fix.

## List of colors

```bash
wada.py check "#1f282c" "#007190" "#f3a257" --labels scene,player,danger
```

It gives the contrast ratio, the tone gap and the separation in normal vision, three kinds of color blindness and grayscale.

- Text needs 4.5:1, large text and interface parts 3:1 (WCAG AA). Pass with a tone gap under 50: only bold or at 18px and up. For thin or small letters, use `typo.py contrast` from the `typography` skill, which takes size and weight into account.
- Separation under 12 is weak. That limit is this skill's rule of thumb, not a standard.

## Color blindness on a screenshot

The palette test is only the first filter. Light, glow, edges and shadow move the colors, and a palette that passed can fail in the game: yellow scrap and red cars, 22 apart in the palette, ended 5 apart under deuteranopia. Before calling a palette safe, test a screenshot.

```bash
wada.py vision shot.png --at enemy=453,141 --at scrap=465,106 --at tower=489,201 --out sim
```

1. Take the shot with everything that matters visible, in the hardest light. Pause the game first, so nothing moves.
2. Look at the image and give points with `--at name=x,y`, two or three per thing, on the lit side **and** on the shaded side. `--palette` finds the roles alone, but it is a rough first look: it can take a brown rock for an enemy.
3. Fix each CONFUSED pair by lightness first (one clearly darker), then add a shape. Changing only the hue rarely helps.
4. Take a new shot and run it again.

"Needs color to tell apart" is for the gray view: not an error, but that pair depends on hue alone, so give it an icon or a pattern.

This is a calculation at full severity, not a test with people. Say so when reporting.

## How much of the screen

```bash
wada.py area shot.png --palette palette-194/palette.json --top 8 --bottom 24   # percent of interface to skip
```

`area` reads a PNG screenshot and gives the share of each role. The scene should lead. Over 15% of danger, red stops being an alarm; the limit is this skill's rule of thumb. Take the shot in the busiest moment of the game, not in an empty map. If "other" is over 40%, crop the interface before trusting the numbers.

## Deliver

Each pair that fails, the number, and one fix for it. Then what was not tested. To change the colors, continue in `color-game` or `color-site`.
