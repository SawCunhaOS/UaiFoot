---
name: game-mods
description: "Prepares a game for mods and content made by players"
# full-description: Prepares a game for mods and content made by players, from data files that can be exchanged and a level editor to Steam Workshop, with security, versions, rules and moderation. Use when the user mentions mods, modding, Steam Workshop, a level editor for players, user content, custom maps or skins, mod.io or Lua scripts in the game. Not for the internal tools of whoever makes the game (game-debug-tools), sharing art with players (game-marketing) or the page on Steam (store-steam).
---

# Mods and players' content

**Single goal:** the player changes the game without breaking it, and without a mod being able to harm the computer.

**Team:** `game-planner`, because it touches loading, saving and security. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## 1. How far?

| Level | What the player does | Costs |
|---|---|---|
| 0 | Nothing official, but the game does not fight it | Nothing |
| **1** | Exchanges **data and images**: enemies, waves, texts, skins | Little, if the game already reads data |
| **2** | Makes levels in an **editor inside the game** | The editor is another product. Good when building is fun in itself |
| 3 | Writes **scripts** in a closed language | A lot: sandbox, documentation, support |
| 4 | Loads compiled code | Do not offer. Equal to running any program |

Most games stop at 1 or 2. Decide **before** the first version if the game depends on it. If it is a "maybe", do the cheap part: **data outside the code**, with a name and not a number, that also helps balancing.

**Who asked?** Mods come with a community. With 50 players, the time goes into the game.

## 2. Prepare the game

- One folder per mod, with `mod.json`: identifier, name, author, version, **game version**, dependencies.
- The game itself loads as if it were the first mod. If it works for you, it works for others.
- Clear order of loading, and who wins when two change the same thing. List on the screen, with on and off.
- **A bad mod does not bring the game down:** it is turned off, with a message saying the file and the line.
- The save records which mods it used, and says what is missing. Mods off for achievements and leaderboard, or a separate board.
- "Start without mods" always at hand, and asked in every defect report.

## 3. Security

What arrives from a player is hostile until proven otherwise. From Valve's own recommendations:

- **List of what enters** (extensions and types), and refuse the rest. A data mod has no script or executable.
- Data read by a safe reader, with a fixed format and limits. **Never `BinaryFormatter`, nor Json.NET with `TypeNameHandling` other than `None`**: both let the file choose what is created. In Unity, an AssetBundle or prefab of a stranger does not count as simple data.
- Paths: refuse `..`, absolute ones and links that leave the folder of the mod. Do not copy to the game's folder.
- Do not hand over functions that open addresses or programs. Network only by HTTPS and to a list of places.
- Limits of size, number of objects and dimensions **before** reserving memory.
- **A level is only published after the game approves it** (path from the entrance to the exit, at least one wave, within the limits) **and its author has won it.**
- Scripts only in a closed environment, without files, network or system. If it cannot be closed, use the approval queue.

**By engine**

- **Unity:** level 1 with JSON and PNG works in every build. AssetBundles need one per platform and a tool for the authors. IL2CPP does not create code while running: test the script language in the **final** build.
- **Unreal:** `.pak` files need a kit for the authors, and distributing part of the editor has rules of its own in the contract: read it first. UEFN is for Fortnite, and not for your game.

## 4. Where to share

- **Steam Workshop**, the simplest if the game is on Steam. `ISteamUGC`: turn it on in the panel, with a Cloud quota; screen to send (title, description, image, accepted formats); the author accepts Steam's agreement; the game reads the subscribed items from the folder Steam indicates. In multiplayer, everyone downloads before entering.
- Start visible only to the team, then to testers, then to all. It can be free entry or with approval.
- Outside Steam: folder and a `.zip` file, or a service such as mod.io, whose terms have to be read on the day.

## 5. Rules

One page, in plain words: what may and may not be done, whose the mod is, whether it may be sold, what happens with content from others (music, brands, characters), how to report, and how long you take to answer. It also goes for **what a player builds**: levels with offensive drawings appear in the first week. The age rating asks about content from users, and in Brazil exchanging levels counts as interaction among players: `gd-multiplayer`, "People". License text: with a lawyer (`game-business`).

**Taking a good mod into the game** needs written permission, credit and, if there is money, a contract.

## Output: `docs/design/mods.md`

Level chosen and why, format of the files with an example, limits, what is refused, rules for players. On the fast track, a section of `game.md`.

## Check

- [ ] A mod made by someone from outside, with the documentation alone
- [ ] Broken file, giant file, path with `..` and old version: all refused with a clear message
- [ ] Game updated: the mods of before open or say why not
- [ ] Save with a missing mod opens or warns, and is not lost

## Pitfalls

- **Promising mods on the store page** before having them.
- **Changing the format at every update.** Whoever makes mods gives up.

## Next

`game-architecture`, `store-steam`, `game-improve`.

Sources, checked in December 2026: Steamworks on Workshop, "Ready-to-use" and implementation. The levels and costs are working estimates.
