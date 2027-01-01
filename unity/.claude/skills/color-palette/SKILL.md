---
name: color-palette
description: "Finds color combinations from Sanzo Wada's two books (581 in total) by mood"
# full-description: Finds color combinations from Sanzo Wada's two books (581 in total) by mood, color, season or theme, and shows the books as a page to browse. Use when someone needs a palette or color scheme and has none yet, asks which colors go together or which colors to use, mentions Sanzo Wada or A Dictionary of Color Combinations, or wants to see a combination by number. Also use when they say "paleta", "que cores usar" or "combinação de cores". Not for turning the choice into game files (color-game) or site tokens (color-site), testing existing colors (color-check), chart colors or photo color grading.
---

# Color palette

**Single goal:** help the user choose one combination that fits the project.

The book gives colors that look good together. It does not say which one is the enemy or whether button text is readable: that comes after, in `color-game` or `color-site`.

Reply in the user's language. Color names stay in English, as in the data.

## Before choosing

1. **Look for colors already decided:** `.skill-cores/config.toml`, art guide, `tokens.css`, `tailwind` config, brand color, what the user said before. An approved palette is not replaced: test it with `color-check`, or start from its main color with `--color`. Changing it is the user's call.
2. **Set the mode.** `game` for what appears in the game world, `site` for pages, apps and PWAs. A game's landing page is `site`, using the same combination number as the game.
3. **Set the tone, one per project.** The two versions of the same color differ a lot, and mixing them breaks the harmony.
   - `print`: softer, close to the printed book. Default for sites, somber or realistic games.
   - `vivid`: saturated. Good for cartoon, arcade and humor. Volume 1 only.
4. Missing the mood? Infer it from the project and say what you assumed. Ask only if there is no clue at all.

## Search

Run `scripts/wada.py` from this skill's folder with `uv run` or `python3`. No packages needed. Do not read `data/wada.json` into context: the script already filters it.

```bash
wada.py search --mode game --tone vivid --mood playful,warm
wada.py search --mode site --color "#6b2d5c"          # hex or name; also looks at close neighbors
wada.py search --mode site --mood calm --readable     # two of its own colors work as text and background
wada.py search --mode game --mood bleak --seed 7      # other options, when the first list was not liked
wada.py search --mode game --season winter            # or --month 12; volume 2 only
wada.py search --mode site --theme kimono             # or clothes, tapestry, ceramics, print, others
wada.py show 170                                      # v2-15 for volume 2
wada.py catalog --volume 2 --lang pt --out volume2.html   # one page with every combination, to browse
```

Moods, combinable with commas (Portuguese words also work, like `calmo` or `sombrio`):

- Measured: `warm cool balanced`, `vivid medium muted`, `light mid dark`, `contrast`
- Everyday: `calm serene cozy earthy energetic playful elegant dramatic soft vintage bleak neon`

They are computed from the colors; Wada did not label them, so do not present them as his. Start from these and adjust:

| Project | Try |
|---|---|
| Post-apocalyptic, horror | `bleak`, `--scene dark` |
| Cartoon, food, toys | `playful,warm`, `vivid` tone |
| Sci-fi, arcade | `neon`, `vivid` tone |
| Mystery, investigation | `elegant` or `vintage`, `--scene dark` |
| Health, daily care, reading | `calm` or `soft`, `--readable` |
| Shopping, food delivery | `cozy` or `energetic` |
| Finance, dashboards, admin | `cool,muted`, `--readable` |

If nothing matches, drop one condition. If the script says a color is "not close" to anything in the book, tell the user instead of hiding it.

The search ranking measures separation, not taste. Read the list, pick **3 options that differ from each other**, and say in one line what each one feels like in this project. Build the finalists with `color-game` or `color-site` and show each `preview.html`, as an image if the user cannot open it. Recommend one.

## The two volumes

| | Volume 1 | Volume 2 |
|---|---|---|
| Numbers | `1` to `348` | `v2-1` to `v2-233` |
| Colors in each | 2 to 4 | 2 to 9 |
| Tones | `print` and `vivid` | `print` |
| Contents | General combinations | `v2-1` to `v2-72`: six for each month. `v2-73` to `v2-233`: 1930s clothing, interiors and graphic design |

- Search covers both unless `--volume` says otherwise. Use volume 2 for more than four colors (`--size 6`), for a season, or for a period feel.
- **Months are the ones in Japan.** `--season summer` is June to August. In the southern hemisphere, pick the season by its name, not by the local month.
- **The monthly cards show how to use the colors, not only which.** One color fills 53% to 78% of the card and the others are thin bands. `v2-1` to `v2-72` are in card order: the first is the large one, and `show` gives its share. Follow it: that color for the scene or the leading area, the rest as accents.
- `v2-73` to `v2-233` come from real designs of the time: kimono 73-104, clothes and accessories 105-154, tapestry and carpets 155-164, earthenware and lacquerware 165-185, books, posters and wrapping paper 186-207, others 208-233. Their colors are grouped by family, without the book order. The object itself (a parasol, a dress) and where each color sits on it are not in the data: do not make them up.
- When someone wants to see or get to know the book, build the `catalog` and show it before suggesting anything.
- Always write the `v2-` prefix when naming a combination of volume 2.

## Rules for any use

- **Take one combination whole.** Mixing colors from two combinations, or adding a new hue, loses what the book gives. Need more tones? Make them lighter or darker from the same set; the build already does.
- **Let one color lead.** Give it a real area (the scene, a header, a full section). Small colored buttons on a white page waste the combination.
- **Avoid gradients between two of the colors.** The middle is a color nobody chose, often a muddy one. Shades of the same color are fine.

## Deliver

One line of credit: "Combination #170 from Sanzo Wada's *A Dictionary of Color Combinations*" (add "vol. 2, #15" for `v2-15`). When the user approves, record the number and tone in `.skill-cores/config.toml` if it exists, and in the project's art or design doc, so the next session does not choose again.

Next step: `color-game` for a game, `color-site` for a site or app.

Data sources, studies and licenses: `references/sources.md`.
