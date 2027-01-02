---
name: gd-idea
description: Researches, understands and builds the initial idea of a game, searching for equal or similar ones on Steam, itch.io, mobile, consoles, GitHub, game jams and games in development, with an honest verdict and ways to stand out. Use when the user, in any language, says they had a game idea, asks whether a game like it exists, whether it is original or has competitors, wants to research the market or get help finding an idea. Not for testing whether the idea is worth making with people and prototypes (gd-validate-idea) or defining pillars and audience of an already researched idea (gd-concept).
---

# From loose idea to researched idea

**Single goal:** know what the idea really is, what similar games exist, and which version of it is worth prototyping.

**Team:** research goes to `game-researcher` (Haiku), one per question, at the same time. The design decision stays in the conversation with the user. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

Something similar existing does **not** kill the idea. It proves people are interested. What kills it is discovering six months later that yours is the worse version.

## 1. Understand: take the idea apart

Ideas come wrapped in a theme. Search only works by the parts:

| Part | Question | Example |
|---|---|---|
| **Verb** | What is done every 10 seconds? | Playing badly on purpose |
| **Goal** | What is wanted? | The other one to win |
| **Tension** | What gets in the way? | He must not notice |
| **Twist** | What reverses expectations? | Losing is winning |
| **Theme** | Where and with whom? | Spoiled king, medieval court |

Fill it in with what the user already said and ask **one** thing, only if the verb or the tension is missing. If they have no idea yet, go to "No idea at all".

Write it in one line: *"You [verb] to [goal], but [tension]."* Confirm that this is it.

## 2. Search

Search by the **mechanic**, not the title. Whoever made the same thing gave it another name and theme.

**Build 6 to 10 terms in English**, mixing:
- verb and twist without the theme: `lose on purpose`, `throw the match`, `let them win`
- tension: `without getting caught`, `pretend to be bad`
- theme with verb: `let the king win`, `royal jester game`
- how someone would complain or tell it: `game where you have to lose`
- 2 terms in the user's language, to find local games

**Run the script** on the sources that accept queries:

```bash
uv run scripts/search_games.py "lose on purpose" "let the king win" "pretend to lose" --output docs/design/idea-research.json
```

Without a terminal or internet in the terminal, skip the script and run the same searches on the web.

It searches Steam (released **and** upcoming), GitHub and the App Store, merges repeats and shows date, reviews, activity and link. Steam's search looks almost only at the **name**: that is why the web is mandatory.

**Then the web**, one by one. The full list and how to search each are in `references/sources.md`:

| Where | What appears only there |
|---|---|
| itch.io and game jams (GMTK, Ludum Dare) | Your mechanic, made in 48 hours by someone |
| Steam, tags and upcoming | A competitor not released yet |
| Google Play and consoles | A mobile version you do not know |
| Reddit, YouTube, X, Kickstarter | A game in development, shown before it has a page |
| GitHub | Open source and abandoned prototypes |
| Board games, old Flash, minigames inside larger games | The origin of the mechanic |

**When to stop:** two new terms in a row that bring only what you already saw. About 20 searches at most. Record each one, including the empty ones.

**Failed is not empty.** A source that returned an error goes under "could not look", never under "does not exist".

## 3. Compare

Open each candidate's page. A similar name is not enough, and search descriptions mislead. Mark what coincides:

| Game | Situation | Verb | Goal | Tension | Twist | Theme | Link |
|---|---|---|---|---|---|---|---|

| Coincides | It is | What to do |
|---|---|---|
| Verb, goal, tension and twist | **The same** | Change one of the four, or give up now |
| Verb and twist | **Close relative** | Play it. Answer why someone would pay for yours |
| Only verb, or only twist | **Neighbor** | Study and learn from it |
| Only theme | **Coincidence** | Ignore, but check the name |

**Situation of each:** released; upcoming; in development and active (news in the last 6 months); stopped; jam prototype. Stopped for years is also an answer: find out **why** it stopped.

**For the two closest, read the reviews:** what they praise, complain about and ask for. Repeated complaints are the opportunity.

**Size of the interest:** the number of Steam reviews gives an idea of sales, with a large error (each source uses a multiplier, from 30 to 80). Use it to compare games with each other, not to predict money. Also look for those that **failed**: looking only at famous ones misleads.

## 4. Give the verdict

One of these, with the evidence:

- **The same exists:** [game, link].
- **A close relative exists:** [game]. The difference is ___.
- **Found nothing equal in N searches, across X sources.** Closest: ___.

**Never write "nobody has done it" or "it is unprecedented".** You did not see everything. Say what you could not look at.

Also say plainly: is the idea a **game** or a **one-time joke**? What is done differently at minute 20? If there is no answer, that is the problem to solve, not originality.

## 5. Build

With what the research showed, write **three versions** of the idea that are truly different:

1. **The simplest:** the smallest game that still has the twist.
2. **The most different:** swaps the part that coincides most with the neighbors.
3. **The one that answers the most repeated complaint** about the close relative.

To swap a part, try: reversing the role, changing who holds the information, adding a second person, removing the main resource, changing the scale (one room, one kingdom), joining it with another genre's verb.

For each version: the sentence, the question that kills it, the prototype that answers that question, how many days it takes. **Recommend one** and say why.

The user chooses. Ideas are taste: if they want the riskiest, help with it, stating the risk once.

## No idea at all

Do not ask "what kind of game do you want". Ask for three things they know well or that annoy them, and how much time they have. Generate ten sentences in the step 1 format varying the **twist**, cut those that are only theme, show five. Once one is chosen, do steps 2 to 5. Do not spend research on all ten.

## Output: `docs/design/idea.md`

Without an open project, deliver the same text in the conversation, and in a file if the user wants to keep it.

```markdown
# Idea: [working title]
Sentence: You ___ to ___, but ___.
Researched on: [date]
## Parts
Verb: / Goal: / Tension: / Twist: / Theme:
## What already exists
| Game | Situation | What coincides | Difference | Reviews | Link |
## What they teach
Praise: / Complaints: / Why the stopped ones stopped:
## Verdict
## Versions
| Version | Sentence | Question that kills it | Prototype | Days |
Chosen: / Why:
## Searches made
| Term | Where | Result |
## Could not look
```

On the fast track, the same in half a page.

## Check

- [ ] At least half the terms do not mention the theme
- [ ] Every game in the table had its page opened and has a working link
- [ ] Games in development were searched, not only released ones
- [ ] The verdict says how many searches and what was left out
- [ ] The working title does not belong to another game

## Pitfalls

- **Stopping at the first "found nothing".** Almost always the term is bad.
- **Confirming what the user wants to hear.** Found the same? Say it in the first line.
- **Confusing originality with quality.** Almost every loved game has relatives. The question is whether yours gives a reason to exist.
- **Copying.** Mechanics can be reused; name, art, text, levels and code cannot. A GitHub repository without a license cannot be used, even if public.

## Next

`gd-validate-idea` (is it worth making? tests and limits), `gd-concept` (pillars and audience), `gd-core-loop`, `gd-scope`, `gd-naming` (the title, when the idea stays). Partner: `prototype-fast`.
