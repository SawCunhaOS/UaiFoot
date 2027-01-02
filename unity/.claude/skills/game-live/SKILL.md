---
name: game-live
description: "Plans what keeps a released game alive, such as leaderboards"
# full-description: Plans what keeps a released game alive, such as leaderboards, daily challenges, events and seasons, with a calendar the team can sustain, protection against false scores and no pressure tricks. Use when the user mentions a leaderboard, ranking, daily challenge, weekly event, season, battle pass, live game, live service, remote configuration or keeping players coming back. Not for choosing fixes and the next version (game-improve), prices and purchases (gd-economy), measuring behavior (game-telemetry), real-time matches between players (multiplayer partner guides) or shutting it down (game-closing).
---

# Living game

**Single goal:** a reason to come back that the team can keep up without working on Christmas.

**Team:** `game-planner` for the calendar, `game-programmer` for each part. Publishing and paying for services belong to the **user**. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## 1. Does the game need it?

A game with an end does not. The honest options, from lightest to heaviest:

| Option | Asks for | Keeps costing |
|---|---|---|
| Local records, achievements | Nothing online | Nothing |
| **Store leaderboard** | Steam, Play Games or Game Center | Almost nothing |
| **Daily challenge** by date: the same seed for everyone | No server: the date in UTC, as a number (20261231), makes the seed | Nothing |
| Event that repeats itself by calendar (Halloween, June festivities) | Content once, date in the game | Little |
| Remote configuration, new events | Service, someone looking | Money and time each month |
| Seasons, paid pass | Team producing always | The game becomes a job |

Climb one step only when the previous one is used: look at the data, or ask 10 players. **Without people playing, an event does not bring them:** `game-marketing`.

## 2. Leaderboard

- **What it measures** has to be what makes the game good. A record of time played rewards leaving it on.
- Better than "the 10 best in the world": **friends**, **those around you** and **this week**. A list where you are number 48,213 motivates nobody.
- Resets by period, with the date in UTC and shown in the player's time.
- Game version in the name of the board: rebalancing makes old scores unfair.
- **Steam:** a fixed board is created on the site; one per day, week or version, by the game itself, with `FindOrCreateLeaderboard` (`daily_20261231_v1`). There is no automatic reset. It keeps only the best (`KeepBest`).
- **Send at the end of the match**, and never at each point: Steam accepts 10 per 10 minutes, one at a time. If it fails, keep the best and try later.

**Cheating.** On the player's machine, any number can be invented.

1. Refuse the impossible: above the ceiling of the level, in less time than the minimum.
2. Save along with the score how it was done (seed, choices, version). On Steam, a file can be attached. Playing the match again to check **only works if the simulation is exact**: fixed step, a random generator of your own (never `GetHashCode`), no physics that varies by machine. Otherwise, check only the limits.
3. Steam's **Trusted** writing accepts scores only from your server, which checks first. Worth it only with a prize at stake or a real community.
4. **Clock:** the player can change it. With a network, use the store's time, and fix the day at the **start** of the match. Played without a network, it does not enter the board.
5. A person can remove an entry. Banning in silence, without a way to complain, no.

Offensive names: show the store's name, which already has moderation.

## 3. Event

One page before producing:

```markdown
Event: / For whom: new, regular or gone / Start and end, UTC:
What is different in 10 minutes of play: / What stays after it ends:
Made with: (80% existing pieces) / Hours: / Turns off by: / How we know it worked:
```

- **By date**, it turns on and off alone, but one with a defect needs an update. **By a remote switch**, only if the game already has the service. Both are tested with the clock changed: start, middle, last minute, end with the match under way, and time zone.
- What was earned stays. What was not may come back: say so.
- Player without a network: the game goes on.

## 4. Calendar

- Rhythm of the **worst** month of the team, and not of the best. Two events a year kept are better than one a week that stops.
- One always ready ahead. Never a launch on the eve of a holiday.
- Maintenance has its own time: half of the hours, in general.

## 5. Without tricks

No loss for not playing today, no countdown that lies, no notification of guilt, no reward that turns into an obligation, no purchase hidden in a gamble. In Brazil, paid loot boxes are forbidden in games aimed at minors **or likely to be accessed by them**, and an age question at the entrance does not solve it: `../gd-economy/references/monetization.md`. Conversation, public names and levels exchanged among players have their own duties: `gd-multiplayer`, "People".

## 6. In the engine

- Unity's services (accounts, boards, remote configuration, code on the server, pass): `build-live-game` guide.
- Unreal: Online Subsystem and Online Services, `ue-networking` guide where it applies.
- **Write down the free limit and what happens on reaching it.** In December 2026: Unity's boards and remote configuration free within a large use, code on the server charged above a quota; PlayFab's free mode stops at 1,000 accounts ever created.
- **A layer of your own** between the game and the service. Services close, and prices change.
- Write the closing plan on the same day: `game-closing`. If the game needs a server, **the page says so before the sale**: what stops without it, and until when it is promised.

## Output: `docs/design/live.md`

What was chosen in the table and why, what each board measures, the calendar, the monthly cost and its limit. On the fast track, a section of `game.md`.

## Check

- [ ] With the network off, everything that does not depend on it works
- [ ] Invented score refused
- [ ] The event turned on and off by itself, with the clock changed
- [ ] The monthly cost with 10 times more players is known

## Pitfalls

- **Service game with one developer.**
- **Copying the calendar** of whoever has 200 people.

## Next

`game-telemetry`, `game-improve`, `game-closing`.

Sources, checked in December 2026: Steamworks on leaderboards and trusted writes, Unity's and PlayFab's price pages. The rest are working rules.
