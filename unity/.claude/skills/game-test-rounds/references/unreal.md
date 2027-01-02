# Live testing in Unreal

Checked on 2026-12-29. Not run inside a real editor by this set. Unreal MCP is **experimental**: tool names change between versions, so list the toolsets first.

## Contents
- Ways to run
- Playing in the editor through MCP
- On Windows, with ue-run
- Pressing keys
- Reading the state and the log
- Packaged build
- Sources

## Ways to run

| Way | Use for |
|---|---|
| **Play In Editor through Unreal MCP** (5.8 or newer) | Most `ai` cases |
| **`ue-run`** (NVIDIA, Windows) | Opening the game outside the editor, screenshots and video with proof |
| **Packaged game** | `release` rounds |
| **Functional Test, Gauntlet** | A case that repeats in every round: automate it with `code-tests-unreal` |

## Playing in the editor through MCP

Epic's page confirms the server and tools for tests and profiling, but does not list the ones below. They come from field notes by a developer using 5.9: confirm the names in your editor.

1. Check that nobody is already playing. A session that you did not start belongs to the user.
2. `StartPIE`, in `EditorAppToolset`.
3. Prove that it runs: read the game time twice, with an interval, and compare.
4. `CaptureGameViewport`, in `SceneCaptureToolset`, for the image with the interface.
5. `StopPIE` at the end. Editing the level while playing can fail without a warning.

- One call at a time: they all run on the game's main thread.
- Some clients give up after about 120 seconds. Split long waits.
- The server has no password and listens only on this computer. Keep it that way.

## On Windows, with ue-run

If the skill is installed, it opens the editor or the game, starts and ends Play, moves the camera, takes screenshots and records video of the game outside the editor. Ask for the capabilities at launch, because they cannot be added later (`play`, `camera`, `recording`). It does not press keys. Never close Unreal by process name.

## Pressing keys

No ready tool was found. In the game, there are two ways that go through the real input:

| Way | Goes through |
|---|---|
| `InjectInputForAction`, from the Enhanced Input subsystem | Modifiers and triggers of the action, but not the key mapping |
| `APlayerController::InputKey` | The key and its mapping |

The most practical is a small test command inside the game, such as `game.Test.Key W 1`, that calls one of them. How to do it: `cases.md`, "Test commands inside the game". Without it, the case goes to the user.

A console command may run on the editor's world instead of the game's. A console variable that the game reads every frame does not have this problem.

## Reading the state and the log

- Prefer a number (health, coins, position) to an image. Print it with your own log category.
- Note the last line of the Output Log before the round and read only what came after. Look for `Error`, `Fatal`, `Ensure` and `Accessed None`.
- Frame rate in the editor varies with the load on the machine: do not approve or reject performance by it. Use `code-performance`.

## Packaged build

Development or Test configuration. `Shipping` has no console and little log. The log is in `Saved/Logs`, in the game's folder or in the user's local data. Crashes: `../../code-quality-cpp/references/crashes.md`.

## Sources
- https://dev.epicgames.com/documentation/unreal-engine/unreal-mcp-in-unreal-editor
- https://dev.epicgames.com/documentation/unreal-engine/BlueprintAPI/Input/InjectInputforAction
- https://dev.epicgames.com/documentation/unreal-engine/API/Runtime/Engine/APlayerController/InputKey
- https://github.com/NVIDIA/skills (`ue-run`)
- https://github.com/chongdashu/unreal-5.9-skill (field notes, community)
- Log locations and what to look for in the log are general guidance.
