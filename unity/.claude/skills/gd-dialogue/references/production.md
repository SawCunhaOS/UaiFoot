# From the table to the game, the translator and the actor

Consulted on 2026-12-30. Confirm in the installed version before importing.

## Contents
- Unity
- Unreal
- Translation
- Subtitles
- Voice

## Unity

Package **Localization**, String Table. `export unity` writes:

```csv
Key,Shared Comments,Portuguese (Brazil)(pt-BR)
S3_KING_010,"King Brás to Tomé, suspicious","Jogue outra vez. Desta vez, direito."
```

- The language column is `Name(code)`, equal to the one in the project. To be sure, export an empty table from Unity and copy the header.
- Unity also has an `Id` column, its own number. Without it, a renamed key becomes a new entry. As our `id` never changes, `Key` is enough.
- **CSV (Merge)** updates only the lines in the file. **CSV** replaces the table.
- Plural through Smart Strings, which follow the CLDR categories.
- Source: https://docs.unity3d.com/Packages/com.unity.localization@1.5/manual/CSV.html

## Unreal

**String Table**, import from CSV. `Key` and `SourceString` are mandatory, and other columns become metadata:

```csv
Key,SourceString,Comment
S3_KING_010,"Jogue outra vez. Desta vez, direito.","King Brás to Tomé, suspicious"
```

- Quotes inside the text are doubled.
- Translation then goes through the Localization Dashboard.
- Source: https://dev.epicgames.com/documentation/unreal-engine/using-string-tables-for-text-in-unreal-engine

## Translation

- Send: table, `context`, character sheet, glossary with names that are not translated, and the game or a video.
- **Room for the text to grow**, from English to European languages: up to 10 characters, 2 to 3 times; 11 to 20, 1.8 to 2 times; 21 to 30, 1.6 to 1.8; 31 to 50, 1.4 to 1.6; over 70, 1.3. From IBM, published by the W3C: https://www.w3.org/International/articles/article-text-size/index.en
- Coming out of Portuguese the numbers are different, but the short word is still the one that grows most.
- The text changed after translation? The translation needs review. Yarn Spinner marks it by itself: https://docs.yarnspinner.dev/3.1/yarn-spinner-for-unity/assets-and-localization/inbuilt-localisation
- Gender: say in `context` who speaks and to whom.
- AI translation is a draft. Someone who speaks the language reviews it inside the game.

## Subtitles

- 40 characters per line, 2 lines, 3 only as an exception; text enlargeable to 200%; adjustable background; repeat the name after a pause. Xbox Accessibility Guideline 104: https://devdocs.xbox.com/gaming/accessibility/xbox-accessibility-guidelines/104
- At least 46 px at 1080p, name on the first line: https://gameaccessibilityguidelines.com/?p=3272
- From 5/6 of a second to 7 seconds: https://partnerhelp.netflixstudios.com/hc/en-us/articles/215758617-Timed-Text-Style-Guide-General-Requirements

## Voice

- Record only `approved` lines, after the test with people.
- One sheet per actor, in the order of the story, with the previous line, `context` and pronunciation of names. File named after the `id`: `S3_KING_010.wav`.
- Record the repeated barks with all variations in the same session.
- Contract: where it will be used, for how long, and whether training or cloning the voice is forbidden.
- How many lines per hour: no reliable source was found. Record 30, time it and calculate.
