# Notes while playing (Unity)

A small package that lets the user write down a problem **without leaving the game** and without the AI open. Compiled against Unity's assemblies, not yet run inside a real editor or build.

## Contents
- Install and remove
- How the user uses it
- In the compiled game
- What to do with the notes
- Limits

## Install and remove

```bash
uv run scripts/panel.py install --root GAME_FOLDER
uv run scripts/panel.py remove --root GAME_FOLDER
```

It goes to `Packages/com.sawcunha.playtest-notes/`, apart from the game's code. Ask before installing: it adds files to the project. Commit first. Unity 2022.3 or newer. The project needs `docs/STATUS.md` for the notes to become files; until then they wait.

## How the user uses it

1. With the game running, **F8**. It takes a screenshot, stops time and opens a box.
2. Write what happened. Up and down arrows change the severity. Enter saves, Esc cancels.
3. In up to 2 seconds the open editor creates the fix in `docs/versions/v0.1.0/fixes/`, with image, scene, time, commit, machine and the last errors of the log.
4. If a round of the same commit is open, the note also enters it as a failed `explore` case.

*Tools > Playtest Notes* shows what was noted in the session.

## In the compiled game

Works in a build made with **Development Build** ticked. A final build does not contain it.

- **Same computer:** the game and the editor share a folder. With the editor open, the fix appears right away; closed, when it opens.
- **Another computer:** copy the `playtest-notes` folder and use *Bring from another computer*. On Windows it is in `%USERPROFILE%\AppData\LocalLow\COMPANY\GAME`; on Linux, `~/.config/unity3d/COMPANY/GAME`.
- The commit is recorded when the build is made, from the installation on. Older builds say "unknown".

## What to do with the notes

The fixes come with `source: panel`, in `backlog` and written in a hurry. When the user says "fix what I noted":

1. List them with `project.py status` and read them together, with their images.
2. Merge the ones about the same problem: keep one, and mark the others `cancelled` with its id.
3. Fill in "What should happen" and "How to reproduce" from the image, the scene and the log. Ask only what cannot be deduced, all at once.
4. A note that is an idea and not a defect goes to `docs/improvements.md`.
5. Follow `game-fix`, blocker and high first.

## Limits

- It needs a keyboard: phone, console and headset do not work.
- With the Input System, the game's actions are suspended while writing. A game that reads the keyboard directly may still react to the letters.
- In multiplayer, stopping time affects only this computer.
- F8 already used by the game: change it in `PlaytestOverlay.cs`, in `TogglePressed`.
