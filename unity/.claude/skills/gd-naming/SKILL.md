---
name: gd-naming
description: "Names the game, its characters, places and items, and writes their descriptions"
# full-description: Names the game, its characters, places and items, and writes their descriptions, with a brief, many candidates, a shortlist, checks for equal names in stores and trademarks, and a test with people. Use when the user asks for a game title, a character name, whether a name is good or taken, a one-line pitch, a short or long store description, or character descriptions for the select screen, wiki, artist or press. Not for researching similar games (gd-idea), character backstory (gd-story-bible) or filling in the store page (store-steam, store-epic, store-xbox, store-mobile).
---

# Names and descriptions

**Single goal:** a name people hear once and can write, say and find, and a text that says what the game is before trying to sell it.

**Team:** 2 or 3 `game-writer` generate, each by a different method, without seeing the others. `game-researcher` checks stores and web, one per name. The user chooses. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do only what was asked.

## Title of the game

1. **Brief**, 5 lines: genre, what the player does, tone, audience, languages it will be sold in, words the user likes or hates. Ask at most two things.
2. **Generate 60 to 100**, never 5. The first ones are everybody's. Methods, one per writer:
   - what is done or used (verb, object, place)
   - metaphor of the feeling or of the twist
   - two words that do not usually go together
   - character or place name
   - invented word, or an old or regional one
3. **Cut to 12.** Out: impossible to say in Portuguese and in English, spelled in two ways, a common word alone (nobody finds it), tone of another genre, depends on an explanation. One to three words is the most usual on Steam, but length did not go along with sales.
4. **Script and collisions** for the 12, below. About 5 remain.
5. **Test with 5 people** who do not know the game. Say it aloud, once, preferably in a noisy place: they write what they heard; they say which game it seems to be; the next day, which ones do they remember?
6. **The user chooses**, with a table: name, why, what people wrote, genre they guessed, collisions, what was not checked. Recommend one.

Before that, use a working title and do not become attached.

## Is it already taken?

```bash
uv run scripts/names.py title "A Sopa do Rei" "O Perdedor Real"          # length, symbols, hard to search
uv run ../gd-idea/scripts/search_games.py "A Sopa do Rei" --output /tmp/names.json   # Steam, GitHub, App Store
```

Then by hand or with a researcher: itch.io, Google Play, consoles, web ("name" + game), domain, user name on the networks. And trademarks, for the **same and similar sound**: INPI (Brazil), USPTO (United States), TMview (Europe and others). Games usually fall in classes 9 and 41; confirm in the current edition.

| Found | Means |
|---|---|
| Same name in a game | Out |
| Similar in sound or in writing, same genre | Out, or change a lot |
| Same name in another product of a large company | Risk: No Man's Sky spent years in a dispute with a TV channel |
| Nothing | Only that nothing was found, there, on that day |

**Never write "the name is free".** Write where it was searched, when, and what was missing. Whoever is going to spend on brand or sell should talk to a trademark professional.

## Characters, places and items

1. **A sound rule per people or place:** where the names come from (era, region, language), and stick to it. For Brazil, IBGE has names by decade.
2. **Look and sound different from each other:** another initial, another length, another ending. Whoever reads quickly confuses Marina and Mariana.
3. **Sound matches the figure:** round and soft sounds seem gentle; hard and short ones, sharp. It is a tendency measured in many languages, not a law. Going against it can be the joke.
4. **Say it in a line of dialogue**, shouted and whispered. Actors and translators will have to.
5. **Look for the meaning** in the languages of the game and for a famous person with the same name.
6. **Not the AI's names:** Elias, Elara, Mara, Kael, Lyra, Thorne. If it came first, distrust it.
7. **Indigenous, African or religious names, and real people:** research with a source and ask someone from the group, or do not use.

```bash
uv run scripts/names.py cast --root .      # names in story.md that get confused, or that every AI uses
```

Decided names go to `story.md`, and the spelling, pronunciation and translation, to the glossary in `bible.md`. Usual when translating: title and proper names stay, and a nickname with meaning is translated.

## Descriptions

Write what is **done** before what is **told**. Models:

| Text | Holds | Size |
|---|---|---|
| One line | [Genre] where you [verb] to [goal], but [twist] | up to 25 words |
| Steam, short | Genre and action first. Then the twist | aim for 200 to 300 characters |
| Store, long | What is done, in 2 or 3 sentences; 3 or 4 sections with image; ending with the hook | up to 250 words |
| Character, select screen | How to play with them, not their childhood | up to 15 words |
| Character, wiki | Facts, relationships, abilities, spoiler marked | 60 to 150 words |
| Character, artist | Silhouette, age, body, three colors, object, how they move, what never to do | list |
| Character, press | Name, role, one curious thing | 40 to 60 words |

```bash
uv run scripts/names.py text docs/design/naming.md --section "Steam curta" --kind steam-short
```

- One concrete thing beats three adjectives. "Lose to a king without him noticing" sells more than "a unique and exciting experience".
- Out: "embark on a journey", "dive into", "like never before", "in a world where", lists of three out of habit, exclamation marks.
- The Steam short description is plain text, and Steam asks for no feature list and no dates. The long one does not take links. Confirm in `store-steam`.
- **Promise only what is in the game.**
- **Test:** give it to someone for 5 seconds and take it away. What do you do in this game?

## Output: `docs/design/naming.md`

```markdown
# Names and descriptions
Title: / Alternatives: / Chosen on: / Why:
## Brief
## Shortlist
| Name | What people wrote | Genre guessed | Collisions | Not checked |
## Searches
| Name | Where | Date | Result |
## One line
## Steam curta
## Steam longa
## Characters
```

## Check

- [ ] At least 60 candidates, by 3 methods
- [ ] 5 people heard it and wrote it down
- [ ] It says where it was not searched
- [ ] The description still makes sense with the title of another game? Then it is generic: redo it

## Pitfalls

- **Falling in love on the first day.** Balatro was going to be called Joker Poker until its creator found an app that seemed to use it.
- **Changing late.** On Steam the name is free until the page is approved. After that it usually goes through support.
- **Subtitle as a crutch.** If the name only works with a colon, look for another.

## Next

`store-steam` and others for the page, `art-direction-2d` for the logo, `gd-story` and `gd-story-bible` for the names and the glossary.

Sources in `references/research.md`.
