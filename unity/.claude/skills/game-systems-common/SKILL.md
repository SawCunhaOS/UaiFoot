---
name: game-systems-common
description: "Designs and builds the systems almost every game has"
# full-description: Designs and builds the systems almost every game has, with saving and loading, settings, pause and speed of time, inventory, missions, achievements, unlocks and the flow between screens, in Unity and Unreal, so that they do not have to be redone later. Use when the user mentions save game, lost progress, options menu, pause, slow motion or double speed, inventory, items, missions, quests, achievements, unlocking content, or passing data between scenes. Not for the whole architecture (game-architecture), vehicles, water and other 3D technology (game-systems-3d) or the balance of numbers (gd-balancing).
---

# Systems of every game

**Single goal:** boring systems that never lose what belongs to the player.

**Team:** each system goes to one `game-programmer`, in its own files. `game-reviewer` looks for what breaks it. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Rules for all

1. **Definition and state apart.** What the item is (name, price, icon) is a file made by the designer. What the player has (id and quantity) is state. Only the state is saved.
2. **Fixed ids**, that never change after publishing. Not the name, not the position in the list, not the reference of the engine.
3. **Rule without screen.** The rule warns that it changed; the interface listens.
4. Look for what the project and the partners already have before creating it.

## Save

- **Decide when:** by itself at safe points and on leaving, with a sign on the screen. Saving by hand as an extra. What is lost in a power cut?
- **What:** only what cannot be recalculated. With the **version of the format** and of the game.
- **Never lose:** write to a temporary file, check it, keep the previous one as a copy, and swap. Reading with an error? Open the copy, and tell the player. Never erase what could not be read.
- **Versions:** each change of format has a function that converts from the previous one. Keep a real file of each published version, and a test that opens all of them.
- **Where:** the folder that the engine gives (`Application.persistentDataPath`, *SaveGame* slots). Do not use `PlayerPrefs` for progress.
- **Do not use `BinaryFormatter`** in .NET: a file from another person can run code. JSON for a small game.
- **Cloud of the store:** what if two machines played apart? Show date and progress, and let the player choose.
- The test: close by force **while** saving, full disk, clock changed, file cut in half, file of the previous version.

Guides: `save-systems` (how, neutral), `ue-serialization-savegames` (Unreal). In Unity, the state is a plain C# class written as JSON, and never a ScriptableObject changed while playing.

## Settings

Before the main menu is pretty: language, window and resolution, limit of frames, quality, volumes apart, controls, text size and the options of `gd-accessibility`. Saved apart from progress. Apply at once, with a way back: a wrong resolution undoes itself in 15 seconds. "Restore defaults" per page. On the first opening, choose the quality from the detected hardware.

## Pause and speed of time

- **Who stops?** Make the list: rule, physics, animation, effects, sound, music, interface, network. The interface **never** stops.
- Two clocks: that of the game, which stops and speeds up, and the real one, for menus. Unity: `Time.timeScale` with `unscaledDeltaTime` in the interface. Unreal: *Set Game Paused* and *Global Time Dilation*, with what ignores it marked.
- **Double speed** is running more steps of the same size, and not one larger step. Unity: the rule in `FixedUpdate` or in your own loop of fixed steps, because in `Update` the `timeScale` only makes `deltaTime` larger. Unreal: *Time Dilation* only makes `DeltaSeconds` larger, so accumulate time and run fixed steps. Physics does not promise the same result: `../game-systems-3d/references/physics-characters.md`. Test the same wave at 1× and at 3×.
- Pauses add up (menu, dialogue, lost focus): count who asked, and only come back when all are gone.
- Losing focus or the controller pauses. With others online, nothing pauses.

## Inventory

- State: list of id, quantity and, if there is any, what is particular (wear, level).
- One door in and one out: `Add`, `Remove`, `Move`, that answer whether it fit. Each checks before changing, and changes everything or nothing.
- Limit by number, weight or space: only if it creates a choice. Otherwise it is work.
- Full: say so before, and do not make the item disappear.

## Missions and unlocks

- Mission: id, steps, condition, reward, state (closed, open, done, delivered). The condition listens to events of the game, and does not ask on every frame.
- **Done before being asked for counts**, or the player gets stuck. Test out of order.
- Unlocks are calculated from facts ("won Minas") and not saved apart. A change in the table then applies to those who already play. It may open, and **never close what was already open**: keep the ids already granted and show both together.
- Story conditions: the same names as `reads` and `writes` in the scene scripts.

## Achievements

A layer over the statistics of the game, and never the reverse. The store may be off: note it and send later. No achievement that can be lost without notice, or that asks for others online. Texts in each language. Ids: `store-steam`, `store-epic`, `store-xbox`.

## Flow between screens and scenes

One place knows in which state the game is (menu, playing, paused, ended) and who can go where. Data between scenes goes through it, and not through loose objects that survive. Loading: a screen that moves, no fixed minimum time, and the error handled.

## Check

- [ ] A save of each published version opens
- [ ] Closed by force in the middle of saving, it does not lose more than the last point
- [ ] New game, continue, lose, menu, new game: nothing from the previous one is left
- [ ] Same result of the rules at every speed
- [ ] Everything with controller only

## Pitfalls

- **Saving at the end of the project.** It changes the shape of everything: make it with the first playable phase.
- **Generic system for ten kinds of item**, with three in the game.
- **Global state** that anyone changes.

Sources: Unity's blog on persistence (2021, on BinaryFormatter and PlayerPrefs), documentation of Unity and Unreal. The rest is common practice.
