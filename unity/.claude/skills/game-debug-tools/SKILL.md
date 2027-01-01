---
name: game-debug-tools
description: "Builds the hidden tools that make testing a game fast"
# full-description: Builds the hidden tools that make testing a game fast, such as a debug menu, cheats to skip a level, give money or spawn enemies, speed control, values on screen, saved test situations and editor shortcuts, without letting them reach the player. Use when the user mentions a debug or cheat menu, a console, god mode, skipping levels to test, spawning enemies, a test scene, or a custom editor window or tool. Not for hunting a specific defect (game-fix), test rounds and the F8 note panel (game-test-rounds), automated tests (code-tests-unity, code-tests-unreal) or accessibility and difficulty options for players (gd-accessibility).
---

# Debug tools inside the game

**Single goal:** any situation of the game reached in 10 seconds, and none of this in the player's hands.

**Team:** one `game-programmer`. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

**When:** as soon as testing something takes more than a minute of playing. It usually pays for itself in the first week of the second level.

## 1. What to have

Choose by what is repeated most in **this** game, and not the whole list.

| Order | Tool |
|---|---|
| 1 | **Go to:** level, wave, checkpoint. Restart |
| 2 | **Time:** pause, one frame, ×0.25, ×1, ×4 |
| 3 | **Resources:** give money, life, item. Immortal |
| 4 | **Create and clear:** enemy X here, kill all |
| 5 | **See:** frames, position, state of the AI, ranges and colliders, seed of the draw |
| 6 | **Win and lose now**, to test the end screens |
| 7 | **Saved situations:** a named save that opens at the difficult point |

**Same path as the game.** "Give money" calls the function that the reward calls. A cheat that writes directly in the variable hides defects.

## 2. Unity

`assets/unity/DebugMenu.cs`: a small window. F1 opens, arrows choose, Enter runs. Each system registers its own line, and whoever does not register does not appear:

```csharp
DebugMenu.Add("Money", "+100", () => wallet.Add(100));
DebugMenu.Watch("Money", "Balance", () => wallet.Balance.ToString());
DebugMenu.Remove("Money");           // in the OnDestroy of whoever registered it
DebugMenu.NewMatch();                // when a match starts
if (DebugMenu.Used) return;          // before sending score, achievement or telemetry
```

- It only exists in the editor and in a development build. In the final one the calls disappear, and `Used` is always false.
- The keyboard works with any input system. **Mouse and touch** on it only with *Player Settings > Active Input Handling: Both*, because Unity gives no input to this kind of window otherwise. On a phone, use Both in the development build and a keyboard or a hidden button of the game's own.
- **Time:** if the game already has pause and speed, register commands that call **its** system, or the pause will undo what the menu did.
- **Saved situations:** one line per file of a versioned folder of saves, loaded by the game's own save system.
- It draws with IMGUI, which works without a prefab, a canvas or an art file. Good for a tool, bad for the game.
- **Editor shortcuts:** `[MenuItem("Tools/...")]` for a repeated operation, `OnDrawGizmosSelected` for ranges, `[ContextMenu]` to test one function in the Inspector. Window of its own only when the menu is not enough.

## 3. Unreal

It already has almost everything. Do not write another one.

- **Console** (`` ` `` or `~`): `stat fps`, `stat unit`, `slomo 0.25`, `god`, `ghost`, `open Level02`, `show collision`. AI: Gameplay Debugger, with `'`. On a Brazilian keyboard, test the keys and change them in the project settings.
- **Own commands:** a class derived from `UCheatManager`, with functions marked `UFUNCTION(Exec)`, attached in the PlayerController. It is not created in the Shipping configuration, but its code goes along: put the body of each function between `#if !UE_BUILD_SHIPPING` and `#endif`.
- **Values that change with the game open:** `TAutoConsoleVariable`.
- In the editor: Editor Utility Widget, for whoever does not write C++.
- How to read what they show: `ue-live-debugging` guide.

## 4. Do not let it out

- Compiled **out**, and not hidden by a key combination. Players find it.
- Who uses a cheat does not send score, achievement or telemetry: mark the match.
- A visible mark on the screen while something is on. It avoids reporting a "defect" that was the immortality.
- Conscious exception: some games deliver cheats as a prize. Then it is a feature, with a design and a test of its own.

## Check

- [ ] From the icon to the third level in 10 seconds
- [ ] In the **final** build, the key does nothing, and the search below finds nothing
- [ ] A cheat used leaves the match marked
- [ ] The commands are listed in `docs/technical/debug.md`, one line each

Search for the name in the final build:

```bash
test -d Build || { echo "No Build folder: check the name"; exit 1; }
command grep -rlaF "DebugMenuWindow" Build/ && echo "It went out" || echo "Clean"
```

**First on a development build: there it has to find it.** If it does not, the search is not looking inside, and "Clean" means nothing. Unzip `.apk`, `.aab` and compressed web files before.

`DebugMenuWindow` exists only when the menu is compiled in; the empty class `DebugMenu` may remain, and does nothing. With IL2CPP the names go to `global-metadata.dat`, so search the whole folder.

## Pitfalls

- **A complete console before the first level.** Three buttons first.
- **Balancing with money given.** `gd-balancing` uses a normal match.
- **Testing only by jumping.** The complete path, from the start, goes on in the test rounds.

## Next

`game-test-rounds`, `gd-balancing`.

Sources: Unity's and Epic's documentation on conditional compilation, IMGUI, console commands and Cheat Manager. The seconds are goals.
