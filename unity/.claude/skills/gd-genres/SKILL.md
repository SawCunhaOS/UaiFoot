---
name: gd-genres
description: "Gives the design recipe of a game genre, mostly 3D, with the loop"
# full-description: Gives the design recipe of a game genre, mostly 3D, with the loop, the systems that make or break it, camera, first prototype, killer question, scope traps and what to test, for third-person action, souls-like, 3D platforming, racing, strategy, simulation and city building, stealth, horror, fighting, sports, open world, narrative, cooperative and party games, and points to the partner skill for the others. Use when the user names a genre, asks what a game of that kind needs, how it is usually made, or mixes two genres. Not for researching competitors (gd-idea), closing the loop of this game (gd-core-loop) or numbers (gd-balancing).
---

# Genres

**Single goal:** know what a player of this genre expects, and which part to prove first, before inventing.

**Team:** one `game-researcher` per reference game. The choice stays in the conversation with the user. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Where each genre is

| Genre | Guide |
|---|---|
| Third-person action, adventure, souls-like, 3D platforming | `references/action.md` |
| Racing, driving, vehicle combat | `references/driving.md` |
| Real-time and turn-based strategy; simulation, management, city building | `references/strategy-simulation.md` |
| Stealth; horror and suspense | `references/stealth-horror.md` |
| Fighting, sports, cooperative, party | `references/versus-coop.md` |
| Open world, exploration, walking and narrative | `references/exploration.md` |
| **With a partner skill:** tower defense, first-person shooter, RPG, roguelike, survival and crafting, card game, puzzle, 2D platformer, visual novel | `tower-defense`, `fps-shooter`, `rpg`, `roguelike`, `survival-crafting`, `card-game`, `puzzle`, `platformer`, `visual-novel` |
| VR and AR | `xr-vr`, `xr-ar` |

Sources and what has none: `references/sources.md`.

## Steps

1. **Read the guide of the main genre**, and of the second if there is a mixture.
2. **Play and take apart 3 games** of the genre, one of them small and made by few people: what does one do every 5 seconds, every 5 minutes, every hour?
3. **Separate three lists:**
   - *Expected:* without it, the player of the genre complains. Do it well, and without inventing.
   - *Ours:* one or two things that differ. That is where the time goes.
   - *Out:* what the genre usually has and this game will not have, with the reason. Say it early in the store page.
4. **Prototype the riskiest part**, that of the killer question of the guide, with boxes: `prototype-fast`. Exception: if the appeal is the mood, as in narrative and part of horror, one small finished place.
5. Take the result to `gd-core-loop` and `gd-scope`.

## Mixing genres

- One of them commands: it decides camera, controls and what is on screen. The other enters as a rule or theme.
- The parts of the loop have to feed each other. Two games side by side cost double and please half.
- The player of each genre has opposite habits: planning and reflexes, for example. Decide who the game is for, and test with both.

## Output

In `game.md` or `concept.md`: main genre, three lists, killer question and prototype.

## Check

- [ ] The three lists fit in half a page
- [ ] The risky part has a prototype before the art of the rest
- [ ] Numbers from the guide are treated as a start, and measured in the running game

## Pitfalls

- **Copying the scope of the large game** that inspired it. Copy the feeling of 30 seconds of it.
- **Improving everything a little.** Nobody notices.
- **Trusting a number from another game** without its camera, speed and controls.

## Next

`gd-core-loop`, `gd-level-design`, `gd-balancing`. Technology: `game-systems-3d` and `game-systems-common`. With other people: `gd-multiplayer`.
