---
name: typography
description: "Chooses fonts and sets type rules for websites, apps and games"
# full-description: Chooses fonts and sets type rules for websites, apps and games, with measured open fonts, side by side comparison, text sizes, CSS and Tailwind tokens, Unity and Unreal values, and checks of a font file for Portuguese accents and license. Use when someone asks which font to use or which fonts go together, wants a type scale, text sizes, line height or subtitles, finds text hard to read, or needs to know if a font may be used in a site or a sold game. Also use when they say "tipografia", "que fonte usar", "tamanho da letra" or "a fonte não tem acento". Not for colors (color-palette), creating a font (font-maker), drawing a logo, or writing the text itself.
---

# Typography

**Single goal:** text that is easy to read, has a voice of its own and may legally be used.

Reply in the user's language. Run `scripts/typo.py` from this skill's folder with `uv run` or `python3`; it needs no packages. Do not read `data/fonts.json` into context: the script filters it.

## Before choosing

1. **Look for fonts already decided:** `[type]` in `.skill-cores/config.toml`, the CSS, the Tailwind theme, the engine's font assets, a brand guide. Approved fonts stay; run `check` on their files and set only sizes and rules. Changing them is the user's call.
2. **Say what the text does.** Reading for minutes, scanning a dashboard, a number seen for half a second in a fight. That decides the text font; the mood decides only the title.
3. **Know the languages.** Portuguese needs `ã õ ç` and accented capitals. Many free display fonts lack them.

## Choose

```bash
typo.py pairs --mode game --mood industrial,worn        # title + text; --seed 2 for others
typo.py pairs --mode site --mood calmo
typo.py search --use numbers --mode game                # title, text, numbers, mono or pixel
typo.py show "Young Serif"
typo.py compare "Black Ops One + Barlow" "Special Elite + PT Sans" "Staatliches + Public Sans" --out type-options --download   # a third name shows another font for numbers
```

Moods: `calm warm playful elegant vintage retro medieval futuristic technical industrial serious neutral bold energetic handmade worn horror pixel`. Portuguese words work too.

- **Offer 3 pairs that differ from each other, and always show them drawn.** Open `compare.html`, or turn it into an image. Names mean nothing to most people. Recommend one and say why.
- **Pairing is taste, not science.** The list is a start. What works: one font with character for titles, one plain for text, clearly different or the same family. Two fonts that almost match look like a mistake.
- **Do not fall back on the same few.** Inter, Roboto, Poppins, Montserrat, Playfair Display and Fraunces turn up in most AI-made pages. They are good fonts; choose them for a reason, not by habit. The search already pushes the common ones down.
- **One or two families, two or three weights.** In a game, a third for numbers is fine if it is a narrow or wide version of the text font. Each one more costs loading time and blurs what matters.
- The measured list has 117 open families. Any other font works too, after `check`: write its file in place of the name, as in `--title MyFont.ttf`. To make a new font, or add an accent one lacks, use `font-maker`.

## Rules for any use

| Rule | Value | What it is |
|---|---|---|
| Contrast of text | 4.5:1; 3:1 from 24 px, or 18.66 px bold | Standard (WCAG AA) |
| Text grows to 200% without losing content | Test it | Standard (WCAG AA), and Xbox guideline |
| Line height of running text | About 1.5 | Convention |
| Line length | 45 to 75 letters, never over 80 | Convention; 80 is WCAG AAA |
| Sizes in a project | 5 to 7 | Convention |
| Paragraphs aligned to one side, not justified or centered | | Convention; not justifying is WCAG AAA |

- **Line height of titles comes from the font.** In Portuguese, `Á` and `Ç` hit the next line when it is tight. The build measures each font and never goes under what it needs.
- **Same number, different size.** 16 px of EB Garamond looks smaller than 16 px of Inter, because its lowercase is short. The build makes up for it.
- **Thin and small ask for more contrast** than the minimum. Check with `typo.py contrast "#6b6b6b" "#ffffff" --size 13 --weight 300`.
- **Numbers that change** (timer, money, health, tables) need digits of the same width, or they jump. `show` and `check` tell whether the font has them or needs `tnum` turned on.
- **Codes and names typed by people:** avoid fonts where `I`, `l` and `1` look the same.

Do not repeat these as facts; the studies found do not support them: "serif is easier to read" (or sans), "OpenDyslexic helps dyslexia", "WCAG demands line height 1.5", "dark mode is easier to read".

## Website or app

