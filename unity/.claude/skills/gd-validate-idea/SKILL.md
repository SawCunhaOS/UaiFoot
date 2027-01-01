---
name: gd-validate-idea
description: "Validates a game idea or story premise with cheap tests before months of work"
# full-description: Validates a game idea or story premise with cheap tests before months of work, from the riskiest doubt to one-sentence test, evidence of interest, short prototype, premortem and a go, change or stop decision with limits set beforehand. Use when the user asks whether an idea is worth making, will sell, will please anyone, which of several ideas to choose, or when to give up. Not for finding similar games (gd-idea), defining pillars (gd-concept) or judging a written story (gd-validate-story).
---

# Validating the idea

**Single goal:** decide between go, change and stop with evidence of what people **did**, spending the least possible.

**Team:** research goes to `game-researcher`, one per question. You help prepare and read the results. The decision belongs to the user. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do only what was asked.

**What you must not do:** say that an idea is good because it sounds good. You cannot know. What you can do is find the cheapest test that would prove it wrong. Never invent interviews, players or numbers.

## 1. The bet

Fill it in **before** any test. A limit chosen afterwards always approves:

- **Sentence:** You [verb] to [goal], but [tension].
- **For whom**, with three games they already play.
- **Purpose:** to learn, for fun, for a portfolio, or to sell. It changes which tests are worth doing.
- **Riskiest doubt:** which one, if false, kills everything? Usually "is it fun for more than 5 minutes?", rarely "can I program it?".
- **Budget:** how many weeks to find out. When it runs out, decide.
- **I stop if:** a result that would really make you stop.

Similar games not researched yet? `gd-idea` first.

## 2. Several ideas: choosing

1. Each person scores alone, and only then compares. People are bad judges of their own favorite.
2. Score from 1 to 5, with the reason in one line: the verb is fun by itself; clear in one sentence; has a difference that shows in an image; fits in the time; the user would play it; has an audience that can be reached.
3. Do not add everything up: a 1 in "fits in the time" is not compensated by a 5 in the others.
4. Take the best **two** to the tests, not one.

Familiar with one strange thing usually works better than strange everywhere. In a study of 17.9 million scientific articles, the most cited joined a very conventional base with a bit of novelty. In games this is an analogy, not proof.

## 3. The tests

From cheapest to most expensive. Stop at the first that answers the riskiest doubt.

| # | Test | Time | What to look at | Go | Change | Stop |
|---|---|---|---|---|---|---|
| 1 | **One sentence.** Say it to 5 people, without explaining, and ask "what do you do in this game?" | 1 day | Did they describe the right game? Did they ask something? | 4 describe it | 2 or 3: rewrite the sentence | 0 or 1, after 2 rewrites |
| 2 | **What they already do.** Talk about the last game of the kind they played, not about yours | 2 days | Hours, money, mods, complaints: real past facts | They already look for something like this | They play, but for another reason | Nobody plays anything near it |
| 3 | **Prototype without art**, only the riskiest doubt | up to 7 days | Do they play again without being asked? | 3 of 5 | They only like one part: make that part the game | Nobody, after 2 versions |
| 4 | **Image or 15 seconds** of the prototype, shown to strangers next to similar games | 1 day | Which would they open? What do they think it is? | Chosen and understood | Chosen and misunderstood | Ignored |
| 5 | **Public page or demo** (only to sell) | weeks | Wishlists, time played, not likes | Compare with similar games | | |

The limits are this set's starting points: adjust them in the bet, before testing. How to run a session is in `gd-playtest`.

**How to ask:** about their life, not your idea; about the past, not "would you buy it?"; and listen more than you talk. A compliment is not data. Time, money or reputation spent is.

## Story premise

The same path, cheaper:

1. **Sentence:** say it to 5 people. Good when they ask "and then?". Weak when they say "nice".
2. **Told back:** the next day, ask one of them to tell it. What survived is the idea. What vanished was decoration.
3. **Three endings:** if you cannot write three different ones in 10 minutes, the situation is still poor.
4. **In the game's verb:** if the story works the same in a game with another mechanic, it is loose.

Then `gd-story` goes on, and `gd-validate-story` judges the written story.

## To sell

- **Similar games:** at least 10, including those that failed. `gd-idea` brings the reviews.
- **Rough sales estimate:** reviews times 30 to 150. The median in one survey with indie developers was 77, from 2018 data. It is an order of magnitude, good for comparing games.
- **The bill:** months of work and costs against the **median** of the similar games, not the best one.
- Not a financial promise. Say so.

For a free or hobby game, skip this and test 5: what counts is whether the user finishes it and someone plays it again.

## 4. Premortem

Before saying "go", 10 minutes: *"a year has passed and the project failed. What happened?"* The user writes first, then you add what is missing. Take the three most likely causes: each becomes a change now or a warning sign with a date.

## 5. Decision

| | When | Next |
|---|---|---|
| **Go** | The riskiest doubt was answered by what people did | `gd-concept`, `gd-scope` |
| **Change** | One part worked: keep it and swap the rest | New bet, new budget |
| **Stop** | The limit was reached | Write in five lines what was learned, and celebrate: it cost weeks, not years |

Stopping is normal. Of ten games at Supercell, seven died as prototypes, two in limited release and one was launched, and the team itself decided. If the user wants to go on against the evidence, state the risk once, record it and help.

## Output: `docs/design/idea-validation.md`

```markdown
# Idea validation
Sentence: / For whom: / Purpose: / Riskiest doubt: / Budget: / I stop if:
## Tests
| Test | Date | With how many | What they did | Limit | Result |
## Premortem
| Cause | Change now, or warning sign and date |
## Decision
Go / change / stop: / Because: / Still unknown:
```

On the fast track, the same in ten lines.

## Check

- [ ] The limits were written before the tests
- [ ] The result says what people did, not what they said they would do
- [ ] The riskiest doubt was tested, not the easiest
- [ ] What is still unknown is written

## Pitfalls

- **Testing with those who like you.**
- **Counting likes.** They cost nothing.
- **One more feature and it becomes fun.** If the verb is boring in gray blocks, art does not save it.
- **Validating forever.** The budget exists for that.

## Next

`gd-idea`, `gd-concept`, `gd-playtest`, `gd-scope`. `game-prototypes` for the prototype. Partner: `prototype-fast`.

Sources in `references/research.md`.
