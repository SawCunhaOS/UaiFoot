# Sources

Read on 2026-12-30. "Not checked" means the rule is common practice and no source was opened for it.

## Font data

- Files, names, weights and licenses: https://github.com/google/fonts. This project is not affiliated with Google. Each family has its own license, and none of the font files comes with this skill.
- Heights, widths, digits, accents and pixel grid: measured by this project on the files, with `scripts/fontfile.py`.
- Uses, moods and notes: this project's own reading, made by looking at the fonts drawn. They do not come from the Google Fonts tags, which declare no license.
- `tools/fonts.py`, in the repository, rebuilds the list.

## Standards and guidelines

- Contrast, resize, reflow, text spacing: https://www.w3.org/TR/WCAG22/ and https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html. Criterion 1.4.12 asks that nothing breaks when the reader raises spacing; it does not set a default line height.
- Text size in games: https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/101 (kept as an archive that points to docs.xbox.com), contrast in 102, subtitles in 104.
- Subtitle size of 46 px and 40 letters: https://gameaccessibilityguidelines.com/if-any-subtitles-captions-are-used-present-them-in-a-clear-easy-to-read-way/
- Steam Deck: https://partner.steamgames.com/doc/steamdeck/compat. "Character height" is read here in the strictest way, as the height of a lowercase letter.
- Apple sizes and advice against thin weights: https://developer.apple.com/design/human-interface-guidelines/typography.md
- Room for translation: https://www.w3.org/International/articles/article-text-size

## Studies

- Letter size matters more than line spacing in the usual range (104 people): Rello, Pielot and Marcos, 2016, https://pielot.org/pubs/Rello2016-Fontsize.pdf. It recommends larger text than most sites use.
- Long lines are read faster, but people prefer moderate ones; comprehension barely changes: Dyson, 2004, https://gwern.net/doc/design/typography/2004-dyson.pdf
- Serifs made no meaningful difference (very small sample): https://pmc.ncbi.nlm.nih.gov/articles/PMC4612630
- Fonts made for dyslexia did not help: https://pmc.ncbi.nlm.nih.gov/articles/PMC5629233 (12 children, OpenDyslexic) and https://pmc.ncbi.nlm.nih.gov/articles/PMC7188700 (128 children, another font)
- Dark letters on light were easier at a glance: https://pmc.ncbi.nlm.nih.gov/articles/PMC5213401

## Web

- Growing sizes and zoom: https://web.dev/articles/baseline-in-action-fluid-type and https://www.smashingmagazine.com/2023/11/addressing-accessibility-concerns-fluid-type/. The largest size stays under 2.5 times the smallest.
- Stand-in font: https://developer.chrome.com/blog/font-fallbacks. Widths averaged here with Portuguese letter frequency, and measured on the Liberation fonts, which have the same widths as Arial, Times New Roman and Courier New.
- Loading: https://web.dev/articles/font-best-practices
- Tailwind names: https://tailwindcss.com/docs/theme
- German ruling on Google Fonts (Munich, 3 O 17493/20): https://www.activemind.legal/guides/ruling-google-fonts/
- iPhone zoom on inputs under 16 px: not checked at the source.

## Engines

- Unity 6.3: https://docs.unity.com/en-us/engine/6000.3/manual/uitoolkits/uielements/uie-work-with-text/uie-font-asset/uie-font-creator-properties
- Unreal: https://dev.epicgames.com/documentation/unreal-engine/using-signed-distance-field-text-rendering-in-unreal-engine
- Not checked: outline settings in both engines, pixel font settings, size units of Unreal.

## Licenses

- OFL questions: https://openfontlicense.org/ofl-faq/. Whether an engine's font atlas counts as a changed copy is not answered there.
- Windows fonts: https://learn.microsoft.com/en-us/typography/fonts/font-faq
- Apple fonts: https://developer.apple.com/fonts/
- Adobe Fonts: https://helpx.adobe.com/fonts/using/font-licensing.html

## Not checked, common practice

45 to 75 letters a line, number of sizes and weights, ratio of the scale, pairing, avoiding long capitals, digits of the same width, letters that look alike.