```bash
typo.py build --title "Young Serif" --text "Hanken Grotesk" --mode site --lang pt --out type-site --download
```

`--mono` adds a code font; `--ratio 1.2` flattens the scale for dashboards, `1.33` opens it for a landing page. It writes:

- `typography.css`: font files, 7 sizes that grow with the screen and still answer to zoom, line length measured for the font, and a stand-in system font stretched to the same width, so the page does not jump while loading.
- `tailwind-type.css` (Tailwind v4), `woff2.sh`, `typography.json`, `preview.html` and `FONTS.md`.

Then:

- In Tailwind, import in this order: `tailwindcss`, `typography.css`, `tailwind-type.css`. In another order, titles lose their size.
- Run `woff2.sh` and copy the `woff2` folder to where the site serves `/fonts`. Loading from Google's servers sends each visitor's address to Google; a German court ruled against that in 2022. What Brazilian law says about it was not checked.
- Set `lang="pt-BR"` on the page; hyphenation and screen readers depend on it.
- Preload only the file of the text that shows first.
- In an installable app, put the font files in the offline cache.

## Game

```bash
typo.py build --title "Black Ops One" --text Barlow --mode game --platform pc,tv,deck --lang pt --out type-game --download
```

`--numbers` sets another font for the HUD. It writes `type_scale.csv` (Unreal data table: fields `Font`, `File`, `SizePx1080`, `Weight`, `LineHeight`, `Use`), `TypeScale.cs`, `static-weights.sh` (when a font comes in a variable file), `unity-characters.txt`, `typography.json`, `preview.html` and `FONTS.md`.

| Screen | Least | Source |
|---|---|---|
| PC, VR | 18 px at 1080p, from the top of `b` to the bottom of `p` | Xbox guideline 101 |
| TV, console | 26 px at 1080p, measured the same way | Xbox guideline 101 |
| Steam Deck | Letters 9 px tall at 1280×800; 12 advised | Valve requirement |
| iPhone | 11 pt; 17 is the default | Apple |

These are heights of the drawn letter, **not** the font size typed in the engine. The build converts for each font.

- **Subtitles:** 46 px or more at 1080p, up to 40 letters a line, 2 lines, name of who speaks, and a background whose opacity the player sets.
- **Text over the scene:** measure contrast at the worst spot. A dark panel solves most cases; next, a dark outline.
- **Titles may be hard to read, text may not.** If the text font has a strong style, offer a plain option in the settings.
- **Other languages:** a 10-letter English label can take 2 to 3 times the room. Leave slack and keep text out of images.
- **Pixel fonts:** whole multiples of the native size, no smoothing. Good for labels, tiring in paragraphs.
- **Unity:** one font asset for each weight in use, from the file named in `TypeScale.cs`; interface scaled from 1920×1080; Character Set `Unicode Range (Hex)` with the content of `unity-characters.txt`; signed distance field for text that changes size; a fallback font for player names. Turn on tabular figures if the build says so.
- **Unreal 5.5 or later:** Project Settings > Engine > User Interface > UMG Fonts > Enable Distance Field Font Rasterization, then the same option on the font face. Look closely at small and thin text, which gets worse with it.
- Compare the size on a screenshot with `preview.html`: engines measure font size in different units.

## Check a font

```bash
typo.py check MyFont.ttf --for game --chars "ação às três"
```

It reads the file: accents, license, whether embedding is allowed, digits, real height, and size. `FAIL` blocks; `ASK` needs the contract. It reads TTF, OTF and WOFF, not WOFF2.

- **OFL and Apache:** free in sites and sold games. Ship the copyright and the license text; `FONTS.md` has them ready for the credits.
- **Reserved name (OFL):** a copy with characters removed cannot keep the name. `woff2.sh` already keeps those whole.
- **"Free for personal use" is not free** for something sold or published.
- **Paid fonts:** a desktop license usually does not cover site, app or game. They are sold apart.
- **Windows, Apple and Adobe Fonts do not go inside a game,** even though they are on the computer.
- This is not legal advice: for a paid font, the contract decides.

## Deliver

The pair and why, the sizes, what was measured and what is taste, the license of each font, and what was not tested. When the user approves, write the names in `[type]` of `.skill-cores/config.toml` (add the section if it is missing) and in the project's design doc, so the next session does not choose again.

If other skills handle the art direction or the interface, this one only supplies the type; they decide the rest. Sources and studies: `references/sources.md`.
