---
name: game-localization
description: "Prepares and translates a game into other languages"
# full-description: Prepares and translates a game into other languages, from text outside the code to keys with context, fonts, plurals, choice of languages, translators, fake translation to test the screens, review in the running game and the store page, in Unity and Unreal. Use when the user mentions translating the game, localization, another language, text that does not fit, missing accents, string tables, which languages are worth it, or a translation that sounds wrong. Not for writing the original lines (gd-dialogue), choosing fonts (partner typography) or naming the game (gd-naming).
---

# Localization

**Single goal:** whoever plays in another language does not notice that it was translated.

**Team:** `game-programmer` prepares, `game-tester` goes through the screens. Translation and its review are done by **people** who speak the language, one different from the other. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Prepare from the first screen

Even if the game comes out in one language, this costs almost nothing now and weeks later:

1. **No player text in code, scene or image.** Each has a key.
2. **Whole sentences.** Never glue pieces: "You have " + n + " towers" does not work in other languages. Use one sentence with a space for the value.
3. **Plural and gender** by the engine's rules (smart strings in Unity, text formatting in Unreal). There are languages with more than two plurals.
4. **Context for the translator** in each key: who speaks, to whom, tone, where it appears, maximum of letters. `lines.csv` of `gd-dialogue` already has it.
5. **Screens that stretch:** leave slack. A label of up to 10 letters can take 2 to 3 times the room, and a paragraph about 1.3 (table in `../gd-dialogue/references/production.md`).
6. **Fonts** with the characters, and a fallback one: `typography`, option `--lang`, if installed. Without it, write a line with every accented character and look for empty squares.
7. Numbers, dates and money by the region.

## Unity and Unreal

| | Unity | Unreal |
|---|---|---|
| System | *Localization* package: string and asset tables, one per language | *Localization Dashboard*: Gather, Export, Import, Compile |
| Text in code | Reference to the key | `FText` from a **String Table**. `LOCTEXT` can be translated, but keeps the text in the code: only for tools and tests. Never `FString` |
| Exchange with the translator | CSV, XLIFF or Google Sheets | PO files |
| Fake translation | *Pseudo-Locale* | `-culture=keys` in the console of a Development build: what still shows real text is hard-coded. For length and accents, a test language filled with longer text |
| Guide | `localize-unity-project`, inside `using-unity` | `ue-ui-umg-slate`, and the page of the engine |

## Which languages

1. Where are the players of similar games? Look at the languages of the reviews and at the wishlists by country, if there is a page.
2. Steam's monthly survey shows the language of the program, and not who would buy. In November 2026: English about 39%, simplified Chinese 22%, Russian 10%, Spanish of Spain 5%, Brazilian Portuguese 4%.
3. **Count the words.** A game with little text goes to many languages; one of 50 thousand words chooses two or three. Get two quotes: no reliable table of prices was found.
4. Portuguese of Brazil and of Portugal are two languages in the store, and the same for Spanish. One does not serve as the other without review.
5. **Translate the store page first.** It is cheap, and shows whether there is interest.

## Translate

1. Freeze the text. Every change afterwards costs in each language.
2. Send: keys with context, the glossary of `bible.md` (names, and what is not translated) and the voices of the characters, also there, pictures of the screens, and a playable version.
3. **Extend that glossary** first: names, terms of the game, buttons of each console.
4. Jokes, regional speech and song are recreated, and not translated. Say the **function** of the line. A strong regional accent rarely has an equivalent: choose tone and rhythm, and not another region's accent.
5. **Machine or AI translation** is a decision of the user: it goes wrong in short text without context and in tone, and the store may ask for a declaration. If it is used, a person reviews everything, playing.
6. Another person reviews, playing.

## Test

1. **Fake translation**, early and always: accented and longer text on every screen. What shows up without an accent is loose in the code; what gets cut has no space.
2. Go through every screen in each language: cut, wrong line break, missing character, wrong variable, wrong gender.
3. A native speaker plays from beginning to end. Errors become fixes with the key (`game-fix`).

## Check

- [ ] Changing the language does not ask for a restart, or warns about it
- [ ] No key appears on the screen
- [ ] Store page, trailer with subtitles, images and achievements translated
- [ ] Credits to translators

## Pitfalls

- **Flag as language.** Write the name of the language, in the language itself.
- **Translating from a translation.** Send the original.
- **Sending a spreadsheet without context.** "Play" becomes "to act in theater".

Sources, checked in December 2026: documentation of Unity (Localization 1.5) and Unreal (5.9), Steam Hardware Survey of November 2026 (official).
