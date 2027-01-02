---
name: font-maker
description: "Creates font files (TTF) with every Portuguese accent, as pixel fonts"
# full-description: Creates font files (TTF) with every Portuguese accent, as pixel fonts, title fonts for a game or brand, or fonts from a photo of the user's own lettering, and adds missing accents to open fonts. Use when someone wants to create, draw or generate a font, turn handwriting into a font, have a unique title font for a game, or fix a font that lacks ã, ç, º or other accents. Also use when they say "criar uma fonte", "fonte própria", "minha letra vira fonte" or "a fonte não tem acento". Not for choosing an existing font (typography), drawing a one-off logo, copying the look of a commercial font, or a font for long reading.
---

# Font maker

**Single goal:** a font file that installs, is spaced by eye, writes Portuguese and is the user's to use.

Reply in the user's language. Run `scripts/fontmaker.py` from this skill's folder with `uv run`, which brings the four packages it needs. Without `uv`: `pip install fonttools skia-pathops numpy opencv-python-headless`.

## Is making one the right answer?

- **Titles, scores, short labels, pixel art, a personal touch:** yes.
- **Paragraphs, long dialogue, a whole app:** no. Hundreds of letters and spaces have to be tuned for months. Choose one with `typography` and make only the title font.
- **"Like the font of that game or brand":** do not copy it. Ask what they like in it (heavy, narrow, worn) and make an original with those traits.

## Choose the way

| The user has | Command |
|---|---|
| An idea for a title | `strokes` |
| A pixel art game | `pixel` |
| Their own lettering, on paper or tablet | `template`, then `trace` |
| An open font without an accent | `complete` |

### Title font

```bash
fontmaker.py strokes --name "Sucata" --author "Ana" --weight 170 --width .8 --corner cut --radius .35 --stencil --worn 5 --out font-sucata
fontmaker.py strokes --name "Letreiro" --author "Ana" --weight 150 --radius .9 --inline --slant 10 --out font-letreiro
fontmaker.py strokes --name "Faixa" --author "Ana" --weight 128 --width .66 --radius .95 --contrast .8 --out font-faixa
fontmaker.py strokes --name "Calafrio" --author "Ana" --weight 128 --width .8 --corner sharp --contrast .85 --space 1.15 --rough 3 --drip 6 --out font-calafrio
```

| Option | Does |
|---|---|
| `--weight` | Thickness, 20 to 230. 110 is regular, 170 heavy |
| `--width` | 0.6 narrow, 1 regular, 1.4 wide |
| `--xheight` | Height of lowercase: 0.6 small, 0.72 regular, 0.85 tall |
| `--corner`, `--radius` | `round`, `cut` (industrial, sci-fi) or `sharp`; radius 0 to 1 |
| `--ends round` | Soft ends, friendly |
| `--contrast` | Horizontal strokes against vertical ones: 0.6 elegant, 1.3 strange, western |
| `--stencil`, `--inline`, `--worn 1-10`, `--slant` | Stencil bridges, a line inside, scratches, tilt |
| `--worn-size 0.5-3` | Size of each scratch. At 1 they vanish in small text: 1.1 for titles, 1.7 for menus, 2.2 for lines and numbers. Make one cut per use, and look at each in its real size |
| `--slice` | A blade through the letters, and the top half slips |
| `--rough 1-10`, `--drip 1-10` | Uneven border; drops running down |
| `--bounce 1-10` | Each letter tilts and jumps a little |
| `--flare -10 to 10` | Narrow top and wide feet, or the opposite below zero |

Starting points by genre. Change them; two games with the same recipe look the same.

| Genre | Recipe |
|---|---|
| Horror | `--weight 128 --width .8 --corner sharp --contrast .85 --space 1.15 --rough 3 --drip 6` |
| Suspense | `--weight 88 --width .66 --radius .6 --contrast .5 --xheight .64 --space 1.5 --slice` |
| Comedy | `--weight 165 --width 1.05 --ends round --radius 1 --bounce 7 --xheight .8` |
| Caricature | `--weight 170 --width .92 --radius 1 --contrast .62 --flare -6 --bounce 4 --xheight .84` |
| Post-apocalyptic | `--weight 170 --width .8 --corner cut --radius .35 --stencil --worn 5` |
| Arcade | `--weight 150 --radius .9 --inline --slant 10` |

**Give it something of its own.** The options alone make a clean, generic font. Change 3 to 6 letters that show up in the title: a JSON file with the lines of each one, passed in `--letters`. The format and all the starting letters are in `scripts/letters.py`; read only the ones to change.

```json
{"A": [1.05, "0,b 0,c 1,c 1,b|0,m 1,m"], "S": [0.95, "1,c 0,c! 0,m! 1,m! 1,b! 0,b"]}
```

### Pixel font

```bash
fontmaker.py pixel --name "Blocos" --author "Ana" --out font-blocos            # --bold, --wide
```

To change letters, write a text file with one letter per line, rows separated by spaces, and pass it in `--drawing`. Letters not in it come from `assets/pixel-base.txt`. Seven rows above the baseline, two below.

```text
A .###. #...# #...# ##### #...# #...# #...#
```

Accents are built from the letter. Native size is 12 px: use whole multiples, without smoothing.

### The user's lettering

```bash
fontmaker.py template --out letter-sheet.png
fontmaker.py trace photo.jpg --name "Letra da Ana" --author "Ana" --out font-ana
```

1. Send the sheet. They print it and fill it with a dark pen, or draw over it on a tablet.
2. Photo from above, whole page, even light. The four black squares must show; the script straightens the page with them.
3. Empty boxes are fine: the script says which letters are missing. Accents, quotes, dashes and € are built from what they drew.
4. Thin or broken letters: raise `--ink` (140 to 180). Shaky line: `--smooth 2`. Losing detail: `--smooth 0.5`.

Only lettering the user made or may use. A photo of a printed font is a copy of that font.

### Missing accents

```bash
fontmaker.py complete OpenFont.ttf --name "New Name" --author "Ana" --out font-completa      # --add "ãõº" for only some
```

It takes the mark from another letter of the same font when there is one; that looks best. When it says "drawn by the skill", look closely. It works on fonts with an open license (OFL, Apache), asks for a new name, and the result keeps the license of the original. It does not touch other fonts: changing a paid font depends on the contract.

## Look before delivering

Each command writes `proof.html`. Turn it into an image and **look**, at large and at small size:

- Do `ã` and `à` look different? Do `I`, `l` and `1`? Does `e` look like `a` or `o` in the heavy ones? Do `D` and `O`, or `U` and `V`, look the same after the effects?
- Does any inside close up? Lower `--weight` or raise `--width`.
- Is the spacing of `HHOHOO` and `nnonoo` even? Adjust `--space`.
- Write the real title with `fontmaker.py proof FONT.ttf --text "Meu Título" --out DIR`.

Fix and run again: it takes seconds. Then run `typo.py check` from the `typography` skill on the file. In a font of the user's own it answers `ASK` about the license; that is expected, because the owner is the user.

`typo.py build --title Sucata-Regular.ttf --text Barlow ...` sets sizes for the new font with a text font beside it.

## Deliver

The TTF, an image of the proof, the command with its options (it makes the same font again), and the limits: one weight, no true italics, Latin letters only.

**License.** `--license private` is the default: all rights to the author. `--license ofl` lets anyone use and change it; ask before choosing it for them, because it cannot be taken back. Put the real author in `--author`. This is not legal advice.
