# Conflict in a scene or prefab

## Unity: prepare once per machine

The tool comes with the editor:

| System | Path |
|---|---|
| Windows | `C:/Program Files/Unity/Hub/Editor/<version>/Editor/Data/Tools/UnityYAMLMerge.exe`. **With `/`**: with `\` git stops reading its own configuration |
| macOS | Inside `Unity.app/Contents/`. The folder changes with the version (`Tools`, `Helpers` or `Resources`): look for the name |

In the repository's `.git/config`, or in the user's `.gitconfig`:

```ini
[merge]
	tool = unityyamlmerge
[mergetool]
	keepBackup = false
[mergetool "unityyamlmerge"]
	trustExitCode = true
	cmd = '<path to UnityYAMLMerge>' merge -p "$BASE" "$REMOTE" "$LOCAL" "$MERGED"
```

It needs **Asset Serialization: Force Text** and visible `.meta` files (`game-tools`).

## When it happens

1. Keep a copy: `git branch before-merge`.
2. Close the scene in the editor.
3. `git mergetool`.
4. Search for what was left: `git diff --check HEAD` and `git grep -l "<<<<<<<" -- Assets`. Git trusts the tool's answer, and not your eyes: look at the file if it said that it was not resolved.
5. Open the scene, zero missing references in the console, **play it**.
6. Only then finish the merge.

If it did not work, take one side whole and redo the smaller change by hand, with the other person beside:

```bash
git checkout --theirs Assets/Scenes/Level01.unity
git add Assets/Scenes/Level01.unity
```

In a `merge`, `--ours` is the branch where you are; in a `rebase` it is **the opposite**. Say to the user, in words, whose version stays.

## Unreal

Binary: there is no merge of the file. Choose a side with the command above, open the other version in a copy of the project, and redo. The editor compares Blueprints visually, which helps to know what to redo.

## `.meta` in conflict

Usually two people imported the same file. Keep the `guid` of whoever is already used in the scenes, and never both.
