---
name: color-site
description: "Turns a color combination or a brand color into a readable light and dark theme"
# full-description: Turns a color combination or a brand color into a readable light and dark theme for a website, app or PWA, exported as CSS variables and a Tailwind theme, with every text pair tested for contrast. Use when creating or changing the color theme of a site or app, adding a dark theme, making color tokens, or building a theme from a brand color. Also use when they say "cores do site", "tema escuro" or "tokens de cor". Not for finding the combination (color-palette), game scenes (color-game), chart colors or page layout.
---

# Color on the site

**Single goal:** deliver a light and a dark theme in which everything is readable.

**Script.** `wada.py` below is `../color-palette/scripts/wada.py`, counted from this skill's folder. Run it with `uv run` or `python3`; it needs no packages.

If the project has `.skill-cores/config.toml`, read it first: the tone and the combination written there are already decided. Without a combination yet, choose one with `color-palette`. Reply in the user's language.

## Build

```bash
wada.py build 170 --mode site --lang pt --out palette-170
wada.py build 170 --mode site --brand "#6b2d5c" --lang pt --out palette-170   # keeps the brand color exact
```

The build writes `tokens.css` (light, dark by system preference or `data-theme`), `tailwind-theme.css` (Tailwind v4), `palette.json` and `preview.html`.

## Use the tokens

- `primary`, `secondary`, `accent` are the exact colors, for filled areas. Text on them uses `on-primary` and so on.
- With more than three colors, the others come as `extra-1` and `on-extra-1`, for categories, illustrations or section backgrounds.
- For colored text or links use `primary-text`; for icons, bars and outlines use `primary-ui`. They are the same hue moved lighter or darker until readable. Using `primary` directly as text is the usual mistake.
- **Depth:** `surface` for quiet areas, `surface-raised` for cards, `surface-overlay` for menus and dialogs, `shadow` for the shadow color. In the dark theme shadows vanish, so what is on top gets lighter.
- **Buttons:** use `primary-soft` with `on-primary-soft`. It equals `primary` in the light theme and is lighter and less saturated in the dark one, where strong colors seem to vibrate. Use `primary` itself for the logo and the brand area.
- `background`, `surface`, `text`, `border` are derived from the combination, for light and dark.
- `--brand` keeps an existing color exact: it takes the place of the nearest color in the combination. The build says how near it was; over 13, choose another combination.
- Contrast follows WCAG AA: 4.5:1 for text, 3:1 for interface parts. The script reports every pair; fix any FAIL before delivering.
- **Second opinion on contrast:** the contrast ratio is generous with dark pairs, so the script also looks at the tone gap (CIE L*, 0 to 100). When a pair passes with a gap under 50, the line says so: use it bold or at 18px and up. Derived text colors already meet both.
- A note marks strong colors on the dark theme, which look brighter than measured: small areas only.
- Share of the screen, as a start: 60% background, 30% surfaces and the leading area, 10% accent.
- Error, warning and success are not in the book. Keep the project's own, and check them against `primary` so that a red brand does not look like an error.

## Deliver

Fix any FAIL first. Fonts and text sizes are chosen with `typography`. Then give the credit line ("Combination #170 from Sanzo Wada's *A Dictionary of Color Combinations*"), the role of each color with hex, and what was derived or adjusted. If other skills handle the interface design, this one only supplies the colors; they decide the rest.
