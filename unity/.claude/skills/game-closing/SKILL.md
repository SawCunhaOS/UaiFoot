---
name: game-closing
description: "Closes a game or project well, whether released, canceled or paused"
# full-description: Closes a game or project well, whether released, canceled or paused, with notice to players, an offline version, end of sales and servers, data deleted, files kept and lessons written. Use when the user mentions ending, abandoning, canceling, shelving or pausing a game, shutting down a server, end of support, removing it from the store, a postmortem, or selling or handing over the project. Not for deciding whether an idea is good (gd-validate-idea), a change of direction (game-change) or a normal update (game-release).
---

# Closing a game

**Single goal:** whoever bought it is not left without it, and whoever made it takes something away.

**Team:** `game-planner` for the plan, `game-tester` for the last version. **Removing from sale, turning off servers, deleting data and announcing are done by the user**, one at a time, and most have no return. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## 1. Which ending is it?

| Case | Do |
|---|---|
| **Pause** | **The phase does not change.** 6, plus `docs/technical/resume.md`: what was being done, next step, how to open. In `STATUS.md`, open questions: "Paused on DATE, look again on DATE". **Do not retire it on Steam nor remove the record on Apple**: there is no way back |
| **Canceled before release** | 5, 6 and 7. If there was a public page or money received, 3 as well |
| **Released, without a server** | It does not need to end. "Without new updates", last correction, and it goes on selling. 4 is optional |
| **Released, depends on a server** | Everything |

Before canceling, two questions: is a smaller version worth releasing (`gd-scope`)? Is it the game that is bad, or are we tired? If it is tiredness, pause first. **It is no failure:** most projects stop, and one that is closed teaches more than one that rots.

## 2. What was promised

List it: page, texts, early access, passes and coins sold, crowdfunding prizes, contracts (publisher, music, engine, licenses with an end date), terms of use. For each: fulfill, replace or refund. Money received for something not delivered: talk to a lawyer before announcing.

## 3. Notice

- **Long before:** with a server, 90 days, which is Steam's minimum for free-to-play; more if something was sold recently.
- **Stop selling first**, coins and passes above all, on the day of the announcement.
- In the game, on the page and in the community, on the same day and with the same text: what ends, **exact day and hour**, what goes on working, what happens to purchases and refunds, how to keep your things, where to ask. Honest reason in one sentence. Without "exciting news".
- Someone answers in the first days.

**Rules of the stores and laws:** `references/rules.md`, with the date they were read. They change: `game-researcher` checks, and a lawyer decides.

## 4. Last version

**The game that goes on without you.** In order of value:

1. Remove the need for the server: local saves, mode against the machine, everything unlocked.
2. If it is multiplayer: direct connection or a server that players can run, if the licenses allow it.
3. Turn off login, telemetry, ads and purchases. Dates of events that start by themselves (`game-live`).
4. Test on a clean machine **with your domains blocked**. It is the real situation of tomorrow.
5. Publish it **before** turning off, with time for a correction.

**Removing from the store is often permanent:** `references/rules.md`, "Stores". Whoever bought it goes on having it, always. Often it is better to leave it on sale at a low price, or free.

## 5. Turning off, in this order

1. Sales. 2. New registrations. 3. Last version out. 4. Player's copy of their own data. 5. Server. 6. **Personal data deleted** within the promised time, copies included; keep only what the law requires (invoices). 7. Paid services, cards and automatic renewals. 8. Access of people and keys of **services** revoked. **Never the signing keys of the game**: without them there is no correction.

**The domain stays** for one or two more years, with a page: whoever buys it afterwards receives your players.

## 6. Keep

- Repository with a final tag, and a complete copy outside it with **the engine version**, packages, sources of art and sound, store texts and builds of each platform. Signing keys in the password vault, and never together with the repository.
- `docs/technical/reopen.md`: how to open it from zero. **Test it on another machine.** In two years nobody remembers.
- Licenses and contracts, with dates.
- Opening the code: only after removing keys, personal data, and assets and plugins that are not yours. The engine and the store kits have their own rules.

## 7. What we take away

Within two weeks, in `docs/closing.md`, one or two pages:

```markdown
# Closing: name, date
What it was, and how far it got: / Reason, without excuses:
| | Planned | Real |   (months, hours, money, copies)
3 things that worked, and how to repeat them:
3 that did not, and the sign we ignored:
What can be reused: code, art, tools, audience
For the next one: 3 rules
```

Compare with the pillars and with `docs/decisions.md`: which decision cost the most? With more than one person, each writes alone first, and nobody is judged. What the skills could have done better goes in `docs/skills-feedback.md`.

Then, in this order:

1. Each open task, fix and milestone goes to `done` or `cancelled`, and each proposed change to `refused`, with the reason in one line.
2. In `docs/STATUS.md`, `phase: closed`, with the date and the evidence in its history.
3. `uv run ../game-maestro/scripts/project.py status --root .` has to answer that the project is closed.

## Check

- [ ] Every promise has an answer
- [ ] The last version works with your domains blocked
- [ ] No service is still charging
- [ ] Another person opened the project with the guide

## Next

`gd-idea`, with the 3 rules in hand.

Sources in `references/rules.md`. The periods without a source there are working rules, and not law.
