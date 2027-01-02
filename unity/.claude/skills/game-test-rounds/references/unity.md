# Live testing in Unity

Checked on 2026-12-29 in Unity's official skills (2026-12-18) and Input System documentation. Not run inside a real editor by this set. Command names belong to the installed `com.unity.pipeline` package: list them with `unity command` before using.

## Contents
- What is needed
- Order of commands
- Pressing keys and clicking
- Reading the state
- Packaged build
- Common problems
- Sources

## What is needed

Unity 6.0 or newer, the Unity CLI and the `com.unity.pipeline` package. `game-tools` shows how to install. The full guide by Unity is inside `using-unity`, in the unity-cli folder: `playmode-verification-loop.md`. If it is installed, follow it: it is newer than this summary.

## Order of commands

```bash
unity status --format json
unity command editor status                          # already playing? The session is the user's: only read
unity command console status                         # keep the cursor: later, read only what is new
unity command editor set_auto_tick                   # otherwise the game freezes when the window has no focus
unity command editor.playmode set_run_in_background
unity command editor.playmode start
unity status --until-ready --project-path PROJECT --format json
unity command job wait -- --condition '{"member":"UnityEngine.Time.frameCount","op":"changed"}' --timeout 10
```

The last one is the proof that the game is moving. Without it, no result counts.

```bash
unity command capture game_view -- --source screen --output-path .skills-jogo/evidence/R01/K1.png
unity command console get -- --since CURSOR --level error
```

At the end, undo everything:

```bash
unity command editor.playmode stop
unity command editor.playmode set_run_in_background -- --enabled false
unity command editor set_auto_tick -- --enabled false
```

- Do not clear the console: it also erases the user's messages.
- `--source screen` shows the interface and needs an unlocked screen. A capture of a single color is suspicious.

## Pressing keys and clicking

No input command was found in the official documentation read. The Input System accepts events as if they came from the device, and `script eval` runs code in the live game:

```bash
unity command script eval -- --code 'UnityEngine.InputSystem.InputSystem.QueueStateEvent(UnityEngine.InputSystem.Keyboard.current, new UnityEngine.InputSystem.LowLevel.KeyboardState(UnityEngine.InputSystem.Key.W));'
```

- The event is processed in the next update. The key stays down until a new state without it: send `new KeyboardState()` to release.
- Check that a device exists (`Keyboard.current` can be null) and that the game received it: read the position before and after.
- With the editor out of focus, input may not reach the game. It depends on `InputSettings.editorInputBehaviorInPlayMode` and `backgroundBehavior`. If you change them for the test, restore them.
- Projects with the old input (`Input.GetKey`) do not receive these events (general). Use a test command inside the game or give the case to the user.
- `InputTestFixture` is for automated tests, not for the live game.
- For a button, prefer a pointer event at its position. Calling `onClick.Invoke()` does not prove that it can be clicked: write that in the evidence.

## Reading the state

```bash
unity command script eval -- --code 'return UnityEngine.Object.FindFirstObjectByType<Wallet>().Balance;'
```

Reading the value is better evidence than looking at the picture. For something that happens fast, use `job wait` on the value, with the capture in the same condition. Only read and press: changing values to reach a situation is allowed if it is in the round's setup.

## Packaged build

A Development Build can answer the same commands with `--runtime PROCESS_NAME`, if *Project Settings > Pipeline > Runtime > Enable in Development & Profiled Builds* is on. The final build does not answer: there, the user plays, with the F8 panel in a Development Build (`notes-panel.md`), and the log is read afterwards (`Player.log`).

In IL2CPP builds, failures that do not exist in the editor: `../../code-quality-csharp/references/il2cpp.md`.

## Common problems

| Sign | Cause |
|---|---|
| Always at frame 1 | Window without focus, step skipped, or the computer is locked |
| `EDITOR_NOT_READY` | Entering Play reloads the code: wait with `--until-ready` |
| No connection | A compile error left the editor in Safe Mode |
| Solid cyan image | Locked screen |

## Sources
- https://github.com/Unity-Technologies/skills (`unity-cli`, `unity-pipeline`)
- https://docs.unity.com/en-us/com.unity.inputsystem/7.1.0/manual/simulate-input-on-device
- https://docs.unity.com/en-us/com.unity.inputsystem/7.1.0/manual/device-background-focus-changes
