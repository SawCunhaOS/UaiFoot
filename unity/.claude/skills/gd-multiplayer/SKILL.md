---
name: gd-multiplayer
description: "Decides whether a game should be played with other people and how"
# full-description: Decides whether a game should be played with other people and how, from the same couch to online, with the network model, who has authority, services and costs, few players, safety and tests with delay, for Unity and Unreal. Use when the user mentions multiplayer, online, co-op, split screen, versus, matchmaking, servers, lag, rollback, lockstep, netcode, or asks what it costs to add it. Not for network code (build-multiplayer-game, inside using-unity, and partner ue-networking-replication) or the design of the genre (gd-genres).
---

# Playing with others

**Single goal:** the simplest way for people to play together that this game can sustain.

**Team:** one `game-researcher` for the current price and state of each service. The code goes to a `game-programmer`, with two machines open. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Before anything: is it needed?

Online changes everything: each rule, screen, save and test exists twice. It is decided **before the first line of code**, because adding it later is rewriting. Three questions:

1. Is the game **worse** alone? If not, leave it for the next one.
2. Who will be on the other side on a Tuesday, three months after launch? If it depends on strangers at the same time, a small game dies with an empty room.
3. Who maintains it: server, cheating, reports, updates?

## From the cheapest to the most expensive

Stop at the first that serves:

| Way | What it gives | Costs |
|---|---|---|
| **Without meeting** | Ghosts, tables of times, shared levels, daily challenge with the same seed | Little. It works with ten players |
| **The same screen** | Couch, controllers. On Steam, *Remote Play Together* lets a friend join from far away without buying it | Camera and interface for two. No network |
| **Among friends**, by invitation | One of them is the host; relay service to connect | A lot of code. Works with few players |
| **Cooperative with strangers** | Rooms, search | The previous one, plus population and moderation |
| **Versus with ranking** | Dedicated servers, against cheating | Everything, forever |

## Who decides the truth

| Model | Works by | Serves |
|---|---|---|
| **A player as host** | Their machine decides; the others ask, predict and correct | Cooperative among friends. The host can cheat, and the match ends if they leave, unless another takes over |
| **Dedicated server** | The same, on a machine that is nobody's | Versus, ranking, prizes |
| **Lockstep** | Everyone simulates the same, and only commands are exchanged | Strategy with many units, turns. It requires the same result on all machines |
| **Rollback** | Predicts the other's command and redoes it if wrong | Fighting. The simulation has to be repeatable and light |
| **Authority shared among players** | Each one takes care of a part | Relaxed cooperative. Easier to cheat |

**Never trust what comes from the player's machine** when there is something to win.

## Technology

| | Unity | Unreal |
|---|---|---|
| Base | *Netcode for GameObjects* for few players and cooperative; *Netcode for Entities* for prediction and many units | Replication of the engine. Read the state of *Iris* in the version |
| Rooms and connection | Unity's services (sessions, relay), Steam or Epic Online Services | Online Subsystem or Online Services with Steam or Epic |
| Guide | `build-multiplayer-game`, inside `using-unity` | `ue-networking-replication`, `ue-gameplay-abilities` |

- **Steam** gives rooms and relay to whoever publishes there, but ties the game to it. For more stores at once, a neutral service.
- Paid services charge by players at the same time, hours or traffic, with a free band. **Prices change: open the page now**, and calculate for 10, 1,000 and 10,000 people at once. What happens on the good day is also a cost.
- Third parties (Photon, Mirror, FishNet) are options: check price, license and last update.

## Order of building

1. The game fun with two people on the **same machine**.
2. Two copies on the same computer, with movement and one rule.
3. With delay and loss simulated, always on from here on.
4. Entering in the middle, dropping, coming back, host leaving.
5. Rooms, invitation, search.
6. Only then, content.

## Test with a bad network

Unity: *Multiplayer Play Mode* and the network simulator. Unreal: *Network Emulation*, in the editor's Play options, with average and bad profiles. Try 100 and 200 ms of delay, 2 to 5% of loss, and unplug the cable. Then two real homes, one of them on a phone's internet. The bands are a starting point.

## People

- **Chat and voice** bring moderation and law. In Brazil, Law 14.852/2024, Art. 16, asks games with interaction among players for complaints that are answered, review of punishments, reports and tools for parents, in Portuguese. Law 15.211/2025, Art. 21, extends it to games likely to be accessed by minors, with interaction limited by default. Data: `game-telemetry`. Fixed signs and phrases solve most and cost almost nothing.
- Different regions, different skills: with few players, prefer finding someone to finding someone equal.
- Bots to fill empty places, and say that they are bots.
- Say in the store what works alone, with friends and with strangers. And what happens to the game when the server is turned off.

## Output

In `game.md` or `docs/technical/architecture.md`: way, model, service, cost for three audiences, what works offline, end of the service.

## Pitfalls

- "Later we add online."
- Choosing the technology before the way.
- Testing only on the same table.
- A ranking for a game with two hundred players.

Sources, checked in December 2026: Steamworks (Remote Play, Networking), documentation of Unity and Unreal, Gaffer on Games. Prices were left out on purpose. The table of models by genre is common practice, without a single source.
