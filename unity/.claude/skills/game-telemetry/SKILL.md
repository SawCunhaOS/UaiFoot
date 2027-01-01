---
name: game-telemetry
description: "Decides what a game records about play and crashes"
# full-description: Decides what a game records about play and crashes, with questions before events, a local record first, crash reports that can be read, consent, privacy of children and Brazilian and European law, and how to turn it into a decision. Use when the user mentions telemetry, analytics, metrics, heat map, where players quit, crash reports, a log from a player, privacy policy, LGPD, GDPR, consent, or data of minors. Not for watching people play (gd-playtest), measuring performance (code-performance) or repairing a defect (game-fix).
---

# Data, crashes and privacy

**Single goal:** the smallest record that answers a question already asked, with the player knowing.

**Team:** `game-programmer` implements. `game-researcher` opens the current page of price and law. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

This is not legal advice. For a game sold to the public, above all to children, have a lawyer read the policy.

## 1. Question first

| Question | Smallest record | Decision it changes |
|---|---|---|
| Where do they stop? | Phase and minute of the last session | Which stretch to redo |
| Is a phase too hard? | Attempts and result per phase | Numbers |
| Which piece is not used? | Count per piece per match | Cut or change it |
| Does it crash? Where? | Crash report | Fix |

No decision, no record. From 5 to 10 events serve a small game. Name them `object_action`, with the version of the game in every one.

## 2. Local first

During development and playtests, a file on the machine (`playtest_DATE.csv`) answers almost everything, with no service and no cost. Columns: version, session, time, event, value. How to run the session: `gd-playtest`. Leave a button in the game: **"copy report"**, with version, machine and the last lines of the log. Replace the user's folder and name in the log, show the text, and the player pastes it wherever they want.

## 3. Crashes

- Every build sent out keeps its **symbols** (PDB, dSYM, the IL2CPP or Unreal ones), by version. Without them, the report is a list of numbers. They do not go with the game.
- Order: "copy report" button, then a service (Unity's diagnostics, Unreal's *Crash Reporter*, Sentry or similar). Read the free band and where the data is kept.
- Group by cause, and count **machines**, not reports. The first three usually account for the majority.
- `game-fix` for each. For `.dmp` files on Windows, `windbg-diagnostic-method`.

## 4. Sending from the player's machine

Only if what is local did not solve it.

1. **Ask, off by default,** in one sentence without tricks: "Send how you played (phase, time, errors)? It has no name or files." The same size for yes and no. Changeable in the settings.
2. **Check that "no" really prevents sending.** In some libraries, consent only changes how the data is used afterwards. Test with the network monitored.
3. A random number per installation, and not a name, e-mail, Steam account, exact place or address of the machine.
4. Never send free text, screenshots or files without showing them.
5. Without a network, the game goes on. Limit of sending per session.
6. A date to delete, and a way to ask.

Unity: `instrument-game-telemetry`, inside `using-unity`. **That guide sends events even when the player says no**, and consent there only governs later use. The rule here wins: do not start the package before the yes. If the network test shows sending after a no, do not use it.

## 5. Privacy

- **Policy** in clear language: what, why, where, for how long, who receives it, how to delete, contact. Every library included in the game counts: an ad or analytics one also collects.
- **LGPD (Brazil):** every use needs a legal basis. For data of **children**, the safe path is specific consent from a parent or guardian, always in the best interest of the minor. The authority (ANPD, 2023) accepts other bases: a lawyer decides. **GDPR (Europe):** similar, with its own ages by country.
- **ECA Digital (Law 15.211/2025),** in force since March 17, 2026: duties for products aimed at minors or likely to be used by them, and prohibition of loot boxes in those games and in the ones they are likely to access: `../gd-economy/references/monetization.md`.
- Simplest for a game that children may play: **do not collect.**
- Privacy forms of the stores that have one (Apple and Google, for example) have to match what the game really does.

## 6. Reading it

- Few players: look at each one, and not at averages. "3 of 8 left in phase 2" is a clue.
- The number says **where**; only watching says **why** (`gd-playtest`).
- Write down what you expect before looking. If any result would confirm it, it is not a test.
- Whoever accepts sending is not everyone.

## Output

In `docs/technical/`: questions, events, where they go, for how long, who sees them, text of the request, policy.

## Pitfalls

- **Recording everything "in case it is needed".** Nobody reads it, and it is your responsibility.
- Changing the meaning of an event without changing its name.
- Losing the symbols of the published version.

Sources, checked in December 2026: LGPD and Laws 14.852/2024 and 15.211/2025 (planalto.gov.br). The prices and limits of the services were not confirmed: open their pages.
