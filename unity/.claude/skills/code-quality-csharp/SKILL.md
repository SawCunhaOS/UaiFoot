---
name: code-quality-csharp
description: "Keeps the C# code of a Unity game healthy, with conventions, review"
# full-description: Keeps the C# code of a Unity game healthy, with conventions, review, language limits per version, Roslyn analyzers, asmdef and engine pitfalls. Use when the user mentions reviewing C#, code review, conventions, .editorconfig, analyzers, Roslyn, asmdef, refactoring, messy code, IL2CPP, code stripping, link.xml, a defect only in the build, a native plugin, record or a new C# feature in Unity. Not for writing tests (code-tests-unity), slowness (code-performance) or C++ (code-quality-cpp).
---

# C# code quality in Unity

**Single goal:** C# code that compiles on the right version, follows one rule set and avoids Unity's pitfalls.

**Team:** `game-programmer` (Sonnet) writes, following a plan from `game-planner` (Opus). Work that splits goes to several at the same time. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research before writing

1. **How it works:** the C# version of **this** Unity (`ProjectSettings/ProjectVersion.txt`). General .NET advice often does not apply.
2. **How it is applied:** what the project already does. An existing convention beats preference.
3. **What is expected:** which rules the machine checks alone, so review handles the rest.

## Language limits

| Unity | C# | Watch out |
|---|---|---|
| Up to 6.7 | 9 | `init` is not supported. `record` requires declaring `IsExternalInit` and cannot be a serialized type |
| 7000.0 with the ".NET" API | 14 | Isolate with `#if NET10_0_OR_GREATER` if the code also runs on an older version |
| 7000.0 with .NET Standard 2.1 | 9 | Same as the first row |

## Rules that prevent defects

| Avoid | Use | Why |
|---|---|---|
| `obj?.Method()` and `??` on a Unity object | `if (obj != null)` | A destroyed object is not null to C#, only to Unity |
| Public field for the Inspector | `[SerializeField] private` | Nobody outside changes it |
| Renaming a serialized field directly | `[FormerlySerializedAs("old")]` | Otherwise scene values vanish |
| `GetComponent` and name lookups every frame | Store in `Awake` | Repeated cost |
| `async void` | `Awaitable` or `async Task`, with cancellation | Errors vanish, and the task outlives the object |
| Event without unsubscribing | `OnEnable` subscribes, `OnDisable` unsubscribes | Leaks and calls on destroyed objects |
| Static without reset | Reset in `RuntimeInitializeOnLoadMethod` | Without domain reload, the value survives between runs |
| Game rule inside a `MonoBehaviour` | A plain C# class it calls | Testable without opening a scene |

## Works in the editor, breaks in the build

Read `references/il2cpp.md` when the defect appears only in an IL2CPP build, when a library uses reflection, when there is a native plugin or when a stack comes with addresses only. The usual cause is code removed by stripping, kept with `[Preserve]` or `link.xml`.

## Set up automatic checks

1. **`.editorconfig`** at the root, with names, spacing and rule severity. One file, valid for the code editor and for review.
2. **Assembly Definitions**: `Game.Core` (without `UnityEngine` when possible), `Game`, `Game.Editor`, `Game.Tests`. They limit who sees whom and speed up compilation.
3. **Roslyn analyzers**: put the DLL in `Assets`, untick *Any Platform*, *Editor* and *Standalone*, and apply the exact label `RoslynAnalyzer`. It applies to the folder's asmdef. At the root of `Assets`, it applies to everything.
   - `Microsoft.Unity.Analyzers` knows Unity's pitfalls.
4. Start with rules as **warnings**. Turn into errors only what is already at zero, otherwise nobody compiles.

## Review

Read the whole change, in this order, and stop at the first group with a serious problem:

1. **Does it do what the task asks?** No more, no less.
2. **Does it break something?** Scene, prefab, old save, destroyed object, `Awake` order.
3. **Can it be tested?** If the rule only runs with the scene open, separate it.
4. **Cost in the loop?** Allocation in `Update`, LINQ, strings built every frame.
5. **Is it understandable?** The name says what it is, the function does one thing.

Write each finding with **severity, place, consequence and fix**. "Could be cleaner" is not a finding.

## Refactor

1. A test covering current behavior, before touching anything.
2. One type of change per commit: rename, move, extract.
3. Renaming a `MonoBehaviour` class: file with the same name and `.meta` preserved. Rename through the editor or the IDE.
4. Open the affected scenes and prefabs. Compiling proves nothing here.

## Check

- Compiles without a new warning.
- No missing script in affected scenes.
- Tests pass (`code-tests-unity`).

## Skills to combine

`unity-coder`, `unity-architect`, `unity-csharp-scripting`, `unity-lifecycle`, `csharp-refactoring`.

Sources in `references/research.md`.
