---
name: game-teamwork
description: "Organizes the files and the work of whoever makes a game together or on more"
# full-description: Organizes the files and the work of whoever makes a game together or on more than one machine, with branches, backup that was tested, two people in the same scene, merge conflicts in Unity and Unreal, file locking and automatic build and tests on a server. Use when the user mentions version control, git for games, backup, losing the project, a scene conflict, merging, working with a friend, Perforce, Unity Version Control, CI, GitHub Actions, GameCI or automatic builds. Not for installing git and LFS the first time (game-tools), contracts with people (game-business) or publishing a version (game-release).
---

# Working together without losing anything

**Single goal:** nobody loses a day of work, and the game always opens.

**Team:** one `game-programmer` prepares the files. Creating accounts, inviting people, secrets and repository settings belong to the **user**. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

Base ready first: `.gitignore`, LFS and text files, in `game-tools`, "Git for games".

## 1. Backup, even alone

- **Three copies, in two places, one outside the house.** The repository on a server is one; the working folder is another; the third is a periodic copy of the repository and of what is **not** in git: signing keys, art sources, contracts, music sessions.
- `git push` at the end of each day. A commit that did not go up is not a backup.
- **LFS counts apart.** `git lfs ls-files` shows what is there. A clone without LFS brings pointers instead of images.
- **Test it:** once a month, clone into an empty folder, open in the engine and play. A backup never opened is a hope.

```bash
# The first time
git clone --mirror URL game-backup.git && git -C game-backup.git lfs fetch --all
# The others
git -C game-backup.git remote update && git -C game-backup.git lfs fetch --all
```

## 2. Branches

- `main` always opens and plays. Who breaks it repairs it before anything else.
- One short branch per task, of 1 to 3 days. In games, a long branch means a conflict in a scene.
- Bring `main` into the branch every morning. Before sending: open the engine, zero errors in the console, play one minute.
- **Experiments** in their own branch, that can be thrown away.
- A tag for each version that went to someone, with the number of `game-release`.
- Never `reset --hard`, `clean` or `push --force` on shared work without the user asking for that exact action.

## 3. Two people in the same scene

**The best conflict is the one that does not happen.** In this order:

1. **Divide the scene.** Unity: additive scenes by subject (map, light, sound, logic) and everything in prefabs (`unity-editor-scene-prefabs`). Unreal: One File Per Actor, on by default with World Partition; without it, *World Settings > World > Use External Actors*.
2. **Say who has it.** A line in the group, or a lock.
3. **Lock what does not merge.** `.uasset`, `.umap`, `.psd`, `.blend`, `.fbx`, `.wav`:

```bash
git lfs track --lockable "*.uasset" "*.umap" "*.psd" "*.blend" "*.fbx" "*.wav"
git lfs lock Content/Maps/Level01.umap
git lfs locks
git lfs unlock Content/Maps/Level01.umap
```

Unlock **only after the change reached `main`**: the lock does not follow branches, and the other person would start from the old one.

4. **Merge what does.** Unity scenes and prefabs are text, and `UnityYAMLMerge` understands them: `references/conflicts.md`.

In Unreal, Blueprint and levels are binary: one of the versions is chosen and the other is redone. Epic's documentation asks to send actor files from inside the editor, so that none is left behind. Some teams avoid the engine's own Git plugin; if using it, test the lock with two people first.

## 4. Which system

| Case | Choose |
|---|---|
| Alone or up to about 5, code and 2D | Git with LFS |
| Many artists, or hundreds of GB | Perforce or Unity Version Control: lock and partial download are natural in them |
| Unreal with more than one person | Perforce is what the engine supports best, and is free up to 5 people |

**LFS traffic counts:** GitHub gives 10 GB of space and 10 GB a month in the free plan (December 2026), and each automatic build downloads everything again. Unity Version Control gives 25 GB. Look at the values on the day. Changing system in the middle costs days.

## 5. Automatic build

**What it buys:** knowing in minutes that something broke, and a build that does not depend on anyone's machine. Worth it from 2 people, or with frequent versions. Alone at the start, a script that builds with one command is enough.

| Engine | Path |
|---|---|
| Unity | `assets/unity-ci.yml`, with GameCI on GitHub Actions. Or Unity's own service (`manage-cloud-build` guide) |
| Unreal | The free server machines usually do not have the space. A machine of your own as a runner, with `RunUAT BuildCookRun` (`unreal-packaging`) |

Start with the **tests** at each change. The complete build, when asked or once a night (the line is in the file, turned off): it uses minutes, which may be paid.

**Each build that left** keeps its commit, its version shown in the menu and the log, and its **symbols** (`.pdb` files and Unity's `_BackUpThisFolder_ButDontShipItWithYourGame`): without them a crash report cannot be read. They never go to the player.

**Sending to Steam** by the server: `game-ci/steam-deploy`, with an account limited to this game and to a test branch. Who puts it live is the user.

**Secrets** go in the server's own screen, typed by the user, never in the file or in the conversation. On a public repository, code from strangers does not run with secrets.

## 6. Upgrading the engine

Only for a reason: a defect that hurts, a store requirement, the end of support. Never close to a release.

1. Tag, tested backup, a branch of its own with nothing else in it.
2. Read what changed and whether each package supports it. Upgrade, open, zero errors.
3. A complete test round (`game-test-rounds`), with frames and size compared with before.
4. Everyone changes on the same day. It went badly? Delete the branch.

## Output: `docs/technical/teamwork.md`

One page: branches, who takes care of what, what is locked, where the three copies are and when the last test was. Never where the passwords are.

## Check

- [ ] An empty folder became the game running, today
- [ ] The signing keys are in two places, and none of them is git
- [ ] Two people changed the same level, and nothing was lost
- [ ] A purposely broken test left the server red

## Pitfalls

- **Changing files outside the engine** and forgetting the `.meta`: references are lost.
- **Resolving a scene conflict in a text editor**, by guess.
- **Two versions of the engine** in the same team.
- **Upgrading the engine** in the same branch as another task.

## Next

`game-release`, `code-tests-unity` or `code-tests-unreal`.

Sources, checked in December 2026: Unity's manual on Smart Merge, Epic's on One File Per Actor, GameCI's documentation and repository. Team sizes and frequencies are working rules.
