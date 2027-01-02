# Sources

Read this only for questions about origin, licenses or redistribution.

- **Book:** *A Dictionary of Color Combinations*, from the work of Sanzo Wada (1883-1967), published by Seigensha. This skill carries only color values, names, combination numbers and order.
- **`print` values and names:** https://github.com/mattdesl/dictionary-of-colour-combinations (MIT).
- **`vivid` values and color order:** https://github.com/Asia-Dev-Team/a-dictionary-of-color-combinations (MIT), based on https://github.com/dblodorn/sanzo-wada. The `vivid` values are also the ones in the Figma community file by HexPot.
- **Volume 2** (Seigensha, 2020): colors, CMYK and combination numbers from https://github.com/wassilyevich/sanzo-color (MIT). CMYK turned into sRGB with the same profile and settings as volume 1 (U.S. Web Coated SWOP v2, relative colorimetric, black point compensation). The conversion was tested on volume 1: 153 of 159 colors within 1 step per channel, the largest difference 8.
  - 171 colors: most are the ones of volume 1 under the same or a corrected spelling, and this data keeps the volume 1 spelling. 19 entries were added: colors not in volume 1, plus the ones whose CMYK differs between the books, marked "(vol. 2)".
  - One correction: `v2-17` had no Ochre Red in the source; the original card has it.
  - Card order and share of the first color of `v2-1` to `v2-72`: measured by this project on photographs of the original cards of 1934-35, digitized by the National Diet Library of Japan and marked public domain there (copies kept in https://github.com/adrian729/wada-sanzo-colors). The order equals that project's own reading in 64 of 72; the known differences are between twin colors with one name in the book (Grayish Lavender A and B, Eugenia Red A and B).
  - Themes of `v2-73` to `v2-233`: headings read at https://shikifucodex.com on 2026-12-30, on both sides of each of the five limits and on samples inside the groups. Plates not read are assumed to follow their neighbors.
  - The original monthly series is in the National Diet Library of Japan, marked public domain there: https://dl.ndl.go.jp/pid/1191847
- **Check on 2026-12-30, volume 1:** the two datasets agree on the colors of all 348 combinations. One typo fixed ("Calamine BLue"); other old spellings kept.

## Skills studied to make this one

| Skill | License | What came from it |
|---|---|---|
| Asia-Dev-Team/a-dictionary-of-color-combinations | MIT | Data above; say how far a given color is from the book; offer several options; roles are a suggestion |
| Rayed-Hasan/sanzo-wada-skills | MIT | Everyday mood words, matching by kind of project, readable-only filter, 60/30/10 |
| Averyy/sanzo-wada-1933-color-combos | None found | Ideas only: one leading color with real area, no gradients, keep the combination whole, brand color stays exact |
| indi256s/wada-colours | None found | Ideas only: search by mood, random draw for variety |

No code was copied from any of them, and no data from the last two.

- **Color blindness simulation:** Machado, Oliveira and Fernandes (2009), severity 1.0. **Color space:** OKLab, by Björn Ottosson.

## Light, shadow and tone (read on 2026-12-30)

- Shadows take the complement of the light; cool light with warm shadows looks artificial: James Gurney, https://gurneyjourney.blogspot.com/2008/05/induced-color.html
- Shadows go cool and not black, rim highlights instead of dark outlines: Mitchell, Francke and Eng, *Illustrative Rendering in Team Fortress 2* (Valve, 2007), https://www.cs.princeton.edu/courses/archive/fall07/cos597B/papers/mitchell-team-fortress.pdf
- Hue shifting along a ramp: https://www.gamedev.net/articles/visual-arts/color-palettes-r4964/
- Distance lowers contrast and detail and cools the color: Coalinga College, *Drawing Perspectives*, 5.4 (LibreTexts)
- Neutral against ACES in URP: Unity 6 manual, Tonemapping Volume Override
- Lighter surfaces and less saturated colors in dark themes: https://m2.material.io/design/color/dark-theme and https://atlassian.design/foundations/elevation

- Shadow as base color times a tint of the material, with reddish skin: Junya C. Motomura, *Guilty Gear Xrd's Art Style*, GDC 2015, https://www.ggxrd.com/Motomura_Junya_GuiltyGearXrd.pdf
- Form shown by a warm to cool change and not only by darkening: Gooch, Gooch, Shirley and Cohen, SIGGRAPH 1998
- Strong colors look brighter than their luminance: Helmholtz-Kohlrausch effect, https://en.wikipedia.org/wiki/Helmholtz%E2%80%93Kohlrausch_effect
- A tone gap of 50 ensures 4.5:1, and of 40 ensures 3:1: Material Foundation, HCT source. Here L* is computed from the CIE formula, with no code from there.
- APCA was considered as second opinion and left out: its license covers web content only and forbids changes to the method. To use it, open the official calculator at https://apcacontrast.com

The exact numbers of each light, edge, distance tone, material tint, the strong color limits and the 15% of danger are this skill's own choices.

## Licenses

### mattdesl/dictionary-of-colour-combinations

The MIT License (MIT)
Copyright (c) 2020 Matt DesLauriers

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.
IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM,
DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR
OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE
OR OTHER DEALINGS IN THE SOFTWARE.

### Asia-Dev-Team/a-dictionary-of-color-combinations

MIT License

Copyright (c) 2026 Asia Dev Team
Copyright (c) 2024 Dain Blodorn (color data, https://github.com/dblodorn/sanzo-wada)

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

### wassilyevich/sanzo-color

MIT License

Copyright (c) 2025 Daan Van Cauteren

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
